// SPDX-License-Identifier: Apache-2.0
//! Fixed public parameters (CRYPTO-SPEC.md section 4).

use crate::encoding::G1Point;

/// BN254 G1 standard generator `G = (1, 2)` (CAP-74 / EIP-196).
pub const GEN_G: G1Point = G1Point::from_trusted_const(gen_g_bytes());

const fn gen_g_bytes() -> [u8; 64] {
    let mut b = [0u8; 64];
    b[31] = 1;
    b[63] = 2;
    b
}

/// Pedersen generator `H`: try-and-increment on SHA-256 of `"SIK-CE/v1/gen/H" || 0x00 ||
/// ctr_be32`, even `y`, counter 1 (CRYPTO-SPEC.md 4.2). Reproduced by two implementations:
/// `reference/confidential-engine/derive_generator_h.py` (Python big-int) and `sik-ce-client::params::derive_h`
/// (arkworks field square root); confirmed on curve by the Soroban host in the contract tests
/// (CE-005, partial: no external review of the procedure yet).
pub const GEN_H: G1Point = G1Point::from_trusted_const([
    0x12, 0x53, 0xfb, 0xdd, 0xf9, 0x06, 0xc1, 0xee, 0x63, 0xff, 0xcf, 0x54, 0xb4, 0x63, 0x53, 0xe3,
    0xb8, 0x50, 0x62, 0xfc, 0x52, 0x7f, 0x69, 0xe9, 0x8a, 0xa4, 0x15, 0x00, 0x99, 0xea, 0x4f, 0x34,
    0x25, 0x65, 0x81, 0x69, 0x85, 0x37, 0xb0, 0xe4, 0x04, 0xc6, 0xb6, 0x6d, 0x3b, 0x52, 0xe1, 0xce,
    0x40, 0xcc, 0xd5, 0x84, 0x0d, 0x86, 0x37, 0xab, 0xfc, 0x91, 0xd6, 0xd9, 0x0d, 0x21, 0x3b, 0xd4,
]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generators_are_wellformed_and_distinct() {
        assert!(G1Point::from_be_bytes_wellformed(&GEN_G.to_be_bytes()).is_ok());
        assert!(G1Point::from_be_bytes_wellformed(&GEN_H.to_be_bytes()).is_ok());
        assert_ne!(GEN_G, GEN_H);
        assert!(!GEN_H.is_identity());
    }
}
