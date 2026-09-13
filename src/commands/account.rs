//! Account-level endpoints, plus a generic escape hatch.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde_json::{Value, json};

use crate::client::Client;

/// Dedicated IP address information.
#[derive(Debug, Subcommand)]
pub enum DedicatedIpCommand {
    /// List the dedicated IP addresses on this account.
    View,
}

impl DedicatedIpCommand {
    /// Execute the selected dedicated IP command.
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
            // The endpoint takes no parameters but still expects a JSON object.
            Self::View => client.post("/dedicated_ips/view", &json!({})),
        }
    }
}

/// Arguments for calling an arbitrary API endpoint.
#[derive(Debug, Args)]
pub struct RawArgs {
    /// Endpoint path beginning with `/`, for example `/stats/email_cycle`.
    #[arg(value_name = "PATH")]
    pub path: String,

    /// Request body as JSON, or `@file.json` to read it from a file.
    #[arg(long, value_name = "JSON", value_parser = crate::args::json_argument)]
    pub data: Option<Value>,

    /// Send the request as PATCH instead of POST.
    #[arg(long)]
    pub patch: bool,
}

impl RawArgs {
    /// Call an endpoint directly, bypassing the typed subcommands.
    ///
    /// This exists so an endpoint added to the API after this build still
    /// remains reachable without waiting for a new release.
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
        // An absent body still has to be an object; the API rejects an empty
        // request payload.
        let body = self.data.clone().unwrap_or_else(|| json!({}));
        let path = if self.path.starts_with('/') {
            self.path.clone()
        } else {
            format!("/{}", self.path)
        };

        if self.patch {
            client.patch(&path, &body)
        } else {
            client.post(&path, &body)
        }
    }
}
