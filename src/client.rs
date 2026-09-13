//! HTTP transport for the SMTP2GO v3 API.
//!
//! The API is unusually uniform: every endpoint is a `POST` (or, for a few,
//! `PATCH`) that takes a JSON object and returns a `{"request_id", "data"}`
//! envelope. That lets the whole surface run through a single [`Client::post`]
//! / [`Client::patch`] pair rather than one function per endpoint.
//!
//! Everything here is blocking. A CLI makes one request and exits, so an async
//! runtime would only add startup cost and binary size.

use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use indicatif::{ProgressBar, ProgressStyle};
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use serde_json::Value;
use ureq::Agent;

/// Header SMTP2GO uses for API key authentication.
const API_KEY_HEADER: &str = "X-Smtp2go-Api-Key";

/// How long to wait for a single request before giving up.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// Base delay for exponential backoff; doubles on each retry.
const BACKOFF_BASE: Duration = Duration::from_secs(1);

/// Upper bound on a single backoff sleep, so a long `Retry-After` cannot
/// wedge the CLI for minutes on end.
const BACKOFF_CAP: Duration = Duration::from_secs(60);

/// The HTTP verbs this API uses.
///
/// A two-variant enum rather than a `bool` or a string: it keeps call sites
/// self-describing and makes an unsupported verb a compile error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Used by every endpoint except the three `PATCH` ones.
    Post,
    /// Used by the "update only the fields I sent" endpoints.
    Patch,
}

/// Which regional API endpoint to talk to.
///
/// `Global` lets SMTP2GO route the request to whichever region is closest to
/// the caller; the others pin the request to one region, which matters because
/// account data is region-resident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum Region {
    /// Automatically routed to the nearest region.
    #[default]
    Global,
    /// United States region.
    Us,
    /// European Union region.
    Eu,
    /// Australia region.
    Au,
}

impl Region {
    /// Return the versioned base URL for this region.
    ///
    /// # Returns
    ///
    /// A static base URL string with no trailing slash.
    #[must_use]
    pub const fn base_url(self) -> &'static str {
        match self {
            Self::Global => "https://api.smtp2go.com/v3",
            Self::Us => "https://us-api.smtp2go.com/v3",
            Self::Eu => "https://eu-api.smtp2go.com/v3",
            Self::Au => "https://au-api.smtp2go.com/v3",
        }
    }
}

/// Error details pulled out of a failed API response.
///
/// SMTP2GO is inconsistent about nesting: some endpoints put the error inside
/// the `data` envelope, others return it at the top level. This is
/// deserialized from whichever object actually carries the fields.
#[derive(Debug, Default, serde::Deserialize)]
struct ApiErrorBody {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    error_code: Option<String>,
    /// The API sends either a single object or an array here depending on the
    /// endpoint, so it is captured untyped and normalized afterwards.
    #[serde(default)]
    field_validation_errors: Option<Value>,
}

/// A single field-level validation complaint returned by the API.
#[derive(Debug, Default, Clone, serde::Deserialize)]
struct FieldValidationError {
    #[serde(default)]
    fieldname: String,
    #[serde(default)]
    message: String,
}

/// Normalize the `field_validation_errors` value into rendered text lines.
///
/// The API returns either a single `{fieldname, message}` object or an array of
/// them; both are flattened so the caller does not have to care.
fn format_field_errors(raw: Option<Value>) -> Vec<String> {
    let Some(value) = raw else {
        return Vec::new();
    };
    // Try the array spelling first, then fall back to the single-object one.
    let parsed = serde_json::from_value::<Vec<FieldValidationError>>(value.clone())
        .or_else(|_| serde_json::from_value::<FieldValidationError>(value).map(|one| vec![one]))
        .unwrap_or_default();

    parsed
        .into_iter()
        .map(|field| format!("  field '{}': {}", field.fieldname, field.message))
        .collect()
}

/// Build an error from a response body, if it describes a failure.
///
/// Checks the `data` sub-object first, then the top level, because a nested
/// error is the more common shape.
fn extract_api_error(path: &str, status: u16, body: &Value) -> Option<anyhow::Error> {
    let candidates = [body.get("data"), Some(body)];
    for candidate in candidates.into_iter().flatten() {
        let parsed: ApiErrorBody = serde_json::from_value(candidate.clone()).unwrap_or_default();
        if parsed.error.is_none() && parsed.error_code.is_none() {
            continue;
        }

        let code = parsed.error_code.unwrap_or_else(|| "unknown".to_owned());
        let message = parsed
            .error
            .unwrap_or_else(|| "the API reported an error with no message".to_owned());
        let details = format_field_errors(parsed.field_validation_errors);

        let mut rendered = format!("{path} returned {status}: {message} [{code}]");
        for line in details {
            rendered.push('\n');
            rendered.push_str(&line);
        }
        return Some(anyhow!(rendered));
    }
    None
}

