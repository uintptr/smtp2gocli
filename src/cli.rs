//! Top-level command-line interface definition and dispatch.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde_json::Value;

use crate::client::{Client, Region};
use crate::commands::{
    account::{DedicatedIpCommand, RawArgs},
    activity::ActivityCommand,
    allowlist::{AllowedRecipientsCommand, AllowedSendersCommand},
    apikey::ApiKeyCommand,
    archive::ArchiveCommand,
    domain::DomainCommand,
    email::EmailCommand,
    ipauth::IpAuthCommand,
    sender::SenderCommand,
    sms::SmsCommand,
    smtpuser::SmtpUserCommand,
    stats::StatsCommand,
    subaccount::SubaccountCommand,
    suppression::SuppressionCommand,
    template::TemplateCommand,
    webhook::WebhookCommand,
};
use crate::output::OutputFormat;

/// Help section the flags accepted by every subcommand are listed under.
const GLOBAL_HELP_HEADING: &str = "Global options";

/// Command-line client for the SMTP2GO v3 API.
#[derive(Debug, Parser)]
#[command(
    name = "smtp2go",
    version,
    about,
    long_about = "Send mail and manage an SMTP2GO account from the command line.\n\n\
                  Authenticate with --api-key, the SMTP2GO_API_KEY environment \
                  variable, or a .env file in the working directory.",
    propagate_version = true
)]
pub struct Cli {
    // `help_heading` groups these under their own section, so a subcommand's
    // own flags are not buried among the ones every subcommand accepts.
    /// SMTP2GO API key. Falls back to the environment or a .env file.
    #[arg(
        long,
        global = true,
        env = "SMTP2GO_API_KEY",
        hide_env_values = true,
        help_heading = GLOBAL_HELP_HEADING
    )]
    pub api_key: Option<String>,

    /// Regional endpoint to call. `global` routes to the nearest region.
    #[arg(
        long,
        global = true,
        env = "SMTP2GO_REGION",
        value_enum,
        default_value_t = Region::Global,
        help_heading = GLOBAL_HELP_HEADING
    )]
    pub region: Region,

    /// How to render the response.
    #[arg(
        short,
        long,
        global = true,
        value_enum,
        default_value_t = OutputFormat::Pretty,
        help_heading = GLOBAL_HELP_HEADING
    )]
    pub output: OutputFormat,

    /// How many times to retry a rate-limited or failing request.
    #[arg(
        long,
        global = true,
        default_value_t = 4,
        value_name = "N",
        help_heading = GLOBAL_HELP_HEADING
    )]
    pub max_retries: u32,

    /// Suppress progress indicators on stderr.
    #[arg(short, long, global = true, help_heading = GLOBAL_HELP_HEADING)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Command,
}

/// The resource groups exposed by the CLI.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Send and search email.
    #[command(subcommand)]
    Email(EmailCommand),

    /// Search account activity events.
    #[command(subcommand)]
    Activity(ActivityCommand),

    /// Search and read archived email.
    #[command(subcommand)]
    Archive(ArchiveCommand),

    /// Send and review SMS messages.
    #[command(subcommand)]
    Sms(SmsCommand),

    /// Delivery statistics and account usage.
    #[command(subcommand)]
    Stats(StatsCommand),

    /// Manage sender domains.
    #[command(subcommand)]
    Domain(DomainCommand),

    /// Manage individually verified sender addresses.
    #[command(subcommand)]
    Sender(SenderCommand),

    /// Manage email templates.
    #[command(subcommand)]
    Template(TemplateCommand),

    /// Manage event webhooks.
    #[command(subcommand)]
    Webhook(WebhookCommand),

    /// Manage the suppression list.
    #[command(subcommand)]
    Suppression(SuppressionCommand),

    /// Manage subaccounts.
    #[command(subcommand)]
    Subaccount(SubaccountCommand),

    /// Manage API keys.
    #[command(subcommand)]
    ApiKey(ApiKeyCommand),

    /// Manage SMTP relay users.
    #[command(subcommand)]
    SmtpUser(SmtpUserCommand),

    /// Manage IP-address-authenticated senders.
    #[command(subcommand)]
    IpAuth(IpAuthCommand),

    /// Manage the allowed or restricted senders list.
    #[command(subcommand)]
    AllowedSenders(AllowedSendersCommand),

    /// Manage the allowed recipients list.
    #[command(subcommand)]
    AllowedRecipients(AllowedRecipientsCommand),

    /// Show dedicated IP addresses.
    #[command(subcommand)]
    DedicatedIps(DedicatedIpCommand),

    /// Call any API endpoint directly with a JSON body.
    Raw(RawArgs),
}

