//! Email sending and search endpoints under `/email`.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use clap::{Args, Subcommand};
use indicatif::{ProgressBar, ProgressStyle};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::args::DateRange;
use crate::client::Client;

/// Maximum number of emails the `/email/batch` endpoint accepts per request.
const BATCH_CHUNK: usize = 1000;

/// One file attached to, or inlined into, an outgoing email.
///
/// The API accepts either inline base64 content (`fileblob`) or a `url` it
/// fetches itself, so exactly one of the two is populated.
#[derive(Debug, Serialize)]
struct Attachment {
    filename: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fileblob: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    mimetype: String,
}

/// A custom MIME header to add to the outgoing message.
#[derive(Debug, Serialize)]
struct CustomHeader {
    header: String,
    value: String,
}

/// Read a file and encode it as an API attachment object.
///
/// The MIME type is guessed from the file extension, falling back to
/// `application/octet-stream`.
fn attachment_from_path(path: &Path) -> Result<Attachment> {
    let bytes = fs::read(path).with_context(|| format!("could not read attachment {}", path.display()))?;

    // `file_name` returns None only for paths ending in `..`, which cannot name
    // a readable file, so the fallback here is defensive rather than expected.
    let filename = path
        .file_name()
        .map_or_else(|| "attachment".to_owned(), |name| name.to_string_lossy().into_owned());

    Ok(Attachment {
        filename,
        fileblob: Some(BASE64.encode(&bytes)),
        url: None,
        mimetype: mime_guess::from_path(path).first_or_octet_stream().to_string(),
    })
}

/// Build an attachment that the API fetches from a URL at send time.
fn attachment_from_url(url: &str) -> Attachment {
    // The trailing path segment is the best available filename hint.
    let filename = url
        .rsplit('/')
        .find(|segment| !segment.is_empty())
        .unwrap_or("attachment")
        .to_owned();

    Attachment {
        mimetype: mime_guess::from_path(&filename).first_or_octet_stream().to_string(),
        filename,
        fileblob: None,
        url: Some(url.to_owned()),
    }
}

/// Split a `Name: value` command-line header into its two parts.
fn parse_header(raw: &str) -> Result<CustomHeader> {
    let Some((name, value)) = raw.split_once(':') else {
        bail!("header '{raw}' must be in 'Name: value' form");
    };
    Ok(CustomHeader {
        header: name.trim().to_owned(),
        value: value.trim().to_owned(),
    })
}

/// Resolve a value that may be given inline or read from a file.
///
/// Returns `None` when neither was supplied, so the field can be omitted from
/// the request body entirely.
fn inline_or_file(inline: Option<&String>, file: Option<&PathBuf>) -> Result<Option<String>> {
    if let Some(text) = inline {
        return Ok(Some(text.clone()));
    }
    let Some(path) = file else {
        return Ok(None);
    };
    let text = fs::read_to_string(path).with_context(|| format!("could not read {}", path.display()))?;
    Ok(Some(text))
}

/// Arguments for composing and sending a standard email.
#[derive(Debug, Args)]
pub struct SendArgs {
    /// Sender address, optionally with a display name:
    /// `"Support <help@example.com>"`.
    #[arg(long, value_name = "ADDRESS")]
    pub sender: String,

    /// Recipient address. Repeat the flag for up to 100 recipients.
    #[arg(long = "to", value_name = "ADDRESS", required = true)]
    pub to: Vec<String>,

    /// Carbon-copy recipient. Repeat the flag per address.
    #[arg(long = "cc", value_name = "ADDRESS")]
    pub cc: Vec<String>,

    /// Blind carbon-copy recipient. Repeat the flag per address.
    #[arg(long = "bcc", value_name = "ADDRESS")]
    pub bcc: Vec<String>,

    /// Subject line.
    #[arg(long)]
    pub subject: Option<String>,

    /// HTML body given directly on the command line.
    #[arg(long, value_name = "HTML", conflicts_with = "html_file")]
    pub html_body: Option<String>,

    /// Read the HTML body from a file.
    #[arg(long, value_name = "PATH")]
    pub html_file: Option<PathBuf>,

    /// Plain-text body given directly on the command line.
    #[arg(long, value_name = "TEXT", conflicts_with = "text_file")]
    pub text_body: Option<String>,

