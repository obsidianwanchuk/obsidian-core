//! Arithmetic circuit definitions for shielded transactions.
//!
//! A circuit encodes the constraints that a valid shielded transaction
//! must satisfy:
//!
//! 1. The sum of input values equals the sum of output values (value conservation).
//! 2. The sender owns the input notes (knowledge of spending key).
//! 3. Each input note's nullifier is unique (double-spend prevention).

use obsidian_types::crypto::Hash;
use serde::{Deserialize, Serialize};

/// A commitment to a value hidden behind a blinding factor.
///
/// `commitment = H(value || blinding_factor)`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commitment {
    /// The hash commitment.
    pub hash: Hash,
}

impl Commitment {
    /// Create a new commitment from a value and blinding factor.
    pub fn new(value: u64, blinding_factor: &[u8; 32]) -> Self {
        let mut preimage = Vec::with_capacity(40);
        preimage.extend_from_slice(&value.to_le_bytes());
        preimage.extend_from_slice(blinding_factor);
        Self {
            hash: Hash::digest(&preimage),
        }
    }
}

/// A nullifier that uniquely identifies a spent note.
///
/// Once a nullifier appears on-chain, the corresponding note cannot be
/// spent again.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Nullifier(pub Hash);

/// The shielded transaction circuit.
///
/// This is a high-level representation of the arithmetic constraints.
/// A production implementation would compile this into R1CS or Plonk
/// constraints.
#[derive(Debug, Clone)]
pub struct ShieldedCircuit {
    /// Input note commitments.
    pub input_commitments: Vec<Commitment>,
    /// Output note commitments.
    pub output_commitments: Vec<Commitment>,
    /// Nullifiers for the input notes.
    pub nullifiers: Vec<Nullifier>,
}

impl ShieldedCircuit {
    /// Create a new circuit with the given inputs and outputs.
    pub fn new(
        input_commitments: Vec<Commitment>,
        output_commitments: Vec<Commitment>,
        nullifiers: Vec<Nullifier>,
    ) -> Self {
        Self {
            input_commitments,
            output_commitments,
            nullifiers,
        }
    }

    /// Validate the circuit's structural integrity (not a zk proof).
    ///
    /// Ensures that the number of nullifiers matches the number of inputs.
    pub fn validate_structure(&self) -> Result<(), &'static str> {
        if self.nullifiers.len() != self.input_commitments.len() {
            return Err("nullifier count must match input count");
        }
        if self.input_commitments.is_empty() && self.output_commitments.is_empty() {
            return Err("circuit must have at least one input or output");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commitment_is_deterministic() {
        let bf = [42u8; 32];
        let a = Commitment::new(100, &bf);
        let b = Commitment::new(100, &bf);
        assert_eq!(a.hash, b.hash);
    }

    #[test]
    fn different_values_produce_different_commitments() {
        let bf = [42u8; 32];
        let a = Commitment::new(100, &bf);
        let b = Commitment::new(200, &bf);
        assert_ne!(a.hash, b.hash);
    }
}
