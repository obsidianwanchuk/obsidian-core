//! Agent type definitions.

use obsidian_types::crypto::{Address, Hash};
use serde::{Deserialize, Serialize};

/// The current status of an on-chain agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentStatus {
    /// The agent is registered but not yet activated.
    Pending,
    /// The agent is active and can execute actions.
    Active,
    /// The agent has been suspended (e.g., for exceeding resource limits).
    Suspended,
    /// The agent has been permanently deactivated.
    Deactivated,
}

/// Capabilities that an agent may be granted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentCapability {
    /// Can send value transfers.
    Transfer,
    /// Can call smart contracts.
    ContractCall,
    /// Can participate in governance votes.
    Governance,
    /// Can interact with external oracles.
    OracleAccess,
    /// Can spawn child agents.
    SpawnAgent,
}

/// An autonomous AI agent registered on the OBSIDIAN blockchain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    /// Unique agent identifier (derived from registration transaction).
    pub id: Hash,

    /// The agent's on-chain address.
    pub address: Address,

    /// Address of the account that registered the agent.
    pub owner: Address,

    /// Human-readable name.
    pub name: String,

    /// Current status.
    pub status: AgentStatus,

    /// Granted capabilities.
    pub capabilities: Vec<AgentCapability>,

    /// Maximum gas the agent may consume per block.
    pub gas_budget: u64,

    /// Hash of the agent's logic bytecode.
    pub code_hash: Hash,

    /// Block height at which the agent was registered.
    pub registered_at: u64,
}

impl Agent {
    /// Check if the agent is currently active.
    pub fn is_active(&self) -> bool {
        self.status == AgentStatus::Active
    }

    /// Check if the agent has a specific capability.
    pub fn has_capability(&self, cap: &AgentCapability) -> bool {
        self.capabilities.contains(cap)
    }
}
