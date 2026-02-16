//! Node lifecycle management.
//!
//! Handles initialization and execution of all OBSIDIAN subsystems.

use anyhow::Result;
use tracing::info;

use obsidian_agent::AgentRegistry;
use obsidian_consensus::ValidatorSet;
use obsidian_network::NetworkConfig;
use obsidian_privacy::Verifier;
use obsidian_types::Block;
use obsidian_vm::{Executor, StateStore};

use crate::cli::RunOpts;

/// Initialize a new node data directory.
pub async fn init() -> Result<()> {
    info!("initializing OBSIDIAN node data directory");

    // Create the genesis block.
    let genesis = Block::genesis();
    info!(hash = %genesis.hash(), "genesis block created");

    // TODO: Write genesis block and initial state to disk.

    info!("node initialization complete");
    Ok(())
}

/// Start the OBSIDIAN node with the given options.
pub async fn run(opts: RunOpts) -> Result<()> {
    info!(
        data_dir = %opts.data_dir,
        dev = opts.dev,
        "starting OBSIDIAN node"
    );

    // Initialize subsystems.
    let genesis = Block::genesis();
    info!(hash = %genesis.hash(), "loaded genesis block");

    // State and execution.
    let state = StateStore::new();
    let _executor = Executor::new(state);
    info!("VM executor initialized");

    // Consensus.
    let _validator_set = ValidatorSet::new();
    info!("consensus engine initialized");

    // Privacy.
    let _verifier = Verifier::new();
    info!("zk-SNARK verifier initialized");

    // Agent runtime.
    let _agent_registry = AgentRegistry::new();
    info!("agent runtime initialized");

    // Networking.
    let _net_config = NetworkConfig {
        listen_addr: opts.listen.clone(),
        bootstrap_peers: opts.bootnodes.clone(),
        max_peers: opts.max_peers,
        ..Default::default()
    };
    info!(listen = %opts.listen, "network layer initialized");

    info!("all subsystems online — OBSIDIAN node is running");

    if opts.dev {
        info!("running in development mode (single-node, auto-mining)");
    }

    // Keep the node alive.
    // In production, this would run the main event loop.
    tokio::signal::ctrl_c().await?;
    info!("shutdown signal received, stopping node");

    Ok(())
}
