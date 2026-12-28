// SPDX-License-Identifier: Apache-2.0
//! Holder, issuer and auditor encryption keys, and the key proofs of knowledge (CRYPTO-SPEC.md
//! 6.3, 9).
//!
//! * Holder: secret `s`, public `P = s^{-1} * H` (twisted ElGamal). Decrypts with `C - s*D`.
//! * Issuer: secret `x`, public `P_I = x * G` (plain exponent ElGamal). Decrypts with
//!   `E2 - x*E1`.
//! * Auditor: as the issuer, `P_A = x * G` (SPEC.md section 14).
//!
//! Demo keys are random and generated at runtime (G-SECRETS). Holder key derivation from a
//! wallet signature (CE-012) is not in this build. Secrets are never written to disk by this
//! crate; the `ce` CLI prints them only to the calling process's pipe.

use ark_bn254::{Fr, G1Affine};
use ark_ec::AffineRepr;
use ark_ff::Field;
use sik_ce_crypto::domain::DomainTag;
use sik_ce_crypto::encoding::{G1Point, Scalar, G1_LEN};
use sik_ce_crypto::params::{GEN_G, GEN_H};
use sik_ce_crypto::sigma::{
    auditor_key_pok_challenge, key_pok_challenge, AuditorKeyPokStatement, KeyPokStatement,
    KEY_POK_LEN,
};
use sik_ce_crypto::CryptoError;
use zeroize::Zeroize;

use crate::native::{fr_from, fr_to, g1_from, g1p_to, NativeBackend};
use crate::rng::{hedged_nonce, random_fr};

/// Holder encryption key pair.
#[derive(Clone)]
pub struct HolderKey {
    s: Fr,
}

impl core::fmt::Debug for HolderKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("HolderKey(<secret>)")
    }
}

/// Best effort: wipes this key's own scalar when dropped. Copies returned by `secret()` and
/// intermediate field elements in the provers are not tracked (see RISKS.md R22).
impl Drop for HolderKey {
    fn drop(&mut self) {
        self.s.zeroize();
    }
}

impl HolderKey {
    /// Fresh random key (demo; CE-012 covers wallet-derived keys).
    pub fn generate() -> Self {
        Self { s: random_fr() }
    }
    /// From a canonical secret scalar (non-zero).
    pub fn from_secret(s: &Scalar) -> Result<Self, CryptoError> {
        let s = fr_from(s);
        if s == Fr::from(0u64) {
            return Err(CryptoError::ZeroScalar);
        }
        Ok(Self { s })
    }
    /// The secret scalar (handled in memory only).
    pub fn secret(&self) -> Scalar {
        fr_to(&self.s)
    }
    fn u(&self) -> Fr {
        // s is non-zero by construction.
        self.s.inverse().unwrap_or(Fr::from(0u64))
    }
    /// Public key `P = s^{-1} H`.
    pub fn public(&self) -> G1Point {
        let h = g1_from(&GEN_H).unwrap_or(G1Affine::identity());
        g1p_to(&(h * self.u()))
    }
    /// `s * D` for a decrypt handle `D` (equals `r*H` for `D = r*P`).
    pub fn mul_handle(&self, d: &G1Point) -> Result<ark_bn254::G1Projective, CryptoError> {
        Ok(g1_from(d)? * self.s)
    }
    /// Schnorr proof of knowledge of `u = s^{-1}` with `P = u*H`, bound to `context_hash`.
    pub fn prove_pok(&self, context_hash: &[u8; 32]) -> Result<[u8; KEY_POK_LEN], CryptoError> {
        let key = self.public();
        let st = KeyPokStatement {
            context_hash,
            key: &key,
        };
        schnorr(
            DomainTag::KeyPok,
            &GEN_H,
            &self.u(),
            context_hash,
            &key,
            |a| key_pok_challenge(&NativeBackend, &st, a),
        )
    }
}

/// `A || z` with `A = k*base`, `z = k + e*witness`, a hedged nonce `k` (rule N1) and the
/// challenge `e` of the caller's statement.
fn schnorr(
    tag: DomainTag,
    base: &G1Point,
    witness: &Fr,
    context_hash: &[u8; 32],
    key: &G1Point,
    challenge: impl Fn(&G1Point) -> Result<Scalar, CryptoError>,
) -> Result<[u8; KEY_POK_LEN], CryptoError> {
    let mut stmt = Vec::with_capacity(96);
    stmt.extend_from_slice(context_hash);
    stmt.extend_from_slice(&key.to_be_bytes());
    let k = hedged_nonce(tag, b"k", &fr_to(witness).to_be_bytes(), &stmt);
    let a = g1p_to(&(g1_from(base)? * k));
    let e = fr_from(&challenge(&a)?);
    let z = k + e * witness;
    let mut out = [0u8; KEY_POK_LEN];
    out[..G1_LEN].copy_from_slice(&a.to_be_bytes());
    out[G1_LEN..].copy_from_slice(&fr_to(&z).to_be_bytes());
    Ok(out)
}

