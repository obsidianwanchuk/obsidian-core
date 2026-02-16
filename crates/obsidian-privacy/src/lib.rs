//! # OBSIDIAN Privacy
//!
//! Zero-knowledge proof generation and verification for confidential
//! transactions on the OBSIDIAN blockchain.
//!
//! ## Architecture
//!
//! - **Circuits** — Define the arithmetic constraints for shielded
//!   transactions (value conservation, ownership, nullifier uniqueness).
//! - **Prover** — Generates zk-SNARK proofs from witness data.
//! - **Verifier** — Validates proofs on-chain with minimal computation.
//!
//! The current implementation uses placeholder types. A production
//! deployment will integrate a battle-tested zk-SNARK library such as
//! `bellman`, `arkworks`, or `halo2`.

pub mod circuit;
pub mod prover;
pub mod verifier;

pub use circuit::ShieldedCircuit;
pub use prover::Prover;
pub use verifier::Verifier;
