//! # OBSIDIAN Agent
//!
//! Runtime for autonomous AI agents that operate natively on the
//! OBSIDIAN blockchain.
//!
//! ## Capabilities
//!
//! - **On-chain registration** — Agents are first-class entities with
//!   their own addresses, balances, and permissions.
//! - **Sandboxed execution** — Agent logic runs in a resource-limited
//!   sandbox with metered gas consumption.
//! - **Composability** — Agents can interact with smart contracts,
//!   other agents, and external oracles through a unified message bus.
//! - **Governance participation** — Agents can vote, stake, and
//!   propose protocol upgrades.

pub mod registry;
pub mod runtime;
pub mod types;

pub use registry::AgentRegistry;
pub use runtime::AgentRuntime;
pub use types::{Agent, AgentCapability, AgentStatus};
