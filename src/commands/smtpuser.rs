//! SMTP user endpoints under `/users/smtp`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::{SendingSettings, SubaccountArgs};
use crate::client::Client;

/// Arguments for creating or changing an SMTP user.
///
/// One struct covers `add`, `edit` and `patch`: the three endpoints take the
/// same body and differ only in the path and verb used to submit it.
#[derive(Debug, Args, Serialize)]
pub struct UserArgs {
    /// SMTP username.
    #[arg(long)]
    pub username: String,

    /// Password for SMTP authentication.
    ///
    /// Prefer piping this in rather than typing it literally, since command
    /// lines are visible to other processes and land in your shell history.
    #[arg(long, value_name = "PASSWORD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_password: Option<String>,

    /// Domain used for feedback and unsubscribe links.
    #[arg(long, value_name = "DOMAIN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_domain: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub settings: SendingSettings,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Filters for listing SMTP users.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    /// Show only this username.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments identifying an SMTP user to remove.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// Username to remove.
    #[arg(long)]
    pub username: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Managing SMTP relay users.
#[derive(Debug, Subcommand)]
pub enum SmtpUserCommand {
    /// Create an SMTP user.
    Add(UserArgs),
    /// Replace an SMTP user's settings.
    Edit(UserArgs),
    /// Update only the SMTP user settings you pass, leaving the rest alone.
    Patch(UserArgs),
    /// List SMTP users.
    View(ViewArgs),
    /// Remove an SMTP user.
    Remove(RemoveArgs),
}

impl SmtpUserCommand {
    /// Execute the selected SMTP user command.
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
            Self::Add(args) => client.post("/users/smtp/add", args),
            Self::Edit(args) => client.post("/users/smtp/edit", args),
            // The only difference from `edit` is the HTTP verb.
            Self::Patch(args) => client.patch("/users/smtp/edit", args),
            Self::View(args) => client.post("/users/smtp/view", args),
            Self::Remove(args) => client.post("/users/smtp/remove", args),
        }
    }
}
