//! # OBSIDIAN Consensus
//!
//! Implements the OBSIDIAN Proof-of-Stake consensus protocol with
//! periodic Bitcoin anchoring for inherited security guarantees.
//!
//! ## Protocol Overview
//!
//! 1. **Validator Selection** — Validators are selected proportionally to
//!    their staked weight using a verifiable random function (VRF).
//! 2. **Block Production** — The selected proposer constructs and signs
//!    a block within the target slot time.
//! 3. **Attestation** — Other validators attest to the block's validity.
//! 4. **Finality** — After ⅔+ stake has attested, the block is finalized.
//! 5. **BTC Anchoring** — Every *N* blocks, a commitment is published to
//!    the Bitcoin blockchain for external verifiability.

pub mod anchor;
pub mod validator;

pub use anchor::BtcAnchor;
pub use validator::{Validator, ValidatorSet};
