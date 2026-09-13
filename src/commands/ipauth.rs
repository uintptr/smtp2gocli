//! IP Auth endpoints under `/ip_auth`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::{SendingSettings, SubaccountArgs};
use crate::client::Client;

/// Arguments for changing an IP Auth entry.
#[derive(Debug, Args, Serialize)]
pub struct EditArgs {
    /// IP address the entry authorizes.
    #[arg(long, value_name = "IP")]
    pub ip_address: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub settings: SendingSettings,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Filters for listing IP Auth entries.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    /// Show only the entry for this IP address.
    #[arg(long, value_name = "IP")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments identifying an IP Auth entry to remove.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// IP address whose entry should be removed.
    #[arg(long, value_name = "IP")]
    pub ip_address: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing IP-address-authenticated senders.
#[derive(Debug, Subcommand)]
pub enum IpAuthCommand {
    /// List IP Auth entries.
    View(ViewArgs),
    /// Update only the IP Auth settings you pass, leaving the rest alone.
    // Boxed because the shared settings block makes this variant much larger
    // than the others. A plain comment keeps it out of the `--help` text.
    Patch(Box<EditArgs>),
    /// Remove an IP Auth entry.
    Remove(RemoveArgs),
}

impl IpAuthCommand {
    /// Execute the selected IP Auth command.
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
            Self::View(args) => client.post("/ip_auth/view", args),
            Self::Patch(args) => client.patch("/ip_auth/edit", args),
            Self::Remove(args) => client.post("/ip_auth/remove", args),
        }
    }
}
