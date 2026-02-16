//! Agent execution runtime.
//!
//! Provides the sandboxed environment in which agent logic is executed.
//! The runtime enforces gas limits and capability restrictions.

use obsidian_types::crypto::Hash;
use obsidian_types::ObsidianError;
use tracing::{debug, info};

use crate::registry::AgentRegistry;

/// The agent execution runtime.
///
/// Manages the lifecycle of agent invocations within a block's execution
/// context.
pub struct AgentRuntime {
    registry: AgentRegistry,
}

impl AgentRuntime {
    /// Create a new runtime with the given agent registry.
    pub fn new(registry: AgentRegistry) -> Self {
        Self { registry }
    }

    /// Execute an agent action within the current block context.
    ///
    /// # Errors
    ///
    /// Returns an error if the agent is not found, not active, or exceeds
    /// its gas budget.
    pub fn execute_action(
        &self,
        agent_id: &Hash,
        payload: &[u8],
        available_gas: u64,
    ) -> Result<Vec<u8>, ObsidianError> {
        let agent = self.registry.get(agent_id).ok_or_else(|| {
            ObsidianError::NotFound(format!("agent {agent_id}"))
        })?;

        if !agent.is_active() {
            return Err(ObsidianError::AgentError(format!(
                "agent {} is not active (status: {:?})",
                agent_id, agent.status
            )));
        }

        if available_gas < agent.gas_budget {
            return Err(ObsidianError::AgentError(format!(
                "insufficient gas for agent {}: need {}, have {}",
                agent_id, agent.gas_budget, available_gas
            )));
        }

        info!(
            agent_id = %agent_id,
            payload_size = payload.len(),
            "executing agent action"
        );

        // Placeholder: actual agent execution will happen here.
        debug!(agent_id = %agent_id, "agent action completed");

        Ok(Vec::new())
    }

    /// Return a reference to the underlying agent registry.
    pub fn registry(&self) -> &AgentRegistry {
        &self.registry
    }
}