impl Cli {
    /// Build the API client this invocation should use.
    ///
    /// # Returns
    ///
    /// A client authenticated with the resolved API key.
    ///
    /// # Errors
    ///
    /// Returns an error if no API key was supplied by any means.
    fn client(&self) -> Result<Client> {
        let api_key = self.api_key.as_deref().context(
            "no API key supplied; pass --api-key, or set SMTP2GO_API_KEY in the \
             environment or in a .env file",
        )?;

        Ok(Client::new(api_key, self.region, self.max_retries, !self.quiet))
    }

    /// Run the selected command and return its response payload.
    ///
    /// # Returns
    ///
    /// The `data` payload the API returned, ready to be rendered.
    ///
    /// # Errors
    ///
    /// Returns an error if the API key is missing, a referenced file cannot be
    /// read, or the API rejects the request.
    pub fn run(self) -> Result<Value> {
        let client = self.client()?;
        let show_progress = !self.quiet;

        match self.command {
            Command::Email(command) => command.run(&client, show_progress),
            Command::Activity(command) => command.run(&client),
            Command::Archive(command) => command.run(&client),
            Command::Sms(command) => command.run(&client),
            Command::Stats(command) => command.run(&client),
            Command::Domain(command) => command.run(&client),
            Command::Sender(command) => command.run(&client),
            Command::Template(command) => command.run(&client),
            Command::Webhook(command) => command.run(&client),
            Command::Suppression(command) => command.run(&client),
            Command::Subaccount(command) => command.run(&client),
            Command::ApiKey(command) => command.run(&client),
            Command::SmtpUser(command) => command.run(&client),
            Command::IpAuth(command) => command.run(&client),
            Command::AllowedSenders(command) => command.run(&client),
            Command::AllowedRecipients(command) => command.run(&client),
            Command::DedicatedIps(command) => command.run(&client),
            Command::Raw(args) => args.run(&client),
        }
    }
}

#[cfg(test)]
mod tests {
    // Test assertions rely on panicking to signal failure, which is exactly
    // what these restriction lints forbid in production code.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        // clap can detect structural mistakes (duplicate flags, bad defaults)
        // only at runtime, so this asserts the whole tree builds.
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_a_minimal_send() {
        // Arrange / Act
        let cli = Cli::try_parse_from([
            "smtp2go",
            "--api-key",
            "api-test",
            "email",
            "send",
            "--sender",
            "a@example.com",
            "--to",
            "b@example.com",
            "--subject",
            "hi",
            "--text-body",
            "hello",
        ])
        .expect("a minimal send must parse");

        // Assert
        assert_eq!(cli.api_key.as_deref(), Some("api-test"));
        assert_eq!(cli.region, Region::Global);
        assert!(matches!(cli.command, Command::Email(EmailCommand::Send(_))));
    }

    #[test]
    fn repeated_recipient_flags_accumulate() {
        // Arrange / Act
        let cli = Cli::try_parse_from([
            "smtp2go",
            "email",
            "send",
            "--sender",
            "a@example.com",
            "--to",
            "b@example.com",
            "--to",
            "c@example.com",
            "--text-body",
            "hi",
        ])
        .expect("repeated --to must parse");

        // Assert
        match cli.command {
            Command::Email(EmailCommand::Send(args)) => assert_eq!(args.to.len(), 2),
            other => panic!("expected an email send command, got {other:?}"),
        }
    }

