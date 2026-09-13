//! Subaccount endpoints under `/subaccount` and `/subaccounts`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::client::Client;

/// Arguments for creating a subaccount.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    /// Full name of the subaccount holder.
    #[arg(long)]
    pub fullname: String,

    /// Login address for the new subaccount.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount_email: Option<String>,

    /// Monthly email allowance.
    #[arg(long, value_name = "N")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,

    /// Grant the subaccount a dedicated IP.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_ip: Option<bool>,

    /// Enable email archiving for the subaccount.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archiving: Option<bool>,

    /// Require two-factor authentication for the subaccount.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce_2fa: Option<bool>,

    /// Allow the subaccount to send SMS.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_sms: Option<bool>,

    /// Monthly SMS allowance.
    #[arg(long, value_name = "N")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms_limit: Option<u64>,
}

/// Arguments for editing a subaccount.
#[derive(Debug, Args, Serialize)]
pub struct EditArgs {
    /// ID of the subaccount to change.
    #[arg(long)]
    pub id: String,

    /// New full name.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fullname: Option<String>,

    /// New monthly email allowance.
    #[arg(long, value_name = "N")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,

    /// Grant or revoke a dedicated IP.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedicated_ip: Option<bool>,

    /// Enable or disable email archiving.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archiving: Option<bool>,

    /// Require or stop requiring two-factor authentication.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce_2fa: Option<bool>,

    /// Enable or disable SMS sending.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_sms: Option<bool>,

    /// New monthly SMS allowance.
    #[arg(long, value_name = "N")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms_limit: Option<u64>,
}

/// Arguments for closing or reopening a subaccount.
///
/// Both endpoints take the same pair of fields, so one struct serves them.
#[derive(Debug, Args, Serialize)]
pub struct StatusArgs {
    /// ID of the subaccount.
    #[arg(long)]
    pub id: String,

    /// Address to notify about the status change.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// Filters for searching subaccounts.
#[derive(Debug, Args, Serialize)]
pub struct SearchArgs {
    /// Match search terms loosely rather than exactly.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuzzy_search: Option<bool>,

    /// Term to search for. Repeat the flag per term.
    #[arg(long = "term", value_name = "TEXT")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub search_terms: Vec<String>,

    /// Restrict to subaccounts in this state, such as `active` or `closed`.
    #[arg(long, value_name = "STATE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub states: Option<String>,

    /// Sort direction, `asc` or `desc`.
    #[arg(long, value_name = "DIRECTION")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<String>,

    /// Number of results per page.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,

    /// Continuation token from a previous page of results.
    #[arg(long, value_name = "TOKEN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_token: Option<String>,
}

/// Managing subaccounts on a parent account.
#[derive(Debug, Subcommand)]
pub enum SubaccountCommand {
    /// Create a subaccount. Rate limited by the API to 50 calls per hour.
    Add(AddArgs),
    /// Change an existing subaccount.
    Edit(EditArgs),
    /// Search subaccounts.
    Search(SearchArgs),
    /// Close an active subaccount.
    Close(StatusArgs),
    /// Reactivate a closed subaccount.
    Reopen(StatusArgs),
}

impl SubaccountCommand {
    /// Execute the selected subaccount command.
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
            Self::Add(args) => client.post("/subaccount/add", args),
            Self::Edit(args) => client.post("/subaccount/edit", args),
            // Note the plural path: this is the one endpoint in the family
            // that lives under `/subaccounts`.
            Self::Search(args) => client.post("/subaccounts/search", args),
            Self::Close(args) => client.post("/subaccount/close", args),
            Self::Reopen(args) => client.post("/subaccount/reopen", args),
        }
    }
}
