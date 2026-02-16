//! # OBSIDIAN Network
//!
//! Peer-to-peer networking layer built on [libp2p](https://libp2p.io/).
//!
//! ## Protocols
//!
//! - **Block Gossip** — New blocks are propagated via a gossipsub topic.
//! - **Transaction Gossip** — Pending transactions are broadcast to peers.
//! - **Peer Discovery** — Kademlia DHT for decentralized peer discovery.
//! - **Block Sync** — Request/response protocol for historical block sync.

pub mod config;
pub mod protocol;

pub use config::NetworkConfig;
pub use protocol::{GossipMessage, MessageKind};
