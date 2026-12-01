// SPDX-License-Identifier: Apache-2.0
//! Threshold auditor/issuer decryption: VERIFIER-SIDE LIBRARY ONLY (DISCLOSURE.md).
//!
//! This crate never holds, generates or transports a key share (gates G-SECRETS, G-LEGAL). The
//! custodians run their own DKG and signing infrastructure. What lives here is the public
//! verification a coordinator or an examiner can run: check each custodian's partial decryption
//! against its published verification key (Chaum-Pedersen DLEQ) and combine.

use crate::backend::{FrBackend, G1Backend};
use crate::encoding::{G1Point, Scalar};
use crate::CryptoError;

/// Public parameters of a t-of-n key published at DKG time.
#[derive(Clone, Copy, Debug)]
pub struct ThresholdPublicParams<'a> {
    /// Group public key `X = x*G`.
    pub group_key: &'a G1Point,
    /// Threshold `t`.
    pub threshold: u16,
    /// Per-custodian verification keys `X_j = x_j*G`, index `j` starting at 1.
    pub verification_keys: &'a [G1Point],
}

/// One custodian's partial decryption `S_j = x_j*E1` with a DLEQ proof.
#[derive(Clone, Copy, Debug)]
pub struct PartialDecryption {
    /// 1-based custodian index.
    pub index: u16,
    /// The partial point `S_j`.
    pub partial: G1Point,
    /// DLEQ challenge.
    pub challenge: Scalar,
    /// DLEQ response.
    pub response: Scalar,
}

/// Verify one partial decryption of ciphertext first component `e1` (CE-030).
pub fn verify_partial_decryption<B: G1Backend + FrBackend>(
    _backend: &B,
    _params: &ThresholdPublicParams<'_>,
    _e1: &G1Point,
    _partial: &PartialDecryption,
) -> Result<(), CryptoError> {
    todo!("CE-030")
}

/// Combine `>= t` verified partials into `x*E1` using Lagrange coefficients at zero (CE-030).
pub fn combine_partials<B: G1Backend + FrBackend>(
    _backend: &B,
    _params: &ThresholdPublicParams<'_>,
    _partials: &[PartialDecryption],
) -> Result<G1Point, CryptoError> {
    todo!("CE-030")
}
