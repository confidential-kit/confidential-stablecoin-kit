// SPDX-License-Identifier: Apache-2.0
//! Randomness: CSPRNG scalars (rule N2) and hedged nonces (rule N1).
//!
//! Ciphertext randomness comes from the operating system CSPRNG (`rand_core::OsRng`, which uses
//! `getrandom`). Sigma nonces are hedged: `k = wide(SHA-256(domain || 0x01 || label || witness
//! || statement || fresh)) , SHA-256(... 0x02 ...))` with 32 fresh random bytes, so a broken RNG
//! alone does not repeat a nonce across different statements, and a repeated statement alone
//! does not repeat a nonce while the RNG works.

use ark_bn254::Fr;
use ark_ff::PrimeField;
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use sik_ce_crypto::domain::DomainTag;

/// 32 bytes from the OS CSPRNG.
pub fn fresh32() -> [u8; 32] {
    let mut b = [0u8; 32];
    OsRng.fill_bytes(&mut b);
    b
}

/// A uniform scalar from 64 random bytes reduced mod `r` (bias about 2^-259). Never zero.
pub fn random_fr() -> Fr {
    loop {
        let mut b = [0u8; 64];
        OsRng.fill_bytes(&mut b);
        let x = Fr::from_be_bytes_mod_order(&b);
        if x != Fr::from(0u64) {
            return x;
        }
    }
}

/// Hedged nonce (rule N1).
pub fn hedged_nonce(tag: DomainTag, label: &[u8], witness: &[u8], statement: &[u8]) -> Fr {
    let fresh = fresh32();
    let half = |ctr: u8| -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(tag.as_str().as_bytes());
        h.update([ctr]);
        h.update((label.len() as u32).to_be_bytes());
        h.update(label);
        h.update((witness.len() as u32).to_be_bytes());
        h.update(witness);
        h.update((statement.len() as u32).to_be_bytes());
        h.update(statement);
        h.update(fresh);
        h.finalize().into()
    };
    let mut wide = [0u8; 64];
    wide[..32].copy_from_slice(&half(1));
    wide[32..].copy_from_slice(&half(2));
    Fr::from_be_bytes_mod_order(&wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonces_differ_across_calls() {
        let a = hedged_nonce(DomainTag::KeyPok, b"k", b"w", b"s");
        let b = hedged_nonce(DomainTag::KeyPok, b"k", b"w", b"s");
        assert_ne!(a, b);
        assert_ne!(random_fr(), random_fr());
    }
}
