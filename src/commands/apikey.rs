//! API key endpoints under `/api_keys`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::{Value, json};

use crate::args::{SendingSettings, SubaccountArgs};
use crate::client::Client;

/// Arguments for creating an API key.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub settings: SendingSettings,

    /// Endpoint path this key may call, such as `/email/send`. Repeat the flag
    /// to build the allowed set; omit it to permit every endpoint.
    #[arg(long = "endpoint", value_name = "PATH")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for changing an API key.
///
/// Serves both `edit` (which replaces the whole record) and `patch` (which
/// leaves omitted fields alone), since the two take identical bodies.
#[derive(Debug, Args, Serialize)]
pub struct EditArgs {
    /// ID of the key to change.
    #[arg(long)]
    pub id: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub settings: SendingSettings,

    /// Endpoint path this key may call. Repeat the flag per endpoint.
    #[arg(long = "endpoint", value_name = "PATH")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Filters for listing API keys.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    /// Show only the key with this ID.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// Match keys by description.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments identifying an API key to remove.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// ID of the key to remove.
    #[arg(long)]
    pub id: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing API keys.
#[derive(Debug, Subcommand)]
pub enum ApiKeyCommand {
    /// Create an API key. Rate limited by the API to 5 calls per minute.
    Add(AddArgs),
    /// Replace an API key's settings.
    Edit(EditArgs),
    /// Update only the API key settings you pass, leaving the rest alone.
    Patch(EditArgs),
    /// List API keys.
    View(ViewArgs),
    /// Remove an API key.
    Remove(RemoveArgs),
    /// Show which endpoints the key you are authenticating with may call.
    Permissions,
}

impl ApiKeyCommand {
    /// Execute the selected API key command.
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
            Self::Add(args) => client.post("/api_keys/add", args),
            Self::Edit(args) => client.post("/api_keys/edit", args),
            // The only difference from `edit` is the HTTP verb.
            Self::Patch(args) => client.patch("/api_keys/edit", args),
            Self::View(args) => client.post("/api_keys/view", args),
            Self::Remove(args) => client.post("/api_keys/remove", args),
            Self::Permissions => client.post("/api_keys/permissions", &json!({})),
        }
    }
}
