//! Archived-email endpoints under `/archive`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::DateRange;
use crate::client::Client;

/// Filters for searching archived email.
#[derive(Debug, Args, Serialize)]
pub struct SearchArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Maximum number of results to return, up to 5000.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,

    /// Restrict to one SMTP username.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// Match against the recipient address.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,

    /// Match against the header sender address.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,

    /// Match against the SMTP envelope sender.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub envelope_from: Option<String>,

    /// Match against the subject line.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,

    /// Match against message headers.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<String>,

    /// Continuation token from a previous page of results.
    #[arg(long, value_name = "TOKEN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_token: Option<String>,
}

/// Arguments identifying a single archived message.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    /// ID of the archived message to fetch.
    #[arg(long, value_name = "ID")]
    pub email_id: String,
}

/// Searching and reading archived email.
#[derive(Debug, Subcommand)]
pub enum ArchiveCommand {
    /// Search archived messages.
    Search(SearchArgs),
    /// Fetch the full content of one archived message.
    View(ViewArgs),
}

impl ArchiveCommand {
    /// Execute the selected archive command.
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
            Self::Search(args) => client.post("/archive/search", args),
            Self::View(args) => client.post("/archive/email", args),
        }
    }
}
