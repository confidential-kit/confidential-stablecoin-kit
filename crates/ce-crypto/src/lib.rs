// SPDX-License-Identifier: Apache-2.0
//! `sik-ce-crypto`: traits and types for the confidential-engine.
//!
//! # DEMO-ONLY
//!
//! Nothing in this crate is audited and **nothing is zero-knowledge** (gates G-ZK and
//! G-CRYPTO in `docs/GATES.md`). It contains **no curve arithmetic**: every group or field
//! operation goes through the [`backend`] traits, to be implemented over (a) the Soroban host
//! functions (CAP-74, CAP-80) on-chain and (b) an off-chain library chosen in CE-004. The only
//! "arithmetic" here is big-endian byte comparison used to reject non-canonical encodings.
//!
//! Stage 1 hides amounts from the public but **not from the issuer**. See `THREAT-MODEL.md`.
//!
//! All unimplemented functions are `todo!("CE-NNN")` where `CE-NNN` is a ticket in `TASKS.md`.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(any(test, feature = "std"))]
extern crate std;

pub mod backend;
pub mod context;
pub mod disclosure;
pub mod domain;
pub mod encoding;
pub mod error;
pub mod limbs;
pub mod params;
pub mod range;
pub mod sigma;
pub mod threshold;
pub mod transcript;
pub mod types;

pub use encoding::{G1Point, Scalar};
pub use error::CryptoError;

/// Banner repeated in every artefact that can be shown to a user (G-CRYPTO, G-ZK).
pub const DEMO_ONLY_BANNER: &str =
    "DEMO-ONLY: unaudited cryptography; amounts are encrypted from the public, NOT zero-knowledge, \
     and NOT hidden from the issuer. Do not hold value.";

#[cfg(test)]
mod smoke {
    use super::*;

    #[test]
    fn banner_does_not_claim_privacy() {
        // G-ZK: the words "private" and "hidden from everyone" must never appear unqualified.
        assert!(DEMO_ONLY_BANNER.contains("NOT zero-knowledge"));
        assert!(DEMO_ONLY_BANNER.contains("NOT hidden from the issuer"));
    }
}
