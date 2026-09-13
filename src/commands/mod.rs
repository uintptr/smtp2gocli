//! One module per SMTP2GO resource group.
//!
//! Each module exposes a `clap` subcommand enum with a `run` method that maps
//! the parsed arguments onto the matching API path.

pub mod account;
pub mod activity;
pub mod allowlist;
pub mod apikey;
pub mod archive;
pub mod domain;
pub mod email;
pub mod ipauth;
pub mod sender;
pub mod sms;
pub mod smtpuser;
pub mod stats;
pub mod subaccount;
pub mod suppression;
pub mod template;
pub mod webhook;