    /// Read the plain-text body from a file.
    #[arg(long, value_name = "PATH")]
    pub text_file: Option<PathBuf>,

    /// Attach a local file. Repeat the flag per attachment.
    #[arg(long = "attach", value_name = "PATH")]
    pub attach: Vec<PathBuf>,

    /// Attach a file the API fetches from a URL. Repeat the flag per URL.
    #[arg(long = "attach-url", value_name = "URL")]
    pub attach_url: Vec<String>,

    /// Inline an image, referenced in HTML as `<img src="cid:FILENAME">`.
    #[arg(long = "inline", value_name = "PATH")]
    pub inline: Vec<PathBuf>,

    /// Add a custom header as `"Name: value"`. Repeat the flag per header.
    #[arg(long = "header", value_name = "NAME: VALUE")]
    pub header: Vec<String>,

    /// Send using a stored template instead of an inline body.
    #[arg(long, value_name = "ID")]
    pub template_id: Option<String>,

    /// Template substitution values as JSON, or `@file.json` to read a file.
    #[arg(long, value_name = "JSON", value_parser = crate::args::json_argument)]
    pub template_data: Option<Value>,

    /// Schedule the send for a future time, within the next three days.
    #[arg(long, value_name = "TIMESTAMP")]
    pub schedule: Option<String>,

    /// Accept the message immediately and deliver it in the background.
    ///
    /// Faster, and slated to become the API default. The response then omits
    /// the per-message success and failure counts.
    #[arg(long)]
    pub fastaccept: bool,
}

impl SendArgs {
    /// Assemble the JSON request body, reading and encoding any local files.
    ///
    /// # Returns
    ///
    /// The `/email/send` payload.
    ///
    /// # Errors
    ///
    /// Returns an error if a body or attachment file cannot be read, a header
    /// is malformed, or `--template-data` is not valid JSON.
    fn into_body(self) -> Result<Value> {
        // `with_capacity` avoids reallocating while both lists are collected
        // into the single array the API expects.
        let mut attachments = Vec::with_capacity(self.attach.len().saturating_add(self.attach_url.len()));
        for path in &self.attach {
            attachments.push(attachment_from_path(path)?);
        }
        attachments.extend(self.attach_url.iter().map(|url| attachment_from_url(url)));

        let inlines = self
            .inline
            .iter()
            .map(|path| attachment_from_path(path))
            .collect::<Result<Vec<_>>>()?;

        let headers = self.header.iter().map(|raw| parse_header(raw)).collect::<Result<Vec<_>>>()?;

        let html = inline_or_file(self.html_body.as_ref(), self.html_file.as_ref())?;
        let text = inline_or_file(self.text_body.as_ref(), self.text_file.as_ref())?;

        if html.is_none() && text.is_none() && self.template_id.is_none() {
            bail!(
                "nothing to send: supply --html-body/--html-file, \
                 --text-body/--text-file, or --template-id"
            );
        }

        // The body is assembled as a map rather than a `json!` literal so that
        // optional fields can simply be left out: every endpoint treats an
        // absent key as "not set", whereas an explicit null would clear it.
        let mut body = Map::new();
        body.insert("sender".to_owned(), json!(self.sender));
        body.insert("to".to_owned(), json!(self.to));

        if !self.cc.is_empty() {
            body.insert("cc".to_owned(), json!(self.cc));
        }
        if !self.bcc.is_empty() {
            body.insert("bcc".to_owned(), json!(self.bcc));
        }
        if let Some(subject) = self.subject {
            body.insert("subject".to_owned(), json!(subject));
        }
        if let Some(html) = html {
            body.insert("html_body".to_owned(), json!(html));
        }
        if let Some(text) = text {
            body.insert("text_body".to_owned(), json!(text));
        }
        if !headers.is_empty() {
            body.insert("custom_headers".to_owned(), json!(headers));
        }
        if !attachments.is_empty() {
            body.insert("attachments".to_owned(), json!(attachments));
        }
        if !inlines.is_empty() {
            body.insert("inlines".to_owned(), json!(inlines));
        }
        if let Some(template_id) = self.template_id {
            body.insert("template_id".to_owned(), json!(template_id));
        }
        if let Some(data) = self.template_data {
            // The API documents this field as a JSON-encoded *string*, not a
            // nested object, so it is re-serialized here.
            body.insert("template_data".to_owned(), json!(data.to_string()));
        }
        if let Some(schedule) = self.schedule {
            body.insert("schedule".to_owned(), json!(schedule));
        }
        if self.fastaccept {
            body.insert("fastaccept".to_owned(), json!(true));
        }

        Ok(Value::Object(body))
    }
}

