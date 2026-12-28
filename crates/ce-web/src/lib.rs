// SPDX-License-Identifier: Apache-2.0
//! `sik-ce-web`: an auditor opens a payment that names it (SPEC.md section 14).
//!
//! # DEMO-ONLY
//!
//! Unaudited (G-CRYPTO). Amounts are encrypted from the public; visible to the issuer; not
//! zero-knowledge (G-ZK). Runs on the auditor's own machine; this project hosts no decryption
//! and never holds an auditor's key (G-LEGAL).
//!
//! * [`open_payment`]: the safe function.
//! * [`exports`]: the raw calls a page makes on the `wasm32-unknown-unknown` build.

pub mod exports;

use sik_ce_client::bsgs::Bsgs;
use sik_ce_client::keys::AuditorKey;
use sik_ce_client::transfer::auditor_decrypt_transfer;
use sik_ce_crypto::encoding::Scalar;
use sik_ce_crypto::limbs::LIMB_BITS;
use sik_ce_crypto::types::TransferCiphertexts;
use sik_ce_crypto::CryptoError;

/// Open the auditor copy of a payment. `secret` is the auditor's 32-byte big-endian scalar,
/// `ciphertexts` the canonical bundle bytes. `Ok(None)`: wrong key, or a part of the amount is out
/// of range (SPEC.md 14.6). `Err(FeatureUnsupported)`: the payment has no auditor copy.
///
/// Opening does not verify the payment's proof; the contract did that before it published the
/// ciphertexts. The key made here is wiped when it is dropped, and the parsed secret is
/// overwritten (best effort); the caller wipes `secret`.
pub fn open_payment(secret: &[u8; 32], ciphertexts: &[u8]) -> Result<Option<u64>, CryptoError> {
    let mut x = Scalar::from_be_bytes_canonical(secret)?;
    let key = AuditorKey::from_secret(&x);
    x = Scalar::ZERO;
    core::hint::black_box(&x);
    let key = key?;
    let bundle = TransferCiphertexts::from_wire(ciphertexts)?;
    auditor_decrypt_transfer(&key, &bundle, &Bsgs::new(LIMB_BITS))
}
