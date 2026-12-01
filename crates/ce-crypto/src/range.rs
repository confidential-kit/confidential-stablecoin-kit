// SPDX-License-Identifier: Apache-2.0
//! Stage 2 range-proof interface (transparent setup, Bulletproofs-style inner-product argument
//! over BN254 G1). Interface only; there is NO implementation and NO decision to build one yet.
//! The go/no-go rubric is in `AUDIT-PLAN.md`; the cost inputs come from spike CE-010.
//!
//! Stage 2 adds two statements on top of stage 1 (CRYPTO-SPEC.md section 9):
//! * ciphertext-to-commitment equality for the sender's new balance (so the prover can use a
//!   commitment whose opening it knows), and
//! * range proofs: each transfer limb in `[0, 2^16)` and the new balance in `[0, 2^64)`.

use crate::backend::{FrBackend, G1Backend};
use crate::encoding::G1Point;
use crate::CryptoError;

/// A commitment together with the bit width it must be proven to fit.
#[derive(Clone, Copy, Debug)]
pub struct RangeClaim<'a> {
    /// Pedersen commitment `V = v*G + gamma*H`.
    pub commitment: &'a G1Point,
    /// Claimed bit width (16 for a limb, 64 for a balance).
    pub bits: u32,
}

/// Verifier for an aggregated range proof over several claims. One MSM on-chain.
pub trait RangeProofVerifier {
    /// Verify `proof` for all `claims` under the context hash.
    fn verify<B: G1Backend + FrBackend>(
        &self,
        backend: &B,
        context_hash: &[u8; 32],
        claims: &[RangeClaim<'_>],
        proof: &[u8],
    ) -> Result<(), CryptoError>;
}

/// Placeholder verifier that always panics with its ticket id.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnimplementedRangeVerifier;

impl RangeProofVerifier for UnimplementedRangeVerifier {
    fn verify<B: G1Backend + FrBackend>(
        &self,
        _backend: &B,
        _context_hash: &[u8; 32],
        _claims: &[RangeClaim<'_>],
        _proof: &[u8],
    ) -> Result<(), CryptoError> {
        todo!("CE-036")
    }
}