/// Arguments for sending a pre-built MIME message.
#[derive(Debug, Args)]
pub struct MimeArgs {
    /// File containing the pre-encoded MIME message. Use `-` for stdin.
    #[arg(long, value_name = "PATH")]
    pub file: PathBuf,

    /// Schedule the send for a future time, within the next three days.
    #[arg(long, value_name = "TIMESTAMP")]
    pub schedule: Option<String>,

    /// Accept the message immediately and deliver it in the background.
    #[arg(long)]
    pub fastaccept: bool,
}

/// Arguments for sending a batch of pre-built email objects.
#[derive(Debug, Args)]
pub struct BatchArgs {
    /// JSON file holding an array of email objects, each shaped like an
    /// `/email/send` body. Use `-` to read from stdin.
    #[arg(long, value_name = "PATH")]
    pub file: PathBuf,
}

/// Arguments for searching sent email.
#[derive(Debug, Args, Serialize)]
pub struct SearchArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Maximum number of results to return, up to 5000.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,

    /// Include per-status counts alongside the results.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_counts: Option<bool>,

    /// Return only messages that were opened.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened_only: Option<bool>,

    /// Return only messages whose links were clicked.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicked_only: Option<bool>,

    /// Match case-insensitively.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_case: Option<bool>,

    /// Structured filter expression, as described in the Email Archive guide.
    #[arg(long, value_name = "QUERY")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_query: Option<String>,

    /// Restrict the search to these message IDs. Repeat the flag per ID.
    #[arg(long = "email-id", value_name = "ID")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub email_id: Vec<String>,

    /// Restrict the search to one SMTP username.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// Header name to include in the results. Repeat the flag per header.
    #[arg(long = "header", value_name = "NAME")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,

    /// Continuation token from a previous page of results.
    #[arg(long, value_name = "TOKEN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_token: Option<String>,
}

/// Arguments for searching scheduled (not yet sent) email.
#[derive(Debug, Args, Serialize)]
pub struct ScheduledSearchArgs {
    /// Look up one schedule by ID.
    #[arg(long, value_name = "ID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_id: Option<String>,

    /// Match against the subject line.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_subject: Option<String>,

    /// Match against the recipient address.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_recipient: Option<String>,

    /// Match against the sender address.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_sender: Option<String>,

    /// Maximum number of results to return.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,

    /// Page number, for paging through results.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

/// Arguments identifying a single scheduled email.
#[derive(Debug, Args, Serialize)]
pub struct ScheduledRemoveArgs {
    /// ID of the schedule to cancel.
    #[arg(long, value_name = "ID")]
    pub schedule_id: String,
}

/// Scheduled-email subcommands.
#[derive(Debug, Subcommand)]
pub enum ScheduledCommand {
    /// Search emails queued for future delivery.
    Search(ScheduledSearchArgs),
    /// Cancel a scheduled email before it is sent.
    Remove(ScheduledRemoveArgs),
}

/// Sending and searching email.
#[derive(Debug, Subcommand)]
pub enum EmailCommand {
    /// Compose and send a single email.
    // Boxed because this variant is far larger than the others, which would
    // otherwise inflate every `EmailCommand` value to its size. A plain
    // comment, not a doc comment, so it stays out of the `--help` text.
    Send(Box<SendArgs>),

    /// Send a message you have already encoded as MIME.
    Mime(MimeArgs),

    /// Send many emails from a JSON file, 1000 per request.
    Batch(BatchArgs),

    /// Search sent email.
    ///
    /// Deprecated by the API in favour of `smtp2go activity search`.
    // Boxed for the same reason as `Send`.
    Search(Box<SearchArgs>),

