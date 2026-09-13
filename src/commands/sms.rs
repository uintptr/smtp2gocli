//! SMS endpoints under `/sms`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::{DateRange, SubaccountArgs};
use crate::client::Client;

/// Arguments for sending an SMS message.
#[derive(Debug, Args, Serialize)]
pub struct SendArgs {
    /// Destination number in international format. Repeat the flag for up to
    /// 100 recipients.
    #[arg(long = "to", value_name = "NUMBER", required = true)]
    pub destination: Vec<String>,

    /// Message text.
    #[arg(long)]
    pub content: String,

    /// Sender ID or number shown to the recipient.
    #[arg(long, value_name = "SENDER")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
}

/// Filters for listing sent SMS messages.
#[derive(Debug, Args, Serialize)]
pub struct ViewSentArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Restrict to one SMTP username.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Filters for listing received SMS messages.
#[derive(Debug, Args, Serialize)]
pub struct ViewReceivedArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Start of the range as a Unix timestamp, as an alternative to
    /// `--start-date`.
    #[arg(long, value_name = "SECONDS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unix_start: Option<i64>,

    /// End of the range as a Unix timestamp.
    #[arg(long, value_name = "SECONDS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unix_end: Option<i64>,

    /// Restrict to one SMTP username.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Filters for the SMS usage summary.
#[derive(Debug, Args, Serialize)]
pub struct SummaryArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Sending and reviewing SMS messages.
#[derive(Debug, Subcommand)]
pub enum SmsCommand {
    /// Send an SMS to up to 100 numbers.
    Send(SendArgs),
    /// List sent messages.
    ViewSent(ViewSentArgs),
    /// List received messages.
    ViewReceived(ViewReceivedArgs),
    /// Summarize SMS usage over a time range.
    Summary(SummaryArgs),
}

impl SmsCommand {
    /// Execute the selected SMS command.
    ///
    /// # Arguments
    ///
    /// * `client` - Authenticated API client
    ///
    /// # Returns
    ///
    /// The `data` payload returned by the API.
    ///
    /// # Errors
    ///
    /// Propagates any transport or API error from the underlying request.
    pub fn run(&self, client: &Client) -> Result<Value> {
        match self {
            Self::Send(args) => client.post("/sms/send", args),
            Self::ViewSent(args) => client.post("/sms/view-sent", args),
            Self::ViewReceived(args) => client.post("/sms/view-received", args),
            Self::Summary(args) => client.post("/sms/summary", args),
        }
    }
}
