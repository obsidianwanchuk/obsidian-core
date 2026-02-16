//! # OBSIDIAN VM
//!
//! The zero-knowledge virtual machine (zkVM) responsible for executing
//! smart contracts and producing execution traces that can be verified
//! with zero-knowledge proofs.
//!
//! ## Design Goals
//!
//! - **Deterministic execution** — identical inputs always produce identical
//!   outputs and state transitions.
//! - **Proof-friendly** — execution traces are structured for efficient
//!   zk-SNARK proof generation.
//! - **Gas metering** — every operation consumes a bounded amount of gas to
//!   prevent denial-of-service attacks.

pub mod executor;
pub mod gas;
pub mod state;

pub use executor::Executor;
pub use gas::GasCounter;
pub use state::StateStore;
