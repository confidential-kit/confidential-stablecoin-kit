// SPDX-License-Identifier: Apache-2.0
//! Amount limb layout (CRYPTO-SPEC.md section 5).
//!
//! Amounts are `u64` split into 4 little-endian limbs of 16 bits. This is the Solana/Aptos
//! pattern so that holders and the issuer decrypt each limb with a small baby-step giant-step
//! table. Limb width and count are provisional until spike CE-006.

use crate::CryptoError;

/// Bits per limb (provisional, CE-006).
pub const LIMB_BITS: u32 = 16;
/// Limbs per amount (provisional, CE-006).
pub const AMOUNT_LIMBS: usize = 4;
/// Maximum representable amount plus one: `2^64`.
pub const AMOUNT_BOUND_BITS: u32 = LIMB_BITS * AMOUNT_LIMBS as u32;

/// Split a `u64` into little-endian 16-bit limbs.
pub fn split_u64(v: u64) -> [u16; AMOUNT_LIMBS] {
    [
        (v & 0xffff) as u16,
        ((v >> 16) & 0xffff) as u16,
        ((v >> 32) & 0xffff) as u16,
        ((v >> 48) & 0xffff) as u16,
    ]
}

/// Recombine limbs into a `u64`.
pub fn join_limbs(l: &[u16; AMOUNT_LIMBS]) -> u64 {
    (l[0] as u64) | ((l[1] as u64) << 16) | ((l[2] as u64) << 32) | ((l[3] as u64) << 48)
}

/// Convert a SEP-41 style `i128` amount to a limb vector, rejecting negatives and `>= 2^64`.
pub fn split_i128_amount(v: i128) -> Result<[u16; AMOUNT_LIMBS], CryptoError> {
    if !(0..(1i128 << AMOUNT_BOUND_BITS)).contains(&v) {
        return Err(CryptoError::AmountOutOfRange);
    }
    Ok(split_u64(v as u64))
}

/// Largest value any single pending-limb accumulator can reach after `max_credits` credits
/// of limbs `<= 2^16 - 1`. Used to size the baby-step giant-step search (CE-006).
pub fn max_pending_limb(max_credits: u32) -> u64 {
    (max_credits as u64) * ((1u64 << LIMB_BITS) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        for v in [0u64, 1, 0xffff, 0x1_0000, 0xdead_beef_cafe_f00d, u64::MAX] {
            assert_eq!(join_limbs(&split_u64(v)), v);
        }
    }

    #[test]
    fn i128_bounds() {
        assert_eq!(split_i128_amount(-1), Err(CryptoError::AmountOutOfRange));
        assert!(split_i128_amount(0).is_ok());
        assert!(split_i128_amount(u64::MAX as i128).is_ok());
        assert_eq!(
            split_i128_amount(1i128 << 64),
            Err(CryptoError::AmountOutOfRange)
        );
        assert_eq!(
            split_i128_amount(i128::MAX),
            Err(CryptoError::AmountOutOfRange)
        );
    }

    #[test]
    fn pending_bound() {
        assert_eq!(max_pending_limb(255), 255 * 65_535);
    }
}
