//! Error types for the OBSIDIAN protocol.
//!
//! Provides a unified error type used across all subsystems.

use thiserror::Error;

/// Top-level error type for OBSIDIAN operations.
#[derive(Debug, Error)]
pub enum ObsidianError {
    /// A block failed validation.
    #[error("invalid block at height {height}: {reason}")]
    InvalidBlock {
        /// Block height that failed validation.
        height: u64,
        /// Human-readable reason.
        reason: String,
    },

    /// A transaction failed validation.
    #[error("invalid transaction: {0}")]
    InvalidTransaction(String),

    /// A cryptographic signature was invalid.
    #[error("invalid signature")]
    InvalidSignature,

    /// The requested item was not found in storage.
    #[error("not found: {0}")]
    NotFound(String),

    /// A consensus rule was violated.
    #[error("consensus violation: {0}")]
    ConsensusViolation(String),

    /// A zero-knowledge proof was invalid.
    #[error("invalid proof: {0}")]
    InvalidProof(String),

    /// A network or peer-to-peer error occurred.
    #[error("network error: {0}")]
    Network(String),

    /// An AI agent runtime error occurred.
    #[error("agent error: {0}")]
    AgentError(String),

    /// An internal or unexpected error.
    #[error("internal error: {0}")]
    Internal(String),
}

/// Convenience alias for `Result<T, ObsidianError>`.
pub type ObsidianResult<T> = Result<T, ObsidianError>;
