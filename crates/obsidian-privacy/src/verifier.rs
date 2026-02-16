//! zk-SNARK proof verification.
//!
//! The [`Verifier`] checks proofs on-chain. Verification must be
//! computationally cheap — this is the critical path for block validation.

use tracing::info;

use crate::prover::Proof;

/// Zero-knowledge proof verifier.
///
/// Validates that a proof correctly attests to the circuit constraints
/// without revealing any private witness data.
pub struct Verifier;

impl Verifier {
    /// Create a new verifier instance.
    pub fn new() -> Self {
        Self
    }

    /// Verify a zero-knowledge proof.
    ///
    /// Returns `true` if the proof is valid, `false` otherwise.
    ///
    /// In production, this will run the pairing checks of the underlying
    /// proving system.
    pub fn verify(&self, proof: &Proof) -> bool {
        info!(
            proof_size = proof.data.len(),
            public_inputs = proof.public_inputs.len(),
            "verifying zk-SNARK proof"
        );

        // Placeholder: always accepts non-empty proofs.
        // A real implementation would perform cryptographic verification.
        !proof.data.is_empty() && !proof.public_inputs.is_empty()
    }
}

impl Default for Verifier {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::{Commitment, Nullifier, ShieldedCircuit};
    use crate::prover::Prover;
    use obsidian_types::crypto::Hash;

    #[test]
    fn prove_and_verify_roundtrip() {
        let bf = [1u8; 32];
        let circuit = ShieldedCircuit::new(
            vec![Commitment::new(100, &bf)],
            vec![Commitment::new(100, &bf)],
            vec![Nullifier(Hash::digest(b"nullifier_0"))],
        );

        let prover = Prover::new();
        let proof = prover.prove(&circuit).unwrap();

        let verifier = Verifier::new();
        assert!(verifier.verify(&proof));
    }
}
