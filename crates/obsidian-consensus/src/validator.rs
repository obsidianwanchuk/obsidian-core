//! Validator management and selection.
//!
//! Manages the active validator set and implements stake-weighted
//! proposer selection for each block slot.

use obsidian_types::crypto::{Address, Hash};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// A single validator in the network.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    /// The validator's on-chain address.
    pub address: Address,
    /// Total stake delegated to this validator (in smallest denomination).
    pub stake: u64,
    /// Human-readable moniker.
    pub moniker: String,
    /// Whether the validator is currently active (not slashed/jailed).
    pub active: bool,
}

/// The set of all registered validators.
///
/// Maintains an ordered map of validators and provides stake-weighted
/// proposer selection.
#[derive(Debug, Default)]
pub struct ValidatorSet {
    validators: BTreeMap<Address, Validator>,
}

impl ValidatorSet {
    /// Create an empty validator set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register or update a validator.
    pub fn insert(&mut self, validator: Validator) {
        self.validators.insert(validator.address, validator);
    }

    /// Remove a validator from the set.
    pub fn remove(&mut self, address: &Address) -> Option<Validator> {
        self.validators.remove(address)
    }

    /// Return the total stake across all active validators.
    pub fn total_stake(&self) -> u64 {
        self.validators
            .values()
            .filter(|v| v.active)
            .map(|v| v.stake)
            .sum()
    }

    /// Return the number of active validators.
    pub fn active_count(&self) -> usize {
        self.validators.values().filter(|v| v.active).count()
    }

    /// Select the block proposer for a given block height using a
    /// deterministic stake-weighted algorithm.
    ///
    /// The selection is seeded by the hash of the previous block combined
    /// with the height, ensuring unpredictable but verifiable selection.
    pub fn select_proposer(&self, height: u64, parent_hash: &Hash) -> Option<Address> {
        let active: Vec<&Validator> = self
            .validators
            .values()
            .filter(|v| v.active && v.stake > 0)
            .collect();

        if active.is_empty() {
            return None;
        }

        let total = self.total_stake();

        // Deterministic seed from height + parent hash.
        let mut hasher = Sha256::new();
        hasher.update(height.to_le_bytes());
        hasher.update(parent_hash.as_bytes());
        let seed: [u8; 32] = hasher.finalize().into();

        // Use the first 8 bytes of the seed as a u64 selection index.
        let index_bytes: [u8; 8] = seed[..8].try_into().unwrap();
        let selection = u64::from_le_bytes(index_bytes) % total;

        // Walk through validators in order until we find the one
        // corresponding to the selection index.
        let mut cumulative = 0u64;
        for validator in &active {
            cumulative += validator.stake;
            if selection < cumulative {
                return Some(validator.address);
            }
        }

        // Fallback (should not happen if total_stake > 0).
        active.last().map(|v| v.address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_validator(id: u8, stake: u64) -> Validator {
        Validator {
            address: Address([id; 20]),
            stake,
            moniker: format!("validator-{id}"),
            active: true,
        }
    }

    #[test]
    fn total_stake_sums_active_only() {
        let mut vs = ValidatorSet::new();
        vs.insert(make_validator(1, 1000));
        vs.insert(make_validator(2, 2000));

        let mut inactive = make_validator(3, 5000);
        inactive.active = false;
        vs.insert(inactive);

        assert_eq!(vs.total_stake(), 3000);
        assert_eq!(vs.active_count(), 2);
    }

    #[test]
    fn proposer_selection_is_deterministic() {
        let mut vs = ValidatorSet::new();
        vs.insert(make_validator(1, 1000));
        vs.insert(make_validator(2, 2000));
        vs.insert(make_validator(3, 3000));

        let parent = Hash::ZERO;
        let a = vs.select_proposer(42, &parent);
        let b = vs.select_proposer(42, &parent);
        assert_eq!(a, b);
    }
}
