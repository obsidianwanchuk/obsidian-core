//! Transaction types and related structures.
//!
//! Transactions are the primary way users interact with the OBSIDIAN
//! network. Each transaction mutates the world state when included in a
//! finalized block.

use serde::{Deserialize, Serialize};

use crate::crypto::{Address, Hash, Signature};

/// The kind of operation a transaction performs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionKind {
    /// A simple value transfer between accounts.
    Transfer {
        /// Recipient address.
        to: Address,
        /// Amount in the smallest denomination.
        amount: u64,
    },

    /// Deploy a new smart contract.
    Deploy {
        /// Compiled contract bytecode.
        bytecode: Vec<u8>,
    },

    /// Call an existing smart contract.
    ContractCall {
        /// Contract address.
        contract: Address,
        /// Encoded function call data.
        input: Vec<u8>,
    },

    /// A shielded (private) transaction with a zk-SNARK proof.
    ShieldedTransfer {
        /// Serialized zero-knowledge proof.
        proof: Vec<u8>,
        /// Encrypted memo for the recipient.
        encrypted_memo: Vec<u8>,
    },

    /// Register or update an AI agent on-chain.
    AgentAction {
        /// Unique identifier for the agent.
        agent_id: Hash,
        /// Serialized agent action payload.
        payload: Vec<u8>,
    },

    /// Stake tokens to become a validator.
    Stake {
        /// Amount to stake.
        amount: u64,
    },

    /// Unstake tokens from the validator set.
    Unstake {
        /// Amount to unstake.
        amount: u64,
    },
}

/// A signed transaction ready for inclusion in a block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    /// Sender address.
    pub from: Address,

    /// Monotonically increasing nonce to prevent replay attacks.
    pub nonce: u64,

    /// The operation this transaction performs.
    pub kind: TransactionKind,

    /// Maximum gas units this transaction may consume.
    pub gas_limit: u64,

    /// Price per gas unit (in smallest denomination).
    pub gas_price: u64,

    /// Digital signature over the transaction fields.
    pub signature: Signature,
}

impl Transaction {
    /// Compute the hash of this transaction.
    pub fn hash(&self) -> Hash {
        let encoded = serde_json::to_vec(self).expect("tx serialization must not fail");
        Hash::digest(&encoded)
    }

    /// Return the maximum fee this transaction could pay.
    pub fn max_fee(&self) -> u64 {
        self.gas_limit.saturating_mul(self.gas_price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_transfer() -> Transaction {
        Transaction {
            from: Address::ZERO,
            nonce: 0,
            kind: TransactionKind::Transfer {
                to: Address::ZERO,
                amount: 1000,
            },
            gas_limit: 21_000,
            gas_price: 1,
            signature: Signature::new(vec![0u8; 64]),
        }
    }

    #[test]
    fn transaction_hash_is_deterministic() {
        let a = dummy_transfer().hash();
        let b = dummy_transfer().hash();
        assert_eq!(a, b);
    }

    #[test]
    fn max_fee_calculation() {
        let tx = dummy_transfer();
        assert_eq!(tx.max_fee(), 21_000);
    }
}
