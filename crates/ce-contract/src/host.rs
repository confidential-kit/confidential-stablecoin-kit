// SPDX-License-Identifier: Apache-2.0
//! On-chain backend: the `sik-ce-crypto` traits over Soroban host functions (CE-015).
//!
//! BN254 G1 add/mul/MSM and on-curve checks are CAP-74/CAP-80 host functions; Fr arithmetic is
//! `bn254_fr_*`; hashing is the host SHA-256. Nothing here computes on curve points itself.
//! Scalars reach the host only after `sik-ce-crypto` has rejected non-canonical encodings
//! (the host would reduce them silently, CRYPTO-SPEC.md S3).

use sik_ce_crypto::backend::{FrBackend, G1Backend, HashBackend, TWO_256_MOD_R_BE};
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::CryptoError;
use soroban_sdk::crypto::bn254::{Bn254Fr, Bn254G1Affine};
use soroban_sdk::{Bytes, BytesN, Env, Vec};

/// Host backend bound to an `Env`.
pub struct HostBackend<'a> {
    env: &'a Env,
}

impl<'a> HostBackend<'a> {
    /// Wrap an environment.
    pub fn new(env: &'a Env) -> Self {
        Self { env }
    }
}

/// Library point to host point.
pub fn to_host(env: &Env, p: &G1Point) -> Bn254G1Affine {
    Bn254G1Affine::from_array(env, &p.to_be_bytes())
}

/// Host point to library point (the host only returns canonical encodings).
pub fn from_host(p: &Bn254G1Affine) -> G1Point {
    G1Point::from_trusted_const(p.to_array())
}

fn fr(env: &Env, s: &Scalar) -> Bn254Fr {
    Bn254Fr::from_bytes(BytesN::from_array(env, &s.to_be_bytes()))
}

fn scalar_out(x: &Bn254Fr) -> Scalar {
    // Host results are `< r`; the fallback is unreachable.
    Scalar::from_be_bytes_canonical(&x.to_bytes().to_array()).unwrap_or(Scalar::ZERO)
}

impl G1Backend for HostBackend<'_> {
    fn add(&self, a: &G1Point, b: &G1Point) -> Result<G1Point, CryptoError> {
        let r = self
            .env
            .crypto()
            .bn254()
            .g1_add(&to_host(self.env, a), &to_host(self.env, b));
        Ok(from_host(&r))
    }
    fn mul(&self, p: &G1Point, k: &Scalar) -> Result<G1Point, CryptoError> {
        let r = self
            .env
            .crypto()
            .bn254()
            .g1_mul(&to_host(self.env, p), &fr(self.env, k));
        Ok(from_host(&r))
    }
    fn msm(&self, points: &[G1Point], scalars: &[Scalar]) -> Result<G1Point, CryptoError> {
        if points.is_empty() || points.len() != scalars.len() {
            return Err(CryptoError::BadLength);
        }
        let mut vp = Vec::new(self.env);
        let mut vs = Vec::new(self.env);
        for (p, s) in points.iter().zip(scalars) {
            vp.push_back(to_host(self.env, p));
            vs.push_back(fr(self.env, s));
        }
        Ok(from_host(&self.env.crypto().bn254().g1_msm(vp, vs)))
    }
    fn is_on_curve(&self, p: &G1Point) -> Result<bool, CryptoError> {
        Ok(self
            .env
            .crypto()
            .bn254()
            .g1_is_on_curve(&to_host(self.env, p)))
    }
}

impl FrBackend for HostBackend<'_> {
    fn add(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        let bn = self.env.crypto().bn254();
        Ok(scalar_out(&bn.fr_add(&fr(self.env, a), &fr(self.env, b))))
    }
    fn sub(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        let bn = self.env.crypto().bn254();
        Ok(scalar_out(&bn.fr_sub(&fr(self.env, a), &fr(self.env, b))))
    }
    fn mul(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        let bn = self.env.crypto().bn254();
        Ok(scalar_out(&bn.fr_mul(&fr(self.env, a), &fr(self.env, b))))
    }
    fn inv(&self, a: &Scalar) -> Result<Scalar, CryptoError> {
        if a.is_zero() {
            return Err(CryptoError::ZeroScalar);
        }
        let bn = self.env.crypto().bn254();
        Ok(scalar_out(&bn.fr_inv(&fr(self.env, a))))
    }
    fn reduce_wide(&self, hi: &[u8; 32], lo: &[u8; 32]) -> Result<Scalar, CryptoError> {
        // (hi * 2^256 + lo) mod r = (hi mod r) * K + (lo mod r), K = 2^256 mod r (rule T6).
        // `Bn254Fr::from_bytes` reduces mod r in the SDK.
        let bn = self.env.crypto().bn254();
        let h = Bn254Fr::from_bytes(BytesN::from_array(self.env, hi));
        let l = Bn254Fr::from_bytes(BytesN::from_array(self.env, lo));
        let k = Bn254Fr::from_bytes(BytesN::from_array(self.env, &TWO_256_MOD_R_BE));
        Ok(scalar_out(&bn.fr_add(&bn.fr_mul(&h, &k), &l)))
    }
}

impl HashBackend for HostBackend<'_> {
    fn sha256(&self, parts: &[&[u8]]) -> Result<[u8; 32], CryptoError> {
        let mut b = Bytes::new(self.env);
        for p in parts {
            b.extend_from_slice(p);
        }
        Ok(self.env.crypto().sha256(&b).to_array())
    }
}
