//! The `/activity/search` endpoint.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::DateRange;
use crate::client::Client;

/// Filters for an activity search.
#[derive(Debug, Args, Serialize)]
pub struct SearchArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Free-text search across the indexed activity fields.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,

    /// Match a specific message ID.
    #[arg(long, value_name = "ID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_email_id: Option<String>,

    /// Match against the subject line.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_subject: Option<String>,

    /// Match against the sender address.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_sender: Option<String>,

    /// Match against the recipient address.
    #[arg(long, value_name = "ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_recipient: Option<String>,

    /// Restrict to these SMTP usernames. Repeat the flag per username.
    #[arg(long = "username", value_name = "NAME")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub search_usernames: Vec<String>,

    /// Restrict to these subaccount IDs. Repeat the flag per ID.
    #[arg(long = "subaccount", value_name = "ID")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subaccounts: Vec<String>,

    /// Maximum events to return, up to 1000. The response still reports the
    /// full match count, which may be larger.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,

    /// Continuation token from a previous page of results.
    #[arg(long, value_name = "TOKEN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_token: Option<String>,

    /// Return only the most recent event per message.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_latest: Option<bool>,

    /// Return only the most recent event per message, ordered by send time.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_latest_by_sent: Option<bool>,

    /// Event types to include, such as `open`, `click`, `bounce` or
    /// `unsubscribe`. Repeat the flag per type.
    #[arg(long = "event-type", value_name = "TYPE")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub event_types: Vec<String>,

    /// Include message headers in each result.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_headers: Option<bool>,

    /// Custom header name to include. Repeat the flag per header.
    #[arg(long = "custom-header", value_name = "NAME")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub custom_headers: Vec<String>,

    // Not the global `--region`, which picks the API endpoint. The field needs
    // its own clap id: if both were `region`, clap would panic when reading
    // one of them as the wrong type.
    /// Search activity recorded in this region instead of the master
    /// account's home region. Useful when subaccounts live in other regions.
    #[arg(long = "search-region", value_name = "REGION", value_parser = ["us", "eu", "au"])]
    #[serde(rename = "region", skip_serializing_if = "Option::is_none")]
    pub search_region: Option<String>,
}

/// Account activity events: opens, clicks, bounces and unsubscribes.
#[derive(Debug, Subcommand)]
pub enum ActivityCommand {
    /// Search activity events.
    ///
    /// Rate limited by the API to 60 requests per minute.
    Search(SearchArgs),
}

impl ActivityCommand {
    /// Execute the activity search.
    ///
    /// # Arguments
    ///
    /// * `client` - Authenticated API client
    ///
    /// # Returns
    ///
    /// The matching events and the total match count.
    ///
    /// # Errors
    ///
    /// Propagates any transport or API error from the underlying request.
    pub fn run(&self, client: &Client) -> Result<Value> {
        match self {
            Self::Search(args) => client.post("/activity/search", args),
        }
    }
}
