//! Single sender email endpoints under `/single_sender_emails`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::SubaccountArgs;
use crate::client::Client;

/// Arguments for adding a single sender address.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    /// Address to verify as a sender. A verification email is sent to it.
    #[arg(long, value_name = "EMAIL")]
    pub email_address: String,

    /// Custom message included in the verification email.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for listing single sender addresses.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    /// Show only this address.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments identifying a single sender address to remove.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// Address to remove.
    #[arg(long, value_name = "EMAIL")]
    pub email_address: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing individually verified sender addresses.
#[derive(Debug, Subcommand)]
pub enum SenderCommand {
    /// Add a sender address, or resend its verification email.
    Add(AddArgs),
    /// List sender addresses and their verification status.
    View(ViewArgs),
    /// Remove a sender address.
    Remove(RemoveArgs),
}

impl SenderCommand {
    /// Execute the selected sender command.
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
            Self::Add(args) => client.post("/single_sender_emails/add", args),
            Self::View(args) => client.post("/single_sender_emails/view", args),
            Self::Remove(args) => client.post("/single_sender_emails/remove", args),
        }
    }
}
