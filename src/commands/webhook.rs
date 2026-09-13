//! Webhook endpoints under `/webhook`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::SubaccountArgs;
use crate::client::Client;

/// Arguments for registering a webhook.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    /// URL the webhook posts events to.
    #[arg(long)]
    pub url: String,

    /// Email event to subscribe to, such as `delivered` or `bounce`. Repeat
    /// the flag per event.
    #[arg(long = "event", value_name = "EVENT")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,

    /// SMS event to subscribe to. Repeat the flag per event.
    #[arg(long = "sms-event", value_name = "EVENT")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sms_events: Vec<String>,

    /// Extra header sent with each webhook request. Repeat the flag per
    /// header.
    #[arg(long = "header", value_name = "NAME: VALUE")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,

    /// Only fire for these SMTP usernames. Repeat the flag per username.
    #[arg(long = "username", value_name = "NAME")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub usernames: Vec<String>,

    /// Payload encoding, for example `json`.
    #[arg(long, value_name = "FORMAT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,

    /// Authentication scheme for the outgoing request, such as `bearer`.
    #[arg(long, value_name = "TYPE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_header_type: Option<String>,

    /// Credential sent with the chosen authentication scheme.
    #[arg(long, value_name = "VALUE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_header_value: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for editing a webhook.
#[derive(Debug, Args, Serialize)]
pub struct EditArgs {
    /// Numeric ID of the webhook to change.
    #[arg(long)]
    pub id: i64,

    /// New destination URL.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// Replacement email event. Repeat the flag per event.
    #[arg(long = "event", value_name = "EVENT")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,

    /// Replacement SMS event. Repeat the flag per event.
    #[arg(long = "sms-event", value_name = "EVENT")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sms_events: Vec<String>,

    /// Replacement extra header. Repeat the flag per header.
    #[arg(long = "header", value_name = "NAME: VALUE")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,

    /// Replacement username filter. Repeat the flag per username.
    #[arg(long = "username", value_name = "NAME")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub usernames: Vec<String>,

    /// Payload encoding, for example `json`.
    #[arg(long, value_name = "FORMAT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,

    /// Authentication scheme for the outgoing request.
    #[arg(long, value_name = "TYPE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_header_type: Option<String>,

    /// Credential sent with the chosen authentication scheme.
    #[arg(long, value_name = "VALUE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_header_value: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for listing webhooks.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments identifying a webhook to remove.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// Numeric ID of the webhook to remove.
    #[arg(long)]
    pub id: i64,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing event webhooks.
#[derive(Debug, Subcommand)]
pub enum WebhookCommand {
    /// Register a webhook.
    Add(AddArgs),
    /// Change an existing webhook.
    Edit(EditArgs),
    /// List configured webhooks.
    View(ViewArgs),
    /// Remove a webhook.
    Remove(RemoveArgs),
}

impl WebhookCommand {
    /// Execute the selected webhook command.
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
            Self::Add(args) => client.post("/webhook/add", args),
            Self::Edit(args) => client.post("/webhook/edit", args),
            Self::View(args) => client.post("/webhook/view", args),
            Self::Remove(args) => client.post("/webhook/remove", args),
        }
    }
}
