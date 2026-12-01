// SPDX-License-Identifier: Apache-2.0
//! Second implementation of the Pedersen generator `H` derivation (CE-005, partial).
//!
//! Same procedure as `reference/confidential-engine/derive_generator_h.py` (Python big integers), here with arkworks
//! field arithmetic: try-and-increment over `SHA-256("SIK-CE/v1/gen/H" || 0x00 || ctr_be32)`,
//! `x = digest mod p`, `y = sqrt(x^3 + 3)` with even `y`. Two implementations agreeing is not an
//! external review of the procedure; that remains open in CE-005.

use ark_bn254::{Fq, G1Affine};
use ark_ff::{BigInteger, Field, PrimeField};
use sha2::{Digest, Sha256};
use sik_ce_crypto::domain::DomainTag;
use sik_ce_crypto::encoding::G1Point;

use crate::native::g1_to;

/// Derive `H`; returns `(counter, point)`.
pub fn derive_h() -> (u32, G1Point) {
    let tag = DomainTag::GeneratorH.as_str().as_bytes();
    let three = Fq::from(3u64);
    let mut ctr: u32 = 0;
    loop {
        let mut h = Sha256::new();
        h.update(tag);
        h.update([0u8]);
        h.update(ctr.to_be_bytes());
        let d: [u8; 32] = h.finalize().into();
        let x = Fq::from_be_bytes_mod_order(&d);
        let rhs = x.square() * x + three;
        if let Some(mut y) = rhs.sqrt() {
            if y.into_bigint().is_odd() {
                y = -y;
            }
            let p = G1Affine::new_unchecked(x, y);
            if p.is_on_curve() {
                return (ctr, g1_to(&p));
            }
        }
        ctr += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_ce_crypto::params::GEN_H;

    #[test]
    fn h_matches_python_candidate_and_constant() {
        let (ctr, h) = derive_h();
        assert_eq!(ctr, 1, "CRYPTO-SPEC.md 4.2 records counter 1");
        assert_eq!(h, GEN_H);
    }
}
