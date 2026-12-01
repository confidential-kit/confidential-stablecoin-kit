// SPDX-License-Identifier: Apache-2.0
//! Fixed, canonical encodings (CAP-74 / CAP-80 conventions).
//!
//! * Scalars: 32 bytes big-endian, strictly less than `r`.
//! * G1 points: 64 bytes `be(X) || be(Y)`, both coordinates strictly less than `p`, the two
//!   high bits of byte 0 clear, infinity is the all-zero encoding (CAP-74).
//!
//! These checks do **not** establish on-curve membership (that needs field multiplication,
//! which this crate deliberately does not implement). On-curve checks are done by the host
//! (`bn254_g1_is_on_curve`, CAP-80, and implicitly by `g1_add`/`g1_mul`/`g1_msm`) or by the
//! off-chain library chosen in CE-004.

use crate::CryptoError;

/// BN254 base field modulus `p`, big-endian. Source: CAP-74 (cap-0074.md), 2026-10-31.
pub const FP_MODULUS_BE: [u8; 32] = [
    0x30, 0x64, 0x4e, 0x72, 0xe1, 0x31, 0xa0, 0x29, 0xb8, 0x50, 0x45, 0xb6, 0x81, 0x81, 0x58, 0x5d,
    0x97, 0x81, 0x6a, 0x91, 0x68, 0x71, 0xca, 0x8d, 0x3c, 0x20, 0x8c, 0x16, 0xd8, 0x7c, 0xfd, 0x47,
];

/// BN254 scalar field order `r` (also the order of G1), big-endian.
pub const FR_MODULUS_BE: [u8; 32] = [
    0x30, 0x64, 0x4e, 0x72, 0xe1, 0x31, 0xa0, 0x29, 0xb8, 0x50, 0x45, 0xb6, 0x81, 0x81, 0x58, 0x5d,
    0x28, 0x33, 0xe8, 0x48, 0x79, 0xb9, 0x70, 0x91, 0x43, 0xe1, 0xf5, 0x93, 0xf0, 0x00, 0x00, 0x01,
];

/// Serialized scalar length.
pub const SCALAR_LEN: usize = 32;
/// Serialized G1 point length.
pub const G1_LEN: usize = 64;

/// Big-endian lexicographic `a < b` for equal-length byte strings (variable time; inputs are
/// public wire data, never secrets).
fn lt_be(a: &[u8; 32], b: &[u8; 32]) -> bool {
    for i in 0..32 {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
    }
    false
}

/// A canonical scalar in `[0, r)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scalar([u8; SCALAR_LEN]);

impl Scalar {
    /// The zero scalar.
    pub const ZERO: Scalar = Scalar([0u8; SCALAR_LEN]);
    /// The scalar one.
    pub const ONE: Scalar = Scalar::from_u64(1);

    /// A `u64` as a scalar (always canonical because `2^64 < r`).
    pub const fn from_u64(v: u64) -> Scalar {
        let b = v.to_be_bytes();
        let mut out = [0u8; SCALAR_LEN];
        let mut i = 0;
        while i < 8 {
            out[24 + i] = b[i];
            i += 1;
        }
        Scalar(out)
    }

    /// Parse a 32-byte big-endian scalar, rejecting values `>= r`.
    pub fn from_be_bytes_canonical(bytes: &[u8; SCALAR_LEN]) -> Result<Self, CryptoError> {
        if lt_be(bytes, &FR_MODULUS_BE) {
            Ok(Scalar(*bytes))
        } else {
            Err(CryptoError::NonCanonicalScalar)
        }
    }

    /// Parse from a slice of arbitrary length (length is checked).
    pub fn from_slice_canonical(bytes: &[u8]) -> Result<Self, CryptoError> {
        let arr: &[u8; SCALAR_LEN] = bytes.try_into().map_err(|_| CryptoError::BadLength)?;
        Self::from_be_bytes_canonical(arr)
    }

    /// Big-endian bytes.
    pub fn to_be_bytes(&self) -> [u8; SCALAR_LEN] {
        self.0
    }

    /// True iff zero.
    pub fn is_zero(&self) -> bool {
        self.0 == [0u8; SCALAR_LEN]
    }
}

