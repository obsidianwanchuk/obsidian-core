//! Transaction executor.
//!
//! The [`Executor`] processes transactions against a state snapshot,
//! producing a new state root and execution receipts.

use obsidian_types::{Block, Hash, ObsidianError, Transaction, TransactionKind};
use tracing::{debug, info};

use crate::gas::GasCounter;
use crate::state::StateStore;

/// Result of executing a single transaction.
#[derive(Debug)]
pub struct ExecutionResult {
    /// Whether the transaction succeeded.
    pub success: bool,
    /// Gas consumed during execution.
    pub gas_used: u64,
    /// New state root after execution.
    pub state_root: Hash,
    /// Return data (if any).
    pub return_data: Vec<u8>,
}

/// The OBSIDIAN transaction executor.
///
/// Processes transactions against a [`StateStore`], applying state
/// transitions and enforcing gas limits.
pub struct Executor {
    state: StateStore,
}

impl Executor {
    /// Create a new executor with the given state store.
    pub fn new(state: StateStore) -> Self {
        Self { state }
    }

    /// Execute a full block of transactions, returning the resulting
    /// state root.
    ///
    /// # Errors
    ///
    /// Returns [`ObsidianError::InvalidBlock`] if any transaction in the
    /// block fails validation.
    pub fn execute_block(&mut self, block: &Block) -> Result<Hash, ObsidianError> {
        info!(height = block.height(), txs = block.tx_count(), "executing block");

        for tx in &block.transactions {
            let result = self.execute_transaction(tx)?;
            debug!(
                tx_hash = %tx.hash(),
                gas_used = result.gas_used,
                success = result.success,
                "transaction executed"
            );
        }

        Ok(self.state.root())
    }

    /// Execute a single transaction against the current state.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction is invalid or runs out of gas.
    pub fn execute_transaction(&mut self, tx: &Transaction) -> Result<ExecutionResult, ObsidianError> {
        let mut gas = GasCounter::new(tx.gas_limit);

        // Base cost for every transaction.
        gas.consume(21_000).map_err(|e| {
            ObsidianError::InvalidTransaction(format!("out of gas: {e}"))
        })?;

        match &tx.kind {
            TransactionKind::Transfer { to, amount } => {
                self.state.transfer(&tx.from, to, *amount)?;
            }
            TransactionKind::Deploy { bytecode } => {
                // TODO: Deploy contract bytecode to state.
                gas.consume(bytecode.len() as u64 * 200).map_err(|e| {
                    ObsidianError::InvalidTransaction(format!("out of gas during deploy: {e}"))
                })?;
            }
            TransactionKind::ContractCall { contract: _, input: _ } => {
                // TODO: Invoke contract execution.
            }
            TransactionKind::ShieldedTransfer { .. } => {
                // Shielded transfers are verified in the privacy module.
            }
            TransactionKind::AgentAction { .. } => {
                // Agent actions are processed by the agent runtime.
            }
            TransactionKind::Stake { .. } | TransactionKind::Unstake { .. } => {
                // Staking operations are handled by the consensus module.
            }
        }

        Ok(ExecutionResult {
            success: true,
            gas_used: gas.used(),
            state_root: self.state.root(),
            return_data: Vec::new(),
        })
    }
}
