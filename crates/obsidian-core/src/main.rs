//! OBSIDIAN Node
//!
//! The main entry point for the OBSIDIAN blockchain node.

use clap::Parser;
use tracing::info;
use tracing_subscriber::EnvFilter;

mod cli;
mod node;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize structured logging.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(true)
        .init();

    let args = cli::Cli::parse();

    info!(
        version = env!("CARGO_PKG_VERSION"),
        "starting OBSIDIAN node"
    );

    match args.command {
        cli::Command::Run(opts) => node::run(opts).await?,
        cli::Command::Init => node::init().await?,
    }

    Ok(())
}
