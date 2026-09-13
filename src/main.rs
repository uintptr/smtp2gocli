//! Command-line client for the SMTP2GO v3 API.

mod args;
mod cli;
mod client;
mod commands;
mod output;

use std::process::ExitCode;

use clap::Parser;
use tracing_subscriber::EnvFilter;

/// Configure logging.
///
/// Diagnostics go to stderr so stdout carries only the response payload, which
/// keeps the CLI usable in a pipeline. Verbosity is controlled by `RUST_LOG`.
fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(false)
        .init();
}

fn main() -> ExitCode {
    // Load a .env file if one exists, so an API key never has to appear in the
    // command line. A missing file is not an error.
    let _ = dotenvy::dotenv();
    init_tracing();

    let cli = cli::Cli::parse();
    let format = cli.output;

    match cli.run().and_then(|response| output::render(&response, format)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // `{:#}` prints the whole anyhow context chain on one line.
            tracing::error!("{error:#}");
            ExitCode::FAILURE
        }
    }
}