/// Issuer encryption key pair (plain ElGamal).
#[derive(Clone)]
pub struct IssuerKey {
    x: Fr,
}

impl core::fmt::Debug for IssuerKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("IssuerKey(<secret>)")
    }
}

/// Best effort, as for [`HolderKey`].
impl Drop for IssuerKey {
    fn drop(&mut self) {
        self.x.zeroize();
    }
}

impl IssuerKey {
    /// Fresh random key.
    pub fn generate() -> Self {
        Self { x: random_fr() }
    }
    /// From a canonical secret scalar (non-zero).
    pub fn from_secret(x: &Scalar) -> Result<Self, CryptoError> {
        let x = fr_from(x);
        if x == Fr::from(0u64) {
            return Err(CryptoError::ZeroScalar);
        }
        Ok(Self { x })
    }
    /// The secret scalar.
    pub fn secret(&self) -> Scalar {
        fr_to(&self.x)
    }
    /// Public key `P_I = x G`.
    pub fn public(&self) -> G1Point {
        g1p_to(&(G1Affine::generator() * self.x))
    }
    /// `x * E1`.
    pub fn mul_e1(&self, e1: &G1Point) -> Result<ark_bn254::G1Projective, CryptoError> {
        Ok(g1_from(e1)? * self.x)
    }
}

/// Auditor encryption key pair (plain ElGamal, as the issuer's; SPEC.md 14). Not `Clone`.
///
/// The secret stays with the auditor: nothing here stores one or sends it anywhere; the
/// local tools take it as input.
pub struct AuditorKey {
    x: Fr,
}

impl core::fmt::Debug for AuditorKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AuditorKey(<secret>)")
    }
}

/// Best effort, as for [`HolderKey`].
impl Drop for AuditorKey {
    fn drop(&mut self) {
        self.x.zeroize();
    }
}

impl AuditorKey {
    /// Fresh random key.
    pub fn generate() -> Self {
        Self { x: random_fr() }
    }
    /// From a canonical secret scalar (non-zero).
    pub fn from_secret(x: &Scalar) -> Result<Self, CryptoError> {
        let x = fr_from(x);
        if x == Fr::from(0u64) {
            return Err(CryptoError::ZeroScalar);
        }
        Ok(Self { x })
    }
    /// The secret scalar.
    pub fn secret(&self) -> Scalar {
        fr_to(&self.x)
    }
    /// Public key `P_A = x G`.
    pub fn public(&self) -> G1Point {
        g1p_to(&(G1Affine::generator() * self.x))
    }
    /// `x * E1`.
    pub fn mul_e1(&self, e1: &G1Point) -> Result<ark_bn254::G1Projective, CryptoError> {
        Ok(g1_from(e1)? * self.x)
    }
    /// Schnorr proof of knowledge of `x` with `P_A = x*G`, bound to `context_hash`.
    pub fn prove_pok(&self, context_hash: &[u8; 32]) -> Result<[u8; KEY_POK_LEN], CryptoError> {
        let key = self.public();
        let st = AuditorKeyPokStatement {
            context_hash,
            key: &key,
        };
        schnorr(
            DomainTag::AuditorKeyPok,
            &GEN_G,
            &self.x,
            context_hash,
            &key,
            |a| auditor_key_pok_challenge(&NativeBackend, &st, a),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_ce_crypto::sigma::verify_key_pok;

    #[test]
    fn pok_verifies_and_binds_context() {
        let k = HolderKey::generate();
        let ctx = [7u8; 32];
        let pok = k.prove_pok(&ctx).unwrap();
        let key = k.public();
        let st = KeyPokStatement {
            context_hash: &ctx,
            key: &key,
        };
        assert_eq!(verify_key_pok(&NativeBackend, &st, &pok), Ok(()));
        let other = [8u8; 32];
        let st2 = KeyPokStatement {
            context_hash: &other,
            key: &key,
        };
        assert_eq!(
            verify_key_pok(&NativeBackend, &st2, &pok),
            Err(CryptoError::ProofInvalid)
        );
        // a different key cannot reuse the proof
        let key2 = HolderKey::generate().public();
        let st3 = KeyPokStatement {
            context_hash: &ctx,
            key: &key2,
        };
        assert_eq!(
            verify_key_pok(&NativeBackend, &st3, &pok),
            Err(CryptoError::ProofInvalid)
        );
    }

    #[test]
    fn secrets_roundtrip_and_debug_hides_secret() {
        let k = HolderKey::generate();
        let k2 = HolderKey::from_secret(&k.secret()).unwrap();
        assert_eq!(k.public(), k2.public());
        assert_eq!(format!("{k:?}"), "HolderKey(<secret>)");
        assert!(HolderKey::from_secret(&Scalar::ZERO).is_err());
        let i = IssuerKey::generate();
        assert_eq!(
            IssuerKey::from_secret(&i.secret()).unwrap().public(),
            i.public()
        );
    }
}
