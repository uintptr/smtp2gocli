//! Email template endpoints under `/template`.

use anyhow::Result;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::Value;

use crate::client::Client;

/// Arguments for creating a template.
#[derive(Debug, Args, Serialize)]
pub struct AddArgs {
    /// Identifier used to reference the template when sending.
    #[arg(long)]
    pub id: String,

    /// Human-readable template name.
    #[arg(long)]
    pub template_name: String,

    /// Subject line, which may contain template variables.
    #[arg(long)]
    pub subject: String,

    /// HTML body of the template.
    #[arg(long, value_name = "HTML")]
    pub html_body: String,

    /// Plain-text body of the template.
    #[arg(long, value_name = "TEXT")]
    pub text_body: String,

    /// Default variable values as JSON, or `@file.json` to read a file.
    #[arg(long, value_name = "JSON", value_parser = crate::args::json_argument)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_variables: Option<Value>,

    /// Tag to attach to the template. Repeat the flag per tag.
    #[arg(long = "tag", value_name = "TAG")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Arguments for editing a template.
#[derive(Debug, Args, Serialize)]
pub struct EditArgs {
    /// Identifier of the template to change.
    #[arg(long)]
    pub id: String,

    /// Rename the template to this identifier.
    #[arg(long, value_name = "ID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_id: Option<String>,

    /// New human-readable name.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_name: Option<String>,

    /// New subject line.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,

    /// New HTML body.
    #[arg(long, value_name = "HTML")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,

    /// New plain-text body.
    #[arg(long, value_name = "TEXT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,

    /// Replacement variable defaults as JSON, or `@file.json`.
    #[arg(long, value_name = "JSON", value_parser = crate::args::json_argument)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_variables: Option<Value>,

    /// Replacement tag. Repeat the flag per tag.
    #[arg(long = "tag", value_name = "TAG")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Arguments identifying one template.
#[derive(Debug, Args, Serialize)]
pub struct IdArgs {
    /// Template identifier.
    #[arg(long)]
    pub id: String,
}

/// Filters for searching templates.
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

    /// Only return templates carrying this tag. Repeat the flag per tag.
    #[arg(long = "tag", value_name = "TAG")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,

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

/// Managing reusable email templates.
#[derive(Debug, Subcommand)]
pub enum TemplateCommand {
    /// Create a template.
    Add(AddArgs),
    /// Change an existing template.
    Edit(EditArgs),
    /// Search templates.
    Search(SearchArgs),
    /// Show one template in full.
    View(IdArgs),
    /// Delete a template.
    Delete(IdArgs),
}

impl TemplateCommand {
    /// Execute the selected template command.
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
            Self::Add(args) => client.post("/template/add", args),
            Self::Edit(args) => client.post("/template/edit", args),
            Self::Search(args) => client.post("/template/search", args),
            Self::View(args) => client.post("/template/view", args),
            Self::Delete(args) => client.post("/template/delete", args),
        }
    }
}
