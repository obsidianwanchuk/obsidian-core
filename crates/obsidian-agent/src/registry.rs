//! Agent registry for tracking on-chain agents.
//!
//! The registry maintains the canonical set of all registered agents
//! and their current state.

use std::collections::HashMap;

use obsidian_types::crypto::Hash;
use obsidian_types::ObsidianError;
use tracing::info;

use crate::types::{Agent, AgentStatus};

/// On-chain registry of all AI agents.
#[derive(Debug, Default)]
pub struct AgentRegistry {
    agents: HashMap<Hash, Agent>,
}

impl AgentRegistry {
    /// Create a new, empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new agent.
    ///
    /// # Errors
    ///
    /// Returns an error if an agent with the same ID already exists.
    pub fn register(&mut self, agent: Agent) -> Result<(), ObsidianError> {
        if self.agents.contains_key(&agent.id) {
            return Err(ObsidianError::AgentError(format!(
                "agent {} already registered",
                agent.id
            )));
        }

        info!(
            agent_id = %agent.id,
            name = %agent.name,
            "registering new agent"
        );

        self.agents.insert(agent.id, agent);
        Ok(())
    }

    /// Retrieve an agent by its ID.
    pub fn get(&self, id: &Hash) -> Option<&Agent> {
        self.agents.get(id)
    }

    /// Return the total number of registered agents.
    pub fn count(&self) -> usize {
        self.agents.len()
    }

    /// Return the number of currently active agents.
    pub fn active_count(&self) -> usize {
        self.agents.values().filter(|a| a.is_active()).count()
    }

    /// Suspend an agent by its ID.
    ///
    /// # Errors
    ///
    /// Returns an error if the agent is not found.
    pub fn suspend(&mut self, id: &Hash) -> Result<(), ObsidianError> {
        let agent = self.agents.get_mut(id).ok_or_else(|| {
            ObsidianError::NotFound(format!("agent {id}"))
        })?;

        info!(agent_id = %id, "suspending agent");
        agent.status = AgentStatus::Suspended;
        Ok(())
    }

    /// Deactivate an agent permanently.
    ///
    /// # Errors
    ///
    /// Returns an error if the agent is not found.
    pub fn deactivate(&mut self, id: &Hash) -> Result<(), ObsidianError> {
        let agent = self.agents.get_mut(id).ok_or_else(|| {
            ObsidianError::NotFound(format!("agent {id}"))
        })?;

        info!(agent_id = %id, "deactivating agent");
        agent.status = AgentStatus::Deactivated;
        Ok(())
    }
}
