// SPDX-License-Identifier: Apache-2.0
//! Group and field backends. This crate does not implement them.
//!
//! * On-chain: implemented over `soroban_sdk::crypto::bn254` (CAP-74, CAP-80), CE-015. Needs
//!   soroban-sdk >= 26 for `g1_msm` and `Bn254Fr` ops (CE-003).
//! * Off-chain: implemented over a library chosen in CE-004 (candidate: arkworks `ark-bn254`
//!   0.6.0, which is also what the Soroban host uses; its README says it is NOT audited, so
//!   gate G-CRYPTO stays closed for anything holding value).
//!
//! Hand-written curve arithmetic is forbidden by gate G-CRYPTO and `AGENTS.md`.
//!
//! Implementations (2026-11-08): `sik-ce-contract::host` (Soroban host functions, on-chain) and
//! `sik-ce-client::native` (arkworks 0.5 + RustCrypto `sha2`, off-chain). The verifier in
//! [`crate::sigma`] is generic over [`Backend`], so the same verification code runs in both
//! places; `sik-ce-contract` tests check natively made proofs on the host (differential test).

use crate::encoding::{G1Point, Scalar};
use crate::CryptoError;

/// G1 group operations.
pub trait G1Backend {
    /// `a + b`. Both inputs must be on the curve; infinity `(0,0)` is allowed.
    fn add(&self, a: &G1Point, b: &G1Point) -> Result<G1Point, CryptoError>;
    /// `k * p`.
    fn mul(&self, p: &G1Point, k: &Scalar) -> Result<G1Point, CryptoError>;
    /// Multi-scalar multiplication `sum k_i * p_i`; slices must have equal non-zero length
    /// (the host errors on empty or mismatched vectors, CAP-80).
    fn msm(&self, points: &[G1Point], scalars: &[Scalar]) -> Result<G1Point, CryptoError>;
    /// On-curve test (G1 has cofactor 1, so on-curve implies in-subgroup).
    fn is_on_curve(&self, p: &G1Point) -> Result<bool, CryptoError>;
}

/// Scalar-field (Fr) operations (CAP-80 provides `add/sub/mul/pow/inv` on the host).
pub trait FrBackend {
    /// `a + b mod r`.
    fn add(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError>;
    /// `a - b mod r`.
    fn sub(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError>;
    /// `a * b mod r`.
    fn mul(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError>;
    /// `a^{-1} mod r`; errors on zero.
    fn inv(&self, a: &Scalar) -> Result<Scalar, CryptoError>;
    /// Wide reduction `(hi * 2^256 + lo) mod r` of a 512-bit big-endian value (rule T6).
    fn reduce_wide(&self, hi: &[u8; 32], lo: &[u8; 32]) -> Result<Scalar, CryptoError>;
}

/// SHA-256 over the concatenation of `parts` (host `compute_hash_sha256` on-chain, RustCrypto
/// `sha2` off-chain; rule T11: no custom hash).
pub trait HashBackend {
    /// `SHA-256(parts[0] || parts[1] || ...)`.
    fn sha256(&self, parts: &[&[u8]]) -> Result<[u8; 32], CryptoError>;
}

/// Everything the verifier needs.
pub trait Backend: G1Backend + FrBackend + HashBackend {}
impl<T: G1Backend + FrBackend + HashBackend> Backend for T {}

/// `2^256 mod r`, big-endian. Used by host backends to evaluate [`FrBackend::reduce_wide`] as
/// `hi * K + lo` with host field operations. Checked against arkworks in `sik-ce-client`.
pub const TWO_256_MOD_R_BE: [u8; 32] = [
    0x0e, 0x0a, 0x77, 0xc1, 0x9a, 0x07, 0xdf, 0x2f, 0x66, 0x6e, 0xa3, 0x6f, 0x78, 0x79, 0x46, 0x2e,
    0x36, 0xfc, 0x76, 0x95, 0x9f, 0x60, 0xcd, 0x29, 0xac, 0x96, 0x34, 0x1c, 0x4f, 0xff, 0xff, 0xfb,
];

/// Placeholder backend that fails every call. Used to prove the wiring compiles.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnwiredBackend;

impl G1Backend for UnwiredBackend {
    fn add(&self, _a: &G1Point, _b: &G1Point) -> Result<G1Point, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn mul(&self, _p: &G1Point, _k: &Scalar) -> Result<G1Point, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn msm(&self, _points: &[G1Point], _scalars: &[Scalar]) -> Result<G1Point, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn is_on_curve(&self, _p: &G1Point) -> Result<bool, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
}

impl FrBackend for UnwiredBackend {
    fn add(&self, _a: &Scalar, _b: &Scalar) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn sub(&self, _a: &Scalar, _b: &Scalar) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn mul(&self, _a: &Scalar, _b: &Scalar) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn inv(&self, _a: &Scalar) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
    fn reduce_wide(&self, _hi: &[u8; 32], _lo: &[u8; 32]) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
}

impl HashBackend for UnwiredBackend {
    fn sha256(&self, _parts: &[&[u8]]) -> Result<[u8; 32], CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwired_backend_fails_closed() {
        let b = UnwiredBackend;
        assert_eq!(
            G1Backend::add(&b, &G1Point::IDENTITY, &G1Point::IDENTITY),
            Err(CryptoError::BackendUnavailable)
        );
        assert_eq!(
            FrBackend::inv(&b, &Scalar::ZERO),
            Err(CryptoError::BackendUnavailable)
        );
    }
}
