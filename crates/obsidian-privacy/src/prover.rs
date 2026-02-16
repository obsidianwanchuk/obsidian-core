//! zk-SNARK proof generation.
//!
//! The [`Prover`] takes a [`ShieldedCircuit`] and private witness data
//! to produce a compact proof that can be verified on-chain.

use obsidian_types::crypto::Hash;
use tracing::info;

use crate::circuit::ShieldedCircuit;

/// A generated zero-knowledge proof.
#[derive(Debug, Clone)]
pub struct Proof {
    /// Serialized proof bytes.
    pub data: Vec<u8>,
    /// Public inputs to the proof (commitments, nullifiers, etc.).
    pub public_inputs: Vec<Hash>,
}

/// Zero-knowledge proof generator.
///
/// In production, this will wrap a zk-SNARK proving system
/// (e.g., Groth16, PLONK). The current implementation produces
/// placeholder proofs for development.
pub struct Prover;

impl Prover {
    /// Create a new prover instance.
    pub fn new() -> Self {
        Self
    }

    /// Generate a proof for the given circuit.
    ///
    /// # Errors
    ///
    /// Returns an error string if the circuit is malformed.
    pub fn prove(&self, circuit: &ShieldedCircuit) -> Result<Proof, String> {
        circuit.validate_structure()?;

        info!(
            inputs = circuit.input_commitments.len(),
            outputs = circuit.output_commitments.len(),
            "generating zk-SNARK proof"
        );

        // Placeholder: in production, this runs the actual proving algorithm.
        let public_inputs: Vec<Hash> = circuit
            .nullifiers
            .iter()
            .map(|n| n.0)
            .collect();

        Ok(Proof {
            data: vec![0u8; 192], // Groth16 proofs are ~192 bytes.
            public_inputs,
        })
    }
}

impl Default for Prover {
    fn default() -> Self {
        Self::new()
    }
}
