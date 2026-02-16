//! Command-line interface definition.

use clap::{Parser, Subcommand};

/// OBSIDIAN — A privacy-first L1 blockchain with native AI agents.
#[derive(Debug, Parser)]
#[command(name = "obsidian", version, about, long_about = None)]
pub struct Cli {
    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Command,
}

/// Available subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start the OBSIDIAN node.
    Run(RunOpts),

    /// Initialize a new node data directory.
    Init,
}

/// Options for the `run` subcommand.
#[derive(Debug, Parser)]
pub struct RunOpts {
    /// Path to the data directory.
    #[arg(long, default_value = "./data")]
    pub data_dir: String,

    /// P2P listen address.
    #[arg(long, default_value = "/ip4/0.0.0.0/tcp/30333")]
    pub listen: String,

    /// Run in development mode (single-node, auto-mining).
    #[arg(long)]
    pub dev: bool,

    /// Bootstrap peer multiaddresses.
    #[arg(long)]
    pub bootnodes: Vec<String>,

    /// Maximum number of peers.
    #[arg(long, default_value_t = 50)]
    pub max_peers: usize,
}