    /// Work with emails queued for future delivery.
    #[command(subcommand)]
    Scheduled(ScheduledCommand),
}

impl EmailCommand {
    /// Read the message list for a batch send, from a file or stdin.
    fn read_batch(path: &Path) -> Result<Vec<Value>> {
        let text = if path == Path::new("-") {
            std::io::read_to_string(std::io::stdin()).context("could not read the batch from stdin")?
        } else {
            fs::read_to_string(path).with_context(|| format!("could not read batch file {}", path.display()))?
        };

        let parsed: Value = serde_json::from_str(&text).context("the batch file is not valid JSON")?;

        match parsed {
            Value::Array(emails) => Ok(emails),
            // Tolerate the wrapped form the API itself uses.
            Value::Object(mut map) => match map.remove("emails") {
                Some(Value::Array(emails)) => Ok(emails),
                _ => bail!("the batch file must contain a JSON array of email objects"),
            },
            _ => bail!("the batch file must contain a JSON array of email objects"),
        }
    }

    /// Send every chunk of a batch, reporting progress on stderr.
    fn send_batch(client: &Client, emails: &[Value], show_progress: bool) -> Result<Value> {
        if emails.is_empty() {
            bail!("the batch file contains no emails");
        }

        let chunks: Vec<&[Value]> = emails.chunks(BATCH_CHUNK).collect();
        let bar = if show_progress && chunks.len() > 1 {
            let bar = ProgressBar::new(emails.len() as u64);
            bar.set_style(
                ProgressStyle::with_template("{bar:40.cyan/blue} {pos}/{len} emails submitted {msg}")
                    .unwrap_or_else(|_| ProgressStyle::default_bar()),
            );
            bar
        } else {
            ProgressBar::hidden()
        };

        let mut responses = Vec::with_capacity(chunks.len());
        for (index, chunk) in chunks.iter().enumerate() {
            bar.set_message(format!("(batch {} of {})", index.saturating_add(1), chunks.len()));
            let response = client.post("/email/batch", &json!({ "emails": chunk }))?;
            responses.push(response);
            bar.inc(chunk.len() as u64);
        }
        bar.finish_and_clear();

        // A single request returns its response as-is; multiple chunks are
        // reported as a list so no per-batch detail is lost.
        Ok(match <[Value; 1]>::try_from(responses) {
            Ok([single]) => single,
            Err(many) => json!({ "batches": many }),
        })
    }

    /// Execute the selected email command.
    ///
    /// # Arguments
    ///
    /// * `client` - Authenticated API client
    /// * `show_progress` - Whether to draw a progress bar for batch sends
    ///
    /// # Returns
    ///
    /// The `data` payload returned by the API.
    ///
    /// # Errors
    ///
    /// Returns an error if a referenced file cannot be read, the arguments are
    /// inconsistent, or the API rejects the request.
    pub fn run(self, client: &Client, show_progress: bool) -> Result<Value> {
        match self {
            Self::Send(args) => {
                let body = args.into_body()?;
                let response = client.post("/email/send", &body)?;
                // A 200 here does not mean every recipient was accepted, so
                // surface partial failures rather than letting them pass.
                if let Some(failed) = response.get("failed").and_then(Value::as_u64)
                    && failed > 0
                {
                    tracing::warn!(failed, "the API reported failed recipients");
                }
                Ok(response)
            }
            Self::Mime(args) => {
                let mime_email = if args.file == Path::new("-") {
                    std::io::read_to_string(std::io::stdin()).context("could not read the MIME message from stdin")?
                } else {
                    fs::read_to_string(&args.file)
                        .with_context(|| format!("could not read MIME file {}", args.file.display()))?
                };

                let mut body = Map::new();
                body.insert("mime_email".to_owned(), json!(mime_email));
                if let Some(schedule) = args.schedule {
                    body.insert("schedule".to_owned(), json!(schedule));
                }
                if args.fastaccept {
                    body.insert("fastaccept".to_owned(), json!(true));
                }
                client.post("/email/mime", &Value::Object(body))
            }
            Self::Batch(args) => {
                let emails = Self::read_batch(&args.file)?;
                Self::send_batch(client, &emails, show_progress)
            }
            Self::Search(args) => client.post("/email/search", &args),
            Self::Scheduled(ScheduledCommand::Search(args)) => client.post("/email/scheduled/search", &args),
            Self::Scheduled(ScheduledCommand::Remove(args)) => client.post("/email/scheduled/remove", &args),
        }
    }
}

#[cfg(test)]
mod tests {
    // Test assertions rely on panicking to signal failure, which is exactly
    // what these restriction lints forbid in production code.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn splits_a_well_formed_header() {
        // Arrange / Act
        let header = parse_header("Reply-To: help@example.com").expect("valid header");

