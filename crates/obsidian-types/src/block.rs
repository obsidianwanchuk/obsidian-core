//! Block and block header definitions.
//!
//! A [`Block`] is the fundamental unit of the OBSIDIAN ledger. Each block
//! contains a header with metadata and a body of transactions.

use serde::{Deserialize, Serialize};

use crate::crypto::{Address, Hash};
use crate::transaction::Transaction;

/// The header of a block, containing all metadata required for
/// consensus and chain verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    /// Protocol version.
    pub version: u32,

    /// Block height (0 = genesis).
    pub height: u64,

    /// Unix timestamp of block production (seconds).
    pub timestamp: u64,

    /// Hash of the previous block header. [`Hash::ZERO`] for the genesis block.
    pub parent_hash: Hash,

    /// Merkle root of all transactions in the block body.
    pub transactions_root: Hash,

    /// Root hash of the world state after applying this block.
    pub state_root: Hash,

    /// Address of the validator that produced this block.
    pub proposer: Address,

    /// Optional Bitcoin block hash that this block is anchored to.
    pub btc_anchor: Option<Hash>,
}

impl BlockHeader {
    /// Compute the hash of this block header.
    ///
    /// The header is serialized deterministically with `serde_json` and
    /// then hashed with SHA-256.
    pub fn hash(&self) -> Hash {
        let encoded = serde_json::to_vec(self).expect("header serialization must not fail");
        Hash::digest(&encoded)
    }
}

/// A complete block consisting of a header and a list of transactions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    /// Block header.
    pub header: BlockHeader,

    /// Ordered list of transactions included in this block.
    pub transactions: Vec<Transaction>,
}

impl Block {
    /// Compute the hash of this block (delegates to the header hash).
    pub fn hash(&self) -> Hash {
        self.header.hash()
    }

    /// Return the block height.
    pub fn height(&self) -> u64 {
        self.header.height
    }

    /// Return the number of transactions in this block.
    pub fn tx_count(&self) -> usize {
        self.transactions.len()
    }

    /// Check if this is the genesis block.
    pub fn is_genesis(&self) -> bool {
        self.header.height == 0 && self.header.parent_hash.is_zero()
    }

    /// Build the genesis block with no transactions.
    pub fn genesis() -> Self {
        Self {
            header: BlockHeader {
                version: crate::PROTOCOL_VERSION,
                height: 0,
                timestamp: 0,
                parent_hash: Hash::ZERO,
                transactions_root: Hash::ZERO,
                state_root: Hash::ZERO,
                proposer: Address::ZERO,
                btc_anchor: None,
            },
            transactions: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genesis_block_is_genesis() {
        let genesis = Block::genesis();
        assert!(genesis.is_genesis());
        assert_eq!(genesis.height(), 0);
        assert_eq!(genesis.tx_count(), 0);
    }

    #[test]
    fn block_hash_is_deterministic() {
        let a = Block::genesis().hash();
        let b = Block::genesis().hash();
        assert_eq!(a, b);
    }
}
