//! # OBSIDIAN Types
//!
//! Core type definitions and primitives for the OBSIDIAN blockchain.
//!
//! This crate provides the foundational data structures used across all
//! OBSIDIAN subsystems, including blocks, transactions, addresses, and
//! cryptographic primitives.

pub mod block;
pub mod crypto;
pub mod error;
pub mod transaction;

// Re-export commonly used types at the crate root.
pub use block::{Block, BlockHeader};
pub use crypto::{Address, Hash, Signature};
pub use error::ObsidianError;
pub use transaction::{Transaction, TransactionKind};

/// The current protocol version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Maximum block size in bytes (4 MB).
pub const MAX_BLOCK_SIZE: usize = 4 * 1024 * 1024;

/// Target block time in seconds.
pub const TARGET_BLOCK_TIME_SECS: u64 = 6;
