//! Allowed-sender and allowed-recipient list endpoints.
//!
//! The two lists are near-identical in shape but use different JSON field
//! names and different extra settings (`mode` versus `enabled`), so each gets
//! its own argument structs while sharing the view filter.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::SubaccountArgs;
use crate::client::Client;

/// Filter shared by both lists' `view` commands.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Entries to add to or remove from the allowed senders list.
#[derive(Debug, Args, Serialize)]
pub struct SenderEntriesArgs {
    /// Email address or domain name. Repeat the flag per entry.
    #[arg(long = "entry", value_name = "EMAIL|DOMAIN", required = true)]
    pub allowed_senders: Vec<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// The full replacement contents of the allowed senders list.
#[derive(Debug, Args, Serialize)]
pub struct SenderUpdateArgs {
    /// Email address or domain name. Repeat the flag per entry. The list is
    /// replaced wholesale by the entries you pass.
    #[arg(long = "entry", value_name = "EMAIL|DOMAIN", required = true)]
    pub allowed_senders: Vec<String>,

    /// How the list is interpreted: as a whitelist, a blacklist, or disabled.
    #[arg(long)]
    pub mode: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Entries to add to or remove from the allowed recipients list.
#[derive(Debug, Args, Serialize)]
pub struct RecipientEntriesArgs {
    /// Email address or domain name. Repeat the flag per entry.
    #[arg(long = "entry", value_name = "EMAIL|DOMAIN", required = true)]
    pub allowed_recipients: Vec<String>,

    /// Turn the allowed recipients restriction on or off.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// The full replacement contents of the allowed recipients list.
#[derive(Debug, Args, Serialize)]
pub struct RecipientUpdateArgs {
    /// Email address or domain name. Repeat the flag per entry. The list is
    /// replaced wholesale by the entries you pass.
    #[arg(long = "entry", value_name = "EMAIL|DOMAIN", required = true)]
    pub allowed_recipients: Vec<String>,

    /// Turn the allowed recipients restriction on or off.
    #[arg(long)]
    pub enabled: bool,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing the allowed or restricted senders list.
#[derive(Debug, Subcommand)]
pub enum AllowedSendersCommand {
    /// Add entries to the list.
    Add(SenderEntriesArgs),
    /// Replace the whole list and set how it is interpreted.
    Update(SenderUpdateArgs),
    /// Show the list and the current restrict-senders mode.
    View(ViewArgs),
    /// Remove entries. Entries that are not present are ignored.
    Remove(SenderEntriesArgs),
}

impl AllowedSendersCommand {
    /// Execute the selected allowed-senders command.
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
            Self::Add(args) => client.post("/allowed_senders/add", args),
            Self::Update(args) => client.post("/allowed_senders/update", args),
            Self::View(args) => client.post("/allowed_senders/view", args),
            Self::Remove(args) => client.post("/allowed_senders/remove", args),
        }
    }
}

/// Managing the allowed recipients list.
#[derive(Debug, Subcommand)]
pub enum AllowedRecipientsCommand {
    /// Add entries to the list.
    Add(RecipientEntriesArgs),
    /// Replace the whole list and set whether it is enforced.
    Update(RecipientUpdateArgs),
    /// Show the list.
    View(ViewArgs),
    /// Remove entries. Entries that are not present are ignored.
    Remove(RecipientEntriesArgs),
}

impl AllowedRecipientsCommand {
    /// Execute the selected allowed-recipients command.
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
            Self::Add(args) => client.post("/allowed_recipients/add", args),
            Self::Update(args) => client.post("/allowed_recipients/update", args),
            Self::View(args) => client.post("/allowed_recipients/view", args),
            Self::Remove(args) => client.post("/allowed_recipients/remove", args),
        }
    }
}
