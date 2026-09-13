//! Suppression-list endpoints under `/suppression`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::{DateRange, SubaccountArgs};
use crate::client::Client;

/// Arguments for suppressing an address or domain.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    /// Address or domain to suppress.
    #[arg(long, value_name = "EMAIL")]
    pub email_address: String,

    /// Note recorded alongside the suppression.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_description: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for lifting a suppression.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// Address or domain to unsuppress.
    #[arg(long, value_name = "EMAIL")]
    pub email_address: String,

    /// Suppression reason to clear, such as `bounce` or `unsubscribe`. Repeat
    /// the flag per reason.
    #[arg(long = "reason", value_name = "REASON", required = true)]
    pub reasons: Vec<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Filters for listing suppressions.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub range: DateRange,

    /// Show suppressions for this address or domain.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,

    /// Match addresses loosely rather than exactly.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuzzy: Option<bool>,

    /// Filter by a single suppression reason.
    #[arg(long, value_name = "REASON")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,

    /// Filter by several reasons. Repeat the flag per reason.
    #[arg(long = "reasons", value_name = "REASON")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<String>,

    /// Filter by a single recipient address.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,

    /// Filter by several recipients. Repeat the flag per address.
    #[arg(long = "recipients", value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recipients: Vec<String>,

    /// Filter by a single suppression type.
    #[arg(long, value_name = "TYPE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppression_type: Option<String>,

    /// Filter by several types. Repeat the flag per type.
    #[arg(long = "suppression-types", value_name = "TYPE")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suppression_types: Vec<String>,

    /// Wildcard pattern to match addresses against.
    #[arg(long, value_name = "PATTERN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wildcard: Option<String>,

    /// Sort order for the results.
    #[arg(long, value_name = "ORDER")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,

    /// Continuation token from a previous page of results.
    #[arg(long, value_name = "TOKEN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_token: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing the suppression list.
#[derive(Debug, Subcommand)]
pub enum SuppressionCommand {
    /// Suppress an address or domain.
    Add(AddArgs),
    /// List suppressed addresses and domains.
    // Boxed because its many filters make this variant much larger than the
    // others. A plain comment keeps it out of the `--help` text.
    View(Box<ViewArgs>),
    /// Lift a suppression.
    Remove(RemoveArgs),
}

impl SuppressionCommand {
    /// Execute the selected suppression command.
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
            Self::Add(args) => client.post("/suppression/add", args),
            Self::View(args) => client.post("/suppression/view", args),
            Self::Remove(args) => client.post("/suppression/remove", args),
        }
    }
}