    #[test]
    fn boolean_flags_accept_bare_and_explicit_forms() {
        // Arrange / Act: bare --fuzzy means true.
        let bare = Cli::try_parse_from(["smtp2go", "suppression", "view", "--fuzzy"]).expect("bare flag must parse");
        // And an explicit value can turn it off.
        let explicit = Cli::try_parse_from(["smtp2go", "suppression", "view", "--fuzzy", "false"])
            .expect("explicit value must parse");

        // Assert
        match (bare.command, explicit.command) {
            (
                Command::Suppression(SuppressionCommand::View(bare)),
                Command::Suppression(SuppressionCommand::View(explicit)),
            ) => {
                assert_eq!(bare.fuzzy, Some(true));
                assert_eq!(explicit.fuzzy, Some(false));
            }
            other => panic!("expected two suppression view commands, got {other:?}"),
        }
    }

    #[test]
    fn conflicting_body_flags_are_rejected() {
        // Arrange / Act / Assert: --html-body and --html-file are mutually
        // exclusive, so supplying both must fail during parsing.
        assert!(
            Cli::try_parse_from([
                "smtp2go",
                "email",
                "send",
                "--sender",
                "a@example.com",
                "--to",
                "b@example.com",
                "--html-body",
                "<p>hi</p>",
                "--html-file",
                "body.html",
            ])
            .is_err()
        );
    }

    #[test]
    fn missing_required_sender_is_rejected() {
        // Arrange / Act / Assert
        assert!(Cli::try_parse_from(["smtp2go", "email", "send", "--to", "b@example.com"]).is_err());
    }

    #[test]
    fn region_flag_selects_a_regional_endpoint() {
        // Arrange / Act
        let cli = Cli::try_parse_from(["smtp2go", "--region", "eu", "stats", "cycle"]).expect("region flag must parse");

        // Assert
        assert_eq!(cli.region, Region::Eu);
        assert_eq!(cli.region.base_url(), "https://eu-api.smtp2go.com/v3");
    }

    #[test]
    fn activity_search_region_is_separate_from_the_global_region() {
        // Arrange / Act: these used to share the clap id `region` with
        // different types, which panicked on every `activity search` (#1).
        let cli = Cli::try_parse_from(["smtp2go", "--region", "eu", "activity", "search", "--search-region", "au"])
            .expect("both region flags must parse");

        // Assert
        assert_eq!(cli.region, Region::Eu);
        let Command::Activity(ActivityCommand::Search(args)) = cli.command else {
            panic!("expected an activity search");
        };
        let body = serde_json::to_value(&args).expect("search args must serialize");
        assert_eq!(body.get("region").and_then(Value::as_str), Some("au"));
    }

    #[test]
    fn activity_search_parses_without_a_search_region() {
        // Arrange / Act
        let cli = Cli::try_parse_from(["smtp2go", "activity", "search"]).expect("a bare search must parse");

        // Assert: the optional field stays out of the request body.
        let Command::Activity(ActivityCommand::Search(args)) = cli.command else {
            panic!("expected an activity search");
        };
        let body = serde_json::to_value(&args).expect("search args must serialize");
        assert!(body.get("region").is_none());
    }

    #[test]
    fn building_a_client_without_a_key_fails() {
        // Arrange
        let cli = Cli::try_parse_from(["smtp2go", "stats", "cycle"]).expect("the command itself is valid");

        // Act / Assert: only meaningful when the ambient environment has no
        // key, which `client()` cannot see because clap already resolved it.
        if cli.api_key.is_none() {
            assert!(cli.client().is_err());
        }
    }
}
