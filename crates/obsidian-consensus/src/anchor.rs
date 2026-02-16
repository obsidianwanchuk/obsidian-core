//! Bitcoin anchoring mechanism.
//!
//! Periodically commits a hash of the OBSIDIAN chain state to the
//! Bitcoin blockchain, inheriting Bitcoin's immutability guarantees
//! for finalized OBSIDIAN blocks.

use obsidian_types::crypto::Hash;
use serde::{Deserialize, Serialize};
use tracing::info;

/// The number of OBSIDIAN blocks between each Bitcoin anchor.
pub const ANCHOR_INTERVAL: u64 = 100;

/// A record of a Bitcoin anchor commitment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BtcAnchor {
    /// The OBSIDIAN block height that was anchored.
    pub obsidian_height: u64,

    /// The OBSIDIAN state root committed to Bitcoin.
    pub state_root: Hash,

    /// The Bitcoin transaction ID containing the anchor.
    pub btc_txid: Option<Hash>,

    /// The Bitcoin block hash containing the anchor transaction.
    pub btc_block_hash: Option<Hash>,

    /// Unix timestamp when the anchor was submitted.
    pub timestamp: u64,
}

impl BtcAnchor {
    /// Create a new anchor commitment for a given OBSIDIAN height.
    pub fn new(height: u64, state_root: Hash, timestamp: u64) -> Self {
        info!(
            height,
            state_root = %state_root,
            "creating BTC anchor commitment"
        );

        Self {
            obsidian_height: height,
            state_root,
            btc_txid: None,
            btc_block_hash: None,
            timestamp,
        }
    }

    /// Check whether this anchor should be created for the given height.
    pub fn should_anchor(height: u64) -> bool {
        height > 0 && height % ANCHOR_INTERVAL == 0
    }

    /// Returns `true` if the anchor has been confirmed on Bitcoin.
    pub fn is_confirmed(&self) -> bool {
        self.btc_txid.is_some() && self.btc_block_hash.is_some()
    }

    /// Record the Bitcoin transaction details after the anchor is published.
    pub fn confirm(&mut self, btc_txid: Hash, btc_block_hash: Hash) {
        info!(
            height = self.obsidian_height,
            btc_txid = %btc_txid,
            "BTC anchor confirmed"
        );
        self.btc_txid = Some(btc_txid);
        self.btc_block_hash = Some(btc_block_hash);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_anchor_at_intervals() {
        assert!(!BtcAnchor::should_anchor(0));
        assert!(!BtcAnchor::should_anchor(50));
        assert!(BtcAnchor::should_anchor(100));
        assert!(BtcAnchor::should_anchor(200));
        assert!(!BtcAnchor::should_anchor(150));
    }

    #[test]
    fn anchor_starts_unconfirmed() {
        let anchor = BtcAnchor::new(100, Hash::ZERO, 1_700_000_000);
        assert!(!anchor.is_confirmed());
    }
}
