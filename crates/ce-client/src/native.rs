// SPDX-License-Identifier: Apache-2.0
//! Off-chain backend over arkworks `ark-bn254` 0.5 and RustCrypto `sha2` (CE-004, CE-015).
//!
//! DEMO-ONLY. arkworks is the same BN254 implementation the Soroban host links, and its README
//! says it is an unreviewed prototype; `sha2` audit status is unknown [U]. No arithmetic is
//! written here: every group and field operation is a library call, and this module only
//! converts between the canonical 64/32-byte encodings (CAP-74) and library types.

use ark_bn254::{Fq, Fr, G1Affine, G1Projective};
use ark_ec::{AffineRepr, CurveGroup, VariableBaseMSM};
use ark_ff::{BigInteger, Field, PrimeField};
use sha2::{Digest, Sha256};
use sik_ce_crypto::backend::{FrBackend, G1Backend, HashBackend};
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::CryptoError;

/// The native backend. Stateless.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeBackend;

/// Convert a canonical scalar to an arkworks `Fr` (the encoding layer already enforced `< r`).
pub fn fr_from(s: &Scalar) -> Fr {
    Fr::from_be_bytes_mod_order(&s.to_be_bytes())
}

/// Convert an arkworks `Fr` to the canonical 32-byte big-endian scalar.
pub fn fr_to(x: &Fr) -> Scalar {
    let bytes = x.into_bigint().to_bytes_be();
    let mut out = [0u8; 32];
    out[32 - bytes.len()..].copy_from_slice(&bytes);
    // `into_bigint` is always `< r`, so this cannot fail.
    Scalar::from_be_bytes_canonical(&out).unwrap_or(Scalar::ZERO)
}

fn fq_to_be(x: &Fq) -> [u8; 32] {
    let bytes = x.into_bigint().to_bytes_be();
    let mut out = [0u8; 32];
    out[32 - bytes.len()..].copy_from_slice(&bytes);
    out
}

/// Decode a well-formed 64-byte point to an arkworks affine point, checking it is on the curve.
/// `(0,0)` decodes to the identity (CAP-74).
pub fn g1_from(p: &G1Point) -> Result<G1Affine, CryptoError> {
    if p.is_identity() {
        return Ok(G1Affine::identity());
    }
    let b = p.to_be_bytes();
    let x = Fq::from_be_bytes_mod_order(&b[..32]);
    let y = Fq::from_be_bytes_mod_order(&b[32..]);
    let a = G1Affine::new_unchecked(x, y);
    // BN254 G1 has cofactor 1: on-curve implies in the prime-order subgroup.
    if !a.is_on_curve() {
        return Err(CryptoError::PointNotOnCurve);
    }
    Ok(a)
}

/// Encode an arkworks affine point in the canonical 64-byte form.
pub fn g1_to(a: &G1Affine) -> G1Point {
    if a.is_zero() {
        return G1Point::IDENTITY;
    }
    let mut out = [0u8; 64];
    // `xy()` is `Some` for non-identity points.
    if let Some((x, y)) = a.xy() {
        out[..32].copy_from_slice(&fq_to_be(&x));
        out[32..].copy_from_slice(&fq_to_be(&y));
    }
    G1Point::from_trusted_const(out)
}

/// Encode a projective point (normalises through the library).
pub fn g1p_to(p: &G1Projective) -> G1Point {
    g1_to(&p.into_affine())
}

impl G1Backend for NativeBackend {
    fn add(&self, a: &G1Point, b: &G1Point) -> Result<G1Point, CryptoError> {
        Ok(g1p_to(&(g1_from(a)? + g1_from(b)?)))
    }
    fn mul(&self, p: &G1Point, k: &Scalar) -> Result<G1Point, CryptoError> {
        Ok(g1p_to(&(g1_from(p)? * fr_from(k))))
    }
    fn msm(&self, points: &[G1Point], scalars: &[Scalar]) -> Result<G1Point, CryptoError> {
        if points.is_empty() || points.len() != scalars.len() {
            return Err(CryptoError::BadLength);
        }
        let bases = points.iter().map(g1_from).collect::<Result<Vec<_>, _>>()?;
        let ks: Vec<Fr> = scalars.iter().map(fr_from).collect();
        let r = G1Projective::msm(&bases, &ks).map_err(|_| CryptoError::BadLength)?;
        Ok(g1p_to(&r))
    }
    fn is_on_curve(&self, p: &G1Point) -> Result<bool, CryptoError> {
        Ok(g1_from(p).is_ok())
    }
}

impl FrBackend for NativeBackend {
    fn add(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        Ok(fr_to(&(fr_from(a) + fr_from(b))))
    }
    fn sub(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        Ok(fr_to(&(fr_from(a) - fr_from(b))))
    }
    fn mul(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        Ok(fr_to(&(fr_from(a) * fr_from(b))))
    }
    fn inv(&self, a: &Scalar) -> Result<Scalar, CryptoError> {
        fr_from(a)
            .inverse()
            .map(|x| fr_to(&x))
            .ok_or(CryptoError::ZeroScalar)
    }
    fn reduce_wide(&self, hi: &[u8; 32], lo: &[u8; 32]) -> Result<Scalar, CryptoError> {
        // arkworks reduces an arbitrary-length big-endian integer mod r (rule T6).
        let mut wide = [0u8; 64];
        wide[..32].copy_from_slice(hi);
        wide[32..].copy_from_slice(lo);
        Ok(fr_to(&Fr::from_be_bytes_mod_order(&wide)))
    }
}

impl HashBackend for NativeBackend {
    fn sha256(&self, parts: &[&[u8]]) -> Result<[u8; 32], CryptoError> {
        let mut h = Sha256::new();
        for p in parts {
            h.update(p);
        }
        Ok(h.finalize().into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_ce_crypto::backend::TWO_256_MOD_R_BE;
    use sik_ce_crypto::params::GEN_G;

    #[test]
    fn generator_roundtrip() {
        assert_eq!(g1_to(&G1Affine::generator()), GEN_G);
        assert_eq!(g1_from(&GEN_G).unwrap(), G1Affine::generator());
        assert_eq!(g1_from(&G1Point::IDENTITY).unwrap(), G1Affine::identity());
    }

    #[test]
    fn two_256_mod_r_constant_matches_arkworks() {
        let mut one_then_zero = [0u8; 32];
        one_then_zero[31] = 1;
        let k = NativeBackend
            .reduce_wide(&one_then_zero, &[0u8; 32])
            .unwrap();
        assert_eq!(k.to_be_bytes(), TWO_256_MOD_R_BE);
    }

    #[test]
    fn off_curve_rejected() {
        let mut b = [0u8; 64];
        b[31] = 1;
        b[63] = 3;
        let p = G1Point::from_be_bytes_wellformed(&b).unwrap();
        assert_eq!(g1_from(&p), Err(CryptoError::PointNotOnCurve));
        assert!(!NativeBackend.is_on_curve(&p).unwrap());
    }

    #[test]
    fn msm_matches_mul_add() {
        let b = NativeBackend;
        let two = Scalar::from_u64(2);
        let three = Scalar::from_u64(3);
        let g2 = G1Backend::mul(&b, &GEN_G, &two).unwrap();
        let g5 = b.msm(&[GEN_G, g2], &[three, Scalar::ONE]).unwrap();
        assert_eq!(
            g5,
            G1Backend::mul(&b, &GEN_G, &Scalar::from_u64(5)).unwrap()
        );
        assert_eq!(b.msm(&[], &[]), Err(CryptoError::BadLength));
    }
}