        // Assert
        assert_eq!(header.header, "Reply-To");
        assert_eq!(header.value, "help@example.com");
    }

    #[test]
    fn header_value_may_contain_colons() {
        // Arrange / Act
        let header = parse_header("List-Unsubscribe: <https://x.test/u?a=1>").expect("valid");

        // Assert
        assert_eq!(header.header, "List-Unsubscribe");
        assert_eq!(header.value, "<https://x.test/u?a=1>");
    }

    #[test]
    fn header_without_a_colon_is_rejected() {
        // Arrange / Act / Assert
        assert!(parse_header("NotAHeader").is_err());
    }

    #[test]
    fn url_attachment_takes_its_name_from_the_last_segment() {
        // Arrange / Act
        let attachment = attachment_from_url("https://example.com/files/report.pdf");

        // Assert
        assert_eq!(attachment.filename, "report.pdf");
        assert_eq!(attachment.mimetype, "application/pdf");
        assert!(attachment.fileblob.is_none());
        assert_eq!(attachment.url.as_deref(), Some("https://example.com/files/report.pdf"));
    }

    #[test]
    fn url_attachment_ignores_a_trailing_slash() {
        // Arrange / Act
        let attachment = attachment_from_url("https://example.com/files/report.pdf/");

        // Assert
        assert_eq!(attachment.filename, "report.pdf");
    }

    #[test]
    fn inline_value_wins_over_a_file() {
        // Arrange
        let inline = "direct".to_owned();

        // Act
        let resolved = inline_or_file(Some(&inline), None).expect("inline value resolves");

        // Assert
        assert_eq!(resolved.as_deref(), Some("direct"));
    }

    #[test]
    fn absent_body_and_file_resolve_to_none() {
        // Arrange / Act / Assert
        assert!(inline_or_file(None, None).expect("absence is not an error").is_none());
    }

    #[test]
    fn send_requires_a_body_or_a_template() {
        // Arrange
        let args = SendArgs {
            sender: "a@example.com".to_owned(),
            to: vec!["b@example.com".to_owned()],
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: Some("hi".to_owned()),
            html_body: None,
            html_file: None,
            text_body: None,
            text_file: None,
            attach: Vec::new(),
            attach_url: Vec::new(),
            inline: Vec::new(),
            header: Vec::new(),
            template_id: None,
            template_data: None,
            schedule: None,
            fastaccept: false,
        };

        // Act / Assert
        assert!(args.into_body().is_err(), "an empty message must be refused");
    }

    #[test]
    fn send_body_omits_unset_optional_fields() {
        // Arrange
        let args = SendArgs {
            sender: "a@example.com".to_owned(),
            to: vec!["b@example.com".to_owned()],
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: Some("hi".to_owned()),
            html_body: None,
            html_file: None,
            text_body: Some("hello".to_owned()),
            text_file: None,
            attach: Vec::new(),
            attach_url: Vec::new(),
            inline: Vec::new(),
            header: Vec::new(),
            template_id: None,
            template_data: None,
            schedule: None,
            fastaccept: false,
        };

        // Act
        let body = args.into_body().expect("a text body is enough to send");

        // Assert
        assert_eq!(body.get("text_body").and_then(Value::as_str), Some("hello"));
        assert!(body.get("cc").is_none(), "empty cc must not be sent");
        assert!(body.get("attachments").is_none());
        assert!(body.get("fastaccept").is_none());
    }

    #[test]
    fn template_data_is_sent_as_a_json_string() {
        // Arrange
        let args = SendArgs {
            sender: "a@example.com".to_owned(),
            to: vec!["b@example.com".to_owned()],
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: None,
            html_body: None,
            html_file: None,
            text_body: None,
            text_file: None,
            attach: Vec::new(),
            attach_url: Vec::new(),
            inline: Vec::new(),
            header: Vec::new(),
            template_id: Some("welcome".to_owned()),
            template_data: Some(json!({"name": "Ada"})),
            schedule: None,
            fastaccept: true,
        };

        // Act
        let body = args.into_body().expect("a template id is enough to send");

        // Assert: the API wants a string here, not a nested object.
        assert!(body.get("template_data").is_some_and(Value::is_string));
        assert_eq!(body.get("fastaccept").and_then(Value::as_bool), Some(true));
    }
}
