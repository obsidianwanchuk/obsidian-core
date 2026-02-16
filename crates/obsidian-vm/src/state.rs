//! In-memory state storage.
//!
//! [`StateStore`] provides a minimal key-value world state used by the
//! executor. A production implementation would be backed by a Merkle
//! Patricia trie for efficient proof generation.

use std::collections::HashMap;

use obsidian_types::{Address, Hash, ObsidianError};

/// Account state within the world state.
#[derive(Debug, Clone)]
pub struct AccountState {
    /// Account nonce.
    pub nonce: u64,
    /// Account balance in the smallest denomination.
    pub balance: u64,
    /// Hash of the contract code (zero for externally-owned accounts).
    pub code_hash: Hash,
}

impl Default for AccountState {
    fn default() -> Self {
        Self {
            nonce: 0,
            balance: 0,
            code_hash: Hash::ZERO,
        }
    }
}

/// In-memory world state store.
///
/// This is a simplified implementation for development. The production
/// version will use a persistent Merkle trie.
#[derive(Debug, Default)]
pub struct StateStore {
    accounts: HashMap<Address, AccountState>,
}

impl StateStore {
    /// Create a new, empty state store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Retrieve the state for an account, or [`None`] if it does not exist.
    pub fn get_account(&self, address: &Address) -> Option<&AccountState> {
        self.accounts.get(address)
    }

    /// Return the balance for an account (0 if the account does not exist).
    pub fn balance(&self, address: &Address) -> u64 {
        self.accounts.get(address).map_or(0, |a| a.balance)
    }

    /// Transfer `amount` from `from` to `to`.
    ///
    /// # Errors
    ///
    /// Returns an error if the sender has insufficient balance.
    pub fn transfer(
        &mut self,
        from: &Address,
        to: &Address,
        amount: u64,
    ) -> Result<(), ObsidianError> {
        let sender_balance = self.balance(from);
        if sender_balance < amount {
            return Err(ObsidianError::InvalidTransaction(format!(
                "insufficient balance: have {sender_balance}, need {amount}"
            )));
        }

        // Debit sender.
        self.accounts.entry(*from).or_default().balance -= amount;

        // Credit receiver.
        self.accounts.entry(*to).or_default().balance += amount;

        Ok(())
    }

    /// Compute the root hash of the current state.
    ///
    /// This is a placeholder — a production implementation would compute
    /// the Merkle root of the state trie.
    pub fn root(&self) -> Hash {
        // Deterministic ordering for hash stability.
        let mut data = Vec::new();
        let mut entries: Vec<_> = self.accounts.iter().collect();
        entries.sort_by_key(|(addr, _)| addr.0);
        for (addr, state) in entries {
            data.extend_from_slice(addr.as_bytes());
            data.extend_from_slice(&state.balance.to_le_bytes());
            data.extend_from_slice(&state.nonce.to_le_bytes());
        }
        Hash::digest(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_updates_balances() {
        let mut store = StateStore::new();
        let alice = Address([1u8; 20]);
        let bob = Address([2u8; 20]);

        // Give Alice some tokens.
        store.accounts.entry(alice).or_default().balance = 1000;

        store.transfer(&alice, &bob, 300).unwrap();
        assert_eq!(store.balance(&alice), 700);
        assert_eq!(store.balance(&bob), 300);
    }

    #[test]
    fn transfer_rejects_insufficient_balance() {
        let mut store = StateStore::new();
        let alice = Address([1u8; 20]);
        let bob = Address([2u8; 20]);

        assert!(store.transfer(&alice, &bob, 100).is_err());
    }
}
