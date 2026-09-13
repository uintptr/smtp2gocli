//! Reporting endpoints under `/stats`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::{Value, json};

use crate::args::DateRange;
use crate::client::Client;

/// Filter shared by the bounce, spam, summary and unsubscribe reports.
#[derive(Debug, Args, Serialize)]
pub struct UsernameFilter {
    /// Limit the report to a single SMTP username.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

/// Arguments for the `/stats/email_history` report.
#[derive(Debug, Args, Serialize)]
pub struct HistoryArgs {
    /// Dimension to aggregate by, for example `sender`, `username`, `domain`
    /// or `subaccount`.
    #[arg(long, value_name = "FIELD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Restrict the report to these subaccount IDs. Repeat the flag per ID.
    #[arg(long = "subaccount", value_name = "ID")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subaccounts: Vec<String>,
}

/// Delivery statistics and account usage reports.
#[derive(Debug, Subcommand)]
pub enum StatsCommand {
    /// Summarize bounces and rejects over the last 30 days.
    Bounces(UsernameFilter),

    /// Show the current billing cycle: quota, emails sent, and remaining.
    Cycle,

    /// Break activity down by sender, username, domain or subaccount.
    History(HistoryArgs),

    /// Summarize spam complaints and rejects over the last 30 days.
    Spam(UsernameFilter),

    /// Combine the bounce, cycle, spam and unsubscribe reports in one call.
    ///
    /// This is the slowest of the reports, since it runs the other four.
    Summary(UsernameFilter),

    /// Summarize unsubscribes and rejects over the last 30 days.
    Unsubs(UsernameFilter),
}

impl StatsCommand {
    /// Execute the selected report.
    ///
    /// # Arguments
    ///
    /// * `client` - Authenticated API client
    ///
    /// # Returns
    ///
    /// The `data` payload of the report.
    ///
    /// # Errors
    ///
    /// Propagates any transport or API error from the underlying request.
    pub fn run(&self, client: &Client) -> Result<Value> {
        match self {
            Self::Bounces(args) => client.post("/stats/email_bounces", args),
            // This endpoint takes no parameters, but the API still expects a
            // JSON object rather than an empty body.
            Self::Cycle => client.post("/stats/email_cycle", &json!({})),
            Self::History(args) => client.post("/stats/email_history", args),
            Self::Spam(args) => client.post("/stats/email_spam", args),
            Self::Summary(args) => client.post("/stats/email_summary", args),
            Self::Unsubs(args) => client.post("/stats/email_unsubs", args),
        }
    }
}
