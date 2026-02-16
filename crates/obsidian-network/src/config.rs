//! Network configuration.

use serde::{Deserialize, Serialize};

/// Default listening port for the OBSIDIAN P2P network.
pub const DEFAULT_PORT: u16 = 30_333;

/// Configuration for the OBSIDIAN networking layer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// Address to listen on (e.g., `/ip4/0.0.0.0/tcp/30333`).
    pub listen_addr: String,

    /// Bootstrap peer multiaddresses for initial discovery.
    pub bootstrap_peers: Vec<String>,

    /// Maximum number of connected peers.
    pub max_peers: usize,

    /// Gossipsub topic for block announcements.
    pub block_topic: String,

    /// Gossipsub topic for transaction propagation.
    pub tx_topic: String,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            listen_addr: format!("/ip4/0.0.0.0/tcp/{DEFAULT_PORT}"),
            bootstrap_peers: Vec::new(),
            max_peers: 50,
            block_topic: "obsidian/blocks/1".to_string(),
            tx_topic: "obsidian/txs/1".to_string(),
        }
    }
}
