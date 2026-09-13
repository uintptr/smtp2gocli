//! Sender-domain endpoints under `/domain`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::args::SubaccountArgs;
use crate::client::Client;

/// Arguments for adding a sender domain.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    /// Domain to add. You must control its DNS to complete verification.
    #[arg(long)]
    pub domain: String,

    /// Subdomain used for open and click tracking links.
    #[arg(long, value_name = "SUBDOMAIN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_subdomain: Option<String>,

    /// Subdomain bounces are returned to.
    #[arg(long, value_name = "SUBDOMAIN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returnpath_subdomain: Option<String>,

    /// Attempt verification immediately rather than waiting for the periodic
    /// check.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_verify: Option<bool>,

    /// Request an SSL certificate for the tracking subdomain.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requisition_ssl: Option<bool>,

    /// Subaccount access rules as JSON, or `@file.json` to read a file.
    #[arg(long, value_name = "JSON", value_parser = crate::args::json_argument)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount_access: Option<Value>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for listing sender domains.
#[derive(Debug, Args, Serialize)]
pub struct ViewArgs {
    /// Show only this domain.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments identifying a domain to remove.
#[derive(Debug, Args, Serialize)]
pub struct RemoveArgs {
    /// Domain to remove.
    #[arg(long)]
    pub domain: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for forcing verification of a domain.
#[derive(Debug, Args, Serialize)]
pub struct VerifyArgs {
    /// Domain to verify.
    #[arg(long)]
    pub domain: String,

    /// Request an SSL certificate for the tracking subdomain.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requisition_ssl: Option<bool>,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for changing one of a domain's subdomains.
///
/// The same shape serves both the tracking and return-path endpoints, which
/// differ only in which subdomain they rename.
#[derive(Debug, Args, Serialize)]
pub struct SubdomainArgs {
    /// Domain the subdomain belongs to.
    #[arg(long)]
    pub domain: String,

    /// Current subdomain value.
    #[arg(long, value_name = "SUBDOMAIN")]
    pub old_subdomain: String,

    /// Replacement subdomain value.
    #[arg(long, value_name = "SUBDOMAIN")]
    pub new_subdomain: String,

    #[command(flatten)]
    #[serde(flatten)]
    pub subaccount: SubaccountArgs,
}

/// Arguments for granting subaccounts access to a verified domain.
#[derive(Debug, Args, Serialize)]
pub struct SubaccountAccessArgs {
    /// Domain to share.
    #[arg(long)]
    pub domain: String,

    /// Subaccount ID to grant access to. Repeat the flag per subaccount.
    #[arg(long = "subaccount", value_name = "ID", required = true)]
    pub subaccounts: Vec<String>,

    /// Also grant access to subaccounts created in future.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub future_subaccounts: Option<bool>,
}

/// Managing sender domains and their subdomains.
#[derive(Debug, Subcommand)]
pub enum DomainCommand {
    /// Add a sender domain to the account.
    Add(AddArgs),
    /// List sender domains and their verification status.
    View(ViewArgs),
    /// Remove a sender domain.
    Remove(RemoveArgs),
    /// Verify a domain now instead of waiting for the periodic check.
    Verify(VerifyArgs),
    /// Change a domain's open- and click-tracking subdomain.
    Tracking(SubdomainArgs),
    /// Change a domain's bounce return-path subdomain.
    Returnpath(SubdomainArgs),
    /// Let subaccounts send from a domain verified on the parent account.
    SubaccountAccess(SubaccountAccessArgs),
}

impl DomainCommand {
    /// Execute the selected domain command.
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
            Self::Add(args) => client.post("/domain/add", args),
            Self::View(args) => client.post("/domain/view", args),
            Self::Remove(args) => client.post("/domain/remove", args),
            Self::Verify(args) => client.post("/domain/verify", args),
            Self::Tracking(args) => client.post("/domain/tracking", args),
            Self::Returnpath(args) => client.post("/domain/returnpath", args),
            Self::SubaccountAccess(args) => client.post("/domain/subaccount_access", args),
        }
    }
}