/// Compute how long to wait before retry number `attempt` (0-based).
///
/// Honors the server's `Retry-After` header when present, otherwise doubles
/// [`BACKOFF_BASE`]. The result is always clamped to [`BACKOFF_CAP`].
fn backoff_delay(attempt: u32, retry_after: Option<&str>) -> Duration {
    let suggested = retry_after.and_then(|value| value.parse::<u64>().ok()).map(Duration::from_secs);
    // Shifting by a clamped amount keeps a large attempt count from
    // overflowing the multiplier; the cap below makes the value sane anyway.
    let exponential = BACKOFF_BASE.saturating_mul(1_u32 << attempt.min(16));
    suggested.unwrap_or(exponential).min(BACKOFF_CAP)
}

/// An authenticated SMTP2GO API client.
#[derive(Debug)]
pub struct Client {
    agent: Agent,
    base_url: String,
    api_key: SecretString,
    max_retries: u32,
    show_progress: bool,
}

impl Client {
    /// Build a client for a region.
    ///
    /// # Arguments
    ///
    /// * `api_key` - SMTP2GO API key (the `api-...` value from the dashboard)
    /// * `region` - Which regional endpoint to target
    /// * `max_retries` - How many times to retry a 429 or 5xx before failing
    /// * `show_progress` - Whether to draw a spinner on stderr during requests
    ///
    /// # Returns
    ///
    /// A ready-to-use client with connection pooling and a request timeout.
    pub fn new<S>(api_key: S, region: Region, max_retries: u32, show_progress: bool) -> Self
    where
        S: AsRef<str>,
    {
        let config = Agent::config_builder()
            .timeout_global(Some(REQUEST_TIMEOUT))
            .user_agent(concat!("smtp2go-cli/", env!("CARGO_PKG_VERSION")))
            // Read 4xx/5xx bodies instead of having ureq turn them into errors;
            // the useful diagnostics live in the JSON body.
            .http_status_as_error(false)
            .build();

        Self {
            agent: config.into(),
            base_url: region.base_url().to_owned(),
            api_key: SecretString::from(api_key.as_ref()),
            max_retries,
            show_progress,
        }
    }

    /// Create the stderr spinner shown while a request is in flight.
    ///
    /// Returns a hidden bar when progress is disabled, which keeps the call
    /// sites branch-free.
    fn spinner(&self, path: &str) -> ProgressBar {
        if !self.show_progress {
            return ProgressBar::hidden();
        }
        // Draw to stderr so stdout stays a clean JSON stream for piping.
        let bar = ProgressBar::new_spinner();
        bar.set_style(
            ProgressStyle::with_template("{spinner:.cyan} {msg}").unwrap_or_else(|_| ProgressStyle::default_spinner()),
        );
        bar.enable_steady_tick(Duration::from_millis(100));
        bar.set_message(format!("calling {path}"));
        bar
    }

    /// Send a `POST` request with a JSON body.
    ///
    /// # Arguments
    ///
    /// * `path` - API path beginning with `/`, e.g. `/email/send`
    /// * `body` - Anything serializable to a JSON object
    ///
    /// # Returns
    ///
    /// The `data` member of the response envelope, or the whole body if the
    /// response has no `data` key.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails at the transport level, the API
    /// reports a structured error, the retry budget is exhausted, or the
    /// response body is not JSON.
    pub fn post<B>(&self, path: &str, body: &B) -> Result<Value>
    where
        B: Serialize + ?Sized,
    {
        self.request(Method::Post, path, body)
    }

    /// Send a `PATCH` request with a JSON body.
    ///
    /// Behaves exactly like [`Client::post`]; SMTP2GO uses `PATCH` for the
    /// handful of "update only the fields I sent" endpoints.
    ///
    /// # Arguments
    ///
    /// * `path` - API path beginning with `/`
    /// * `body` - Anything serializable to a JSON object
    ///
    /// # Returns
    ///
    /// The `data` member of the response envelope.
    ///
    /// # Errors
    ///
    /// Same conditions as [`Client::post`].
    pub fn patch<B>(&self, path: &str, body: &B) -> Result<Value>
    where
        B: Serialize + ?Sized,
    {
        self.request(Method::Patch, path, body)
    }

    /// Issue a request, retrying transient failures with exponential backoff.
    fn request<B>(&self, method: Method, path: &str, body: &B) -> Result<Value>
    where
        B: Serialize + ?Sized,
    {
        let url = format!("{}{path}", self.base_url);
        let bar = self.spinner(path);
        // `max_retries` retries means `max_retries + 1` total attempts.
        let total_attempts = self.max_retries.saturating_add(1);

        for attempt in 0..total_attempts {
            let builder = match method {
                Method::Post => self.agent.post(&url),
                Method::Patch => self.agent.patch(&url),
            };

            let mut response = builder
                .header(API_KEY_HEADER, self.api_key.expose_secret())
                .send_json(body)
                .with_context(|| format!("request to {path} failed"))?;

            let status = response.status().as_u16();
            let retryable = status == 429 || (500..600).contains(&status);

            if retryable && attempt.saturating_add(1) < total_attempts {
                let retry_after = response
                    .headers()
                    .get("retry-after")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                let delay = backoff_delay(attempt, retry_after.as_deref());
                bar.set_message(format!("{path} returned {status}; retrying in {}s", delay.as_secs()));
                tracing::warn!(%path, status, ?delay, "retrying after transient failure");
                thread::sleep(delay);
                continue;
            }

            let text = response
                .body_mut()
                .read_to_string()
                .with_context(|| format!("could not read the response body from {path}"))?;
            bar.finish_and_clear();

            if status == 429 {
                bail!("{path} is rate limited; gave up after {total_attempts} attempts");
            }

            let parsed: Value = serde_json::from_str(&text)
                .with_context(|| format!("could not parse the response from {path} as JSON"))?;

            if let Some(error) = extract_api_error(path, status, &parsed) {
                return Err(error);
            }

            if !(200..300).contains(&status) {
                bail!("{path} returned unexpected HTTP status {status}");
            }

            // Unwrap the `{request_id, data}` envelope; endpoints that do not
            // use it return their body unchanged.
            return Ok(match parsed {
                Value::Object(mut map) => map.remove("data").unwrap_or(Value::Object(map)),
                other => other,
            });
        }

        bar.finish_and_clear();
        bail!("{path} is rate limited; gave up after {total_attempts} attempts")
    }
}

