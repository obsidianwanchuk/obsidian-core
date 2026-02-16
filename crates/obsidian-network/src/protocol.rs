//! Protocol message types for P2P communication.

use obsidian_types::{Block, Transaction};
use serde::{Deserialize, Serialize};

/// The kind of gossip message being transmitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageKind {
    /// A newly produced block.
    NewBlock,
    /// A new transaction from the mempool.
    NewTransaction,
    /// A request for blocks in a height range.
    BlockRequest,
    /// A response containing requested blocks.
    BlockResponse,
    /// A peer status announcement.
    Status,
}

/// A message sent over the gossip network.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GossipMessage {
    /// The type of message.
    pub kind: MessageKind,
    /// Serialized payload.
    pub payload: Vec<u8>,
}

impl GossipMessage {
    /// Create a new block announcement message.
    pub fn new_block(block: &Block) -> Self {
        Self {
            kind: MessageKind::NewBlock,
            payload: serde_json::to_vec(block).expect("block serialization must not fail"),
        }
    }

    /// Create a new transaction announcement message.
    pub fn new_transaction(tx: &Transaction) -> Self {
        Self {
            kind: MessageKind::NewTransaction,
            payload: serde_json::to_vec(tx).expect("tx serialization must not fail"),
        }
    }

    /// Decode this message's payload as a block.
    ///
    /// # Errors
    ///
    /// Returns a deserialization error if the payload is not a valid block.
    pub fn decode_block(&self) -> Result<Block, serde_json::Error> {
        serde_json::from_slice(&self.payload)
    }

    /// Decode this message's payload as a transaction.
    ///
    /// # Errors
    ///
    /// Returns a deserialization error if the payload is not a valid
    /// transaction.
    pub fn decode_transaction(&self) -> Result<Transaction, serde_json::Error> {
        serde_json::from_slice(&self.payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_roundtrip() {
        let genesis = Block::genesis();
        let msg = GossipMessage::new_block(&genesis);
        let decoded = msg.decode_block().unwrap();
        assert_eq!(decoded.height(), 0);
    }
}
