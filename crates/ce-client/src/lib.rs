// SPDX-License-Identifier: Apache-2.0
//! `sik-ce-client`: off-chain library for the confidential-engine, stage 1.
//!
//! # DEMO-ONLY
//!
//! Unaudited (G-CRYPTO). Amounts are encrypted from the public; visible to the issuer; not
//! zero-knowledge (G-ZK). Built on arkworks `ark-bn254` 0.5 (unreviewed per its own README)
//! and RustCrypto `sha2`; no hand-written curve or field arithmetic.
//!
//! * [`native`]: the off-chain [`sik_ce_crypto::backend::Backend`] (same verifier code as the
//!   contract runs on the Soroban host).
//! * [`keys`]: holder (twisted) and issuer (plain ElGamal) keys, key proof of knowledge.
//! * [`transfer`]: ciphertexts, transfer prover, holder and issuer decryption, balance check.
//! * [`issuer`]: the issuer's pre-signature check (re-verify, decrypt, range, sufficiency).
//! * [`bsgs`]: small discrete-log search for limbs.
#![forbid(unsafe_code)]

pub mod bsgs;
pub mod issuer;
pub mod keys;
pub mod native;
pub mod params;
pub mod rng;
pub mod transfer;

pub use native::NativeBackend;