#[cfg(test)]
mod tests {
    // Test assertions rely on panicking to signal failure, which is exactly
    // what these restriction lints forbid in production code.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use serde_json::json;

    #[test]
    fn region_base_urls_are_distinct_and_versioned() {
        // Arrange
        let regions = [Region::Global, Region::Us, Region::Eu, Region::Au];

        // Act
        let urls: Vec<&str> = regions.iter().map(|region| region.base_url()).collect();

        // Assert
        assert!(urls.iter().all(|url| url.ends_with("/v3")));
        let unique: std::collections::HashSet<&&str> = urls.iter().collect();
        assert_eq!(unique.len(), urls.len(), "regions must map to distinct URLs");
    }

    #[test]
    fn extracts_error_nested_under_data() {
        // Arrange
        let body = json!({
            "request_id": "abc",
            "data": {
                "error": "You do not have permission",
                "error_code": "E_ApiResponseCodes.ENDPOINT_PERMISSION_DENIED"
            }
        });

        // Act
        let error = extract_api_error("/email/send", 400, &body);

        // Assert
        let rendered = error.expect("an error body must produce an error").to_string();
        assert!(rendered.contains("You do not have permission"));
        assert!(rendered.contains("ENDPOINT_PERMISSION_DENIED"));
        assert!(rendered.contains("400"));
    }

    #[test]
    fn extracts_error_from_top_level() {
        // Arrange
        let body = json!({
            "error": "Failed to remove the single sender email",
            "error_code": "E_ApiResponseCodes.API_EXCEPTION"
        });

        // Act
        let error = extract_api_error("/single_sender_emails/remove", 400, &body);

        // Assert
        assert!(
            error
                .expect("a top-level error body must produce an error")
                .to_string()
                .contains("Failed to remove")
        );
    }

    #[test]
    fn successful_body_yields_no_error() {
        // Arrange
        let body = json!({"request_id": "abc", "data": {"succeeded": 1, "failed": 0}});

        // Act / Assert
        assert!(extract_api_error("/email/send", 200, &body).is_none());
    }

    #[test]
    fn renders_single_object_field_validation_error() {
        // Arrange
        let raw = Some(json!({
            "fieldname": "sender",
            "message": "expected a valid RFC-822 email"
        }));

        // Act
        let lines = format_field_errors(raw);

        // Assert
        assert_eq!(lines.len(), 1);
        let first = lines.first().expect("one line was rendered");
        assert!(first.contains("sender"));
        assert!(first.contains("RFC-822"));
    }

    #[test]
    fn renders_array_of_field_validation_errors() {
        // Arrange
        let raw = Some(json!([
            {"fieldname": "sender", "message": "bad"},
            {"fieldname": "to", "message": "worse"}
        ]));

        // Act
        let lines = format_field_errors(raw);

        // Assert
        assert_eq!(lines.len(), 2);
        assert!(lines.get(1).is_some_and(|line| line.contains("to")));
    }

    #[test]
    fn field_errors_are_appended_to_the_message() {
        // Arrange
        let body = json!({
            "error": "payload did not validate",
            "error_code": "E_ApiResponseCodes.NON_VALIDATING_IN_PAYLOAD",
            "field_validation_errors": {"fieldname": "sender", "message": "invalid"}
        });

        // Act
        let rendered = extract_api_error("/email/send", 400, &body)
            .expect("must produce an error")
            .to_string();

        // Assert
        assert!(rendered.contains("payload did not validate"));
        assert!(rendered.contains("field 'sender'"));
    }

    #[test]
    fn backoff_doubles_and_respects_retry_after() {
        // Arrange / Act / Assert
        assert_eq!(backoff_delay(0, None), Duration::from_secs(1));
        assert_eq!(backoff_delay(3, None), Duration::from_secs(8));
        assert_eq!(backoff_delay(0, Some("5")), Duration::from_secs(5));
        assert_eq!(backoff_delay(30, None), BACKOFF_CAP, "must clamp");
        assert_eq!(backoff_delay(0, Some("9999")), BACKOFF_CAP, "must clamp");
    }
}
