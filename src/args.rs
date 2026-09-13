//! Argument groups shared by more than one subcommand.
//!
//! Each struct here derives both [`clap::Args`] and [`serde::Serialize`]. That
//! is the central trick of this CLI: one declaration defines the command-line
//! flags *and* the JSON request body, so the two can never drift apart. The
//! two derives read different attribute namespaces (`#[arg(..)]` vs
//! `#[serde(..)]`), so they coexist on the same field without conflict.
//!
//! A Python analogue would be a single dataclass used as both an `argparse`
//! spec and the `json.dumps` payload.

use std::fs;

use clap::Args;
use serde::Serialize;
use serde_json::Value;

/// Parse a command-line argument that carries JSON.
///
/// Accepts the JSON literally, or as `@path/to/file.json` to read it from a
/// file. Wiring this in as a clap `value_parser` means malformed input is
/// rejected during argument parsing, with clap's own error formatting, rather
/// than surfacing later as a confusing API rejection.
///
/// # Arguments
///
/// * `raw` - The raw argument text, either JSON or `@path`
///
/// # Returns
///
/// The parsed JSON value.
///
/// # Errors
///
/// Returns the message clap should display if the file cannot be read or the
/// text is not valid JSON.
pub fn json_argument(raw: &str) -> Result<Value, String> {
    let text = match raw.strip_prefix('@') {
        Some(path) => fs::read_to_string(path).map_err(|err| format!("cannot read {path}: {err}"))?,
        None => raw.to_owned(),
    };
    serde_json::from_str(&text).map_err(|err| format!("invalid JSON: {err}"))
}

/// Targets a call at a subaccount using the parent account's API key.
///
/// Only flattened into the subcommands whose endpoint documents support for
/// it; sending it elsewhere would trip the API's payload validation.
#[derive(Debug, Clone, Args, Serialize)]
pub struct SubaccountArgs {
    /// Run this call against the given subaccount, using the parent API key.
    #[arg(long, value_name = "ID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount_id: Option<String>,
}

/// The sending-behaviour settings block shared by API keys, IP Auth entries
/// and SMTP users.
///
/// All fields are optional: the API treats an absent key as "leave unchanged",
/// which is why every one is an `Option` with `skip_serializing_if`. Without
/// that, serde would emit explicit `null`s and blank out settings the user
/// never mentioned.
///
/// The boolean flags accept both `--flag` (meaning true) and an explicit
/// `--flag false`, so a setting can be turned off as well as on.
#[derive(Debug, Clone, Args, Serialize)]
pub struct SendingSettings {
    /// Human-readable label for this credential.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Enable a per-credential rate limit.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_ratelimit: Option<bool>,

    /// Number of emails allowed per rate-limit period.
    #[arg(long, value_name = "N")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_ratelimit_value: Option<u64>,

    /// Rate-limit window, for example `hour` or `day`.
    #[arg(long, value_name = "PERIOD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_ratelimit_period: Option<String>,

    /// Dedicated IP pool ID to send through.
    #[arg(long, value_name = "ID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_pool: Option<u64>,

    /// Enable feedback (unsubscribe) links.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_enabled: Option<bool>,

    /// HTML shown on the feedback/unsubscribe page.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_html: Option<String>,

    /// Plain-text equivalent of the feedback page.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_text: Option<String>,

    /// Track when recipients open messages.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_tracking_enabled: Option<bool>,

    /// Track when recipients click links.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click_tracking_enabled: Option<bool>,

    /// Archive messages sent with this credential.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_enabled: Option<bool>,

    /// Address that receives audit copies of sent mail.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audit_email: Option<String>,

    /// Address that receives bounce notifications.
    #[arg(long, value_name = "EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounce_notifications: Option<String>,

    /// Credential status, for example `enabled` or `disabled`.
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The date-range filter shared by the reporting and search endpoints.
#[derive(Debug, Clone, Args, Serialize)]
pub struct DateRange {
    /// Start of the range, for example `2026-09-01` or `2026-09-01T00:00:00Z`.
    #[arg(long, value_name = "DATE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,

    /// End of the range, in the same format as `--start-date`.
    #[arg(long, value_name = "DATE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

#[cfg(test)]
mod tests {
    // Test assertions rely on panicking to signal failure, which is exactly
    // what these restriction lints forbid in production code.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn parses_a_json_literal() {
        // Arrange / Act
        let value = json_argument(r#"{"name":"Ada"}"#).expect("valid JSON literal");

        // Assert
        assert_eq!(value.get("name").and_then(Value::as_str), Some("Ada"));
    }

    #[test]
    fn rejects_malformed_json() {
        // Arrange / Act / Assert
        assert!(json_argument("{not json").is_err());
    }

    #[test]
    fn reports_a_missing_file_by_name() {
        // Arrange / Act
        let error = json_argument("@/nonexistent/path.json").expect_err("file is missing");

        // Assert
        assert!(error.contains("/nonexistent/path.json"));
    }

    #[test]
    fn optional_settings_serialize_to_an_empty_object() {
        // Arrange: a settings block where the user set nothing.
        let settings = SendingSettings {
            description: None,
            custom_ratelimit: None,
            custom_ratelimit_value: None,
            custom_ratelimit_period: None,
            ip_pool: None,
            feedback_enabled: None,
            feedback_html: None,
            feedback_text: None,
            open_tracking_enabled: None,
            click_tracking_enabled: None,
            archive_enabled: None,
            audit_email: None,
            bounce_notifications: None,
            status: None,
        };

        // Act
        let body = serde_json::to_value(&settings).expect("settings serialize");

        // Assert: unset fields must be absent, not null, or the API would
        // interpret them as an instruction to clear the setting.
        assert_eq!(body, serde_json::json!({}));
    }

    #[test]
    fn set_settings_fields_are_serialized() {
        // Arrange
        let settings = SendingSettings {
            description: Some("ci key".to_owned()),
            custom_ratelimit: Some(false),
            custom_ratelimit_value: None,
            custom_ratelimit_period: None,
            ip_pool: None,
            feedback_enabled: None,
            feedback_html: None,
            feedback_text: None,
            open_tracking_enabled: Some(true),
            click_tracking_enabled: None,
            archive_enabled: None,
            audit_email: None,
            bounce_notifications: None,
            status: None,
        };

        // Act
        let body = serde_json::to_value(&settings).expect("settings serialize");

        // Assert
        assert_eq!(body.get("description").and_then(Value::as_str), Some("ci key"));
        assert_eq!(body.get("open_tracking_enabled").and_then(Value::as_bool), Some(true));
        assert_eq!(
            body.get("custom_ratelimit").and_then(Value::as_bool),
            Some(false),
            "false must still be sent"
        );
        assert!(body.get("ip_pool").is_none());
    }
}