/// A G1 point encoding that passed the *syntactic* checks (length, flag bits, coordinates
/// `< p`). On-curve membership is **not** established here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G1Point([u8; G1_LEN]);

impl G1Point {
    /// The point at infinity, encoded as 64 zero bytes (CAP-74).
    pub const IDENTITY: G1Point = G1Point([0u8; G1_LEN]);

    /// Wrap bytes known at compile time to be well formed (used for the fixed generators;
    /// tests re-check them through [`G1Point::from_be_bytes_wellformed`]).
    pub const fn from_trusted_const(bytes: [u8; G1_LEN]) -> G1Point {
        G1Point(bytes)
    }

    /// Parse and syntactically validate a 64-byte encoding.
    pub fn from_be_bytes_wellformed(bytes: &[u8; G1_LEN]) -> Result<Self, CryptoError> {
        if bytes[0] & 0b1100_0000 != 0 {
            return Err(CryptoError::BadPointFlags);
        }
        let mut x = [0u8; 32];
        let mut y = [0u8; 32];
        x.copy_from_slice(&bytes[..32]);
        y.copy_from_slice(&bytes[32..]);
        if !lt_be(&x, &FP_MODULUS_BE) || !lt_be(&y, &FP_MODULUS_BE) {
            return Err(CryptoError::NonCanonicalFieldElement);
        }
        Ok(G1Point(*bytes))
    }

    /// Parse from a slice of arbitrary length (length is checked).
    pub fn from_slice_wellformed(bytes: &[u8]) -> Result<Self, CryptoError> {
        let arr: &[u8; G1_LEN] = bytes.try_into().map_err(|_| CryptoError::BadLength)?;
        Self::from_be_bytes_wellformed(arr)
    }

    /// Raw 64-byte encoding.
    pub fn to_be_bytes(&self) -> [u8; G1_LEN] {
        self.0
    }

    /// True iff this is the point at infinity.
    pub fn is_identity(&self) -> bool {
        self.0 == [0u8; G1_LEN]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec_sub1(mut v: [u8; 32]) -> [u8; 32] {
        for i in (0..32).rev() {
            if v[i] == 0 {
                v[i] = 0xff;
            } else {
                v[i] -= 1;
                break;
            }
        }
        v
    }

    #[test]
    fn scalar_boundary() {
        assert!(Scalar::from_be_bytes_canonical(&dec_sub1(FR_MODULUS_BE)).is_ok());
        assert_eq!(
            Scalar::from_be_bytes_canonical(&FR_MODULUS_BE),
            Err(CryptoError::NonCanonicalScalar)
        );
        assert_eq!(
            Scalar::from_be_bytes_canonical(&[0xff; 32]),
            Err(CryptoError::NonCanonicalScalar)
        );
        assert!(Scalar::from_be_bytes_canonical(&[0u8; 32])
            .unwrap()
            .is_zero());
    }

    #[test]
    fn point_syntax() {
        assert!(G1Point::from_be_bytes_wellformed(&[0u8; 64])
            .unwrap()
            .is_identity());
        let mut flagged = [0u8; 64];
        flagged[0] = 0x80;
        assert_eq!(
            G1Point::from_be_bytes_wellformed(&flagged),
            Err(CryptoError::BadPointFlags)
        );
        flagged[0] = 0x40;
        assert_eq!(
            G1Point::from_be_bytes_wellformed(&flagged),
            Err(CryptoError::BadPointFlags)
        );
        // x = p is rejected, x = p - 1 accepted (syntax only).
        let mut bad = [0u8; 64];
        bad[..32].copy_from_slice(&FP_MODULUS_BE);
        assert_eq!(
            G1Point::from_be_bytes_wellformed(&bad),
            Err(CryptoError::NonCanonicalFieldElement)
        );
        let mut ok = [0u8; 64];
        ok[..32].copy_from_slice(&dec_sub1(FP_MODULUS_BE));
        assert!(G1Point::from_be_bytes_wellformed(&ok).is_ok());
        assert_eq!(
            G1Point::from_slice_wellformed(&[0u8; 63]),
            Err(CryptoError::BadLength)
        );
    }

    #[test]
    fn r_is_below_p() {
        assert!(lt_be(&FR_MODULUS_BE, &FP_MODULUS_BE));
    }
}
