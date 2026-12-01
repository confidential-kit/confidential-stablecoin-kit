// SPDX-License-Identifier: Apache-2.0
//! Scoped disclosure verification: VERIFIER-SIDE LIBRARY ONLY (DISCLOSURE.md).
//!
//! A disclosure is a claim about hidden data, scoped to one transfer, one balance at a ledger, or
//! one aggregate over a window, made by a party that can decrypt (holder, issuer or the auditor
//! quorum) and verified by anyone against on-chain ciphertexts. Nothing here decrypts and nothing
//! here is hosted. Proofs are DLEQ-style statements; they do not reveal secret keys.

use crate::backend::{FrBackend, G1Backend};
use crate::encoding::G1Point;
use crate::CryptoError;

/// What a disclosure is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisclosureScope {
    /// One confidential transfer, identified by ledger sequence and event index.
    Transfer {
        /// Ledger sequence of the transfer event.
        ledger: u32,
        /// Index of the event within the transaction.
        event_index: u32,
    },
    /// The available balance of an account as of the state at a ledger.
    BalanceAt {
        /// Ledger sequence of the state snapshot.
        ledger: u32,
    },
}

/// A claim "the plaintext of this ciphertext is `amount`", with a proof.
#[derive(Clone, Copy, Debug)]
pub struct DisclosureClaim<'a> {
    /// Scope of the claim.
    pub scope: DisclosureScope,
    /// First component of the ciphertext (or the commitment for twisted ciphertexts).
    pub ct_first: &'a G1Point,
    /// Second component (or the handle).
    pub ct_second: &'a G1Point,
    /// Claimed plaintext.
    pub amount: u64,
    /// Public key of the disclosing party.
    pub discloser_key: &'a G1Point,
}

/// Verify a disclosure proof (CE-029).
pub fn verify_disclosure<B: G1Backend + FrBackend>(
    _backend: &B,
    _claim: &DisclosureClaim<'_>,
    _proof: &[u8],
) -> Result<(), CryptoError> {
    todo!("CE-029")
}
