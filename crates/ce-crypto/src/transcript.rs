// SPDX-License-Identifier: Apache-2.0
//! Fiat-Shamir transcript interface (CRYPTO-SPEC.md section 7).
//!
//! Lesson from Solana's ZK ElGamal proof program (disabled 2025-06-19 to about 2026-06-04): a
//! sigma proof component (`c_max_proof`) was not absorbed into the challenge hash, so proofs
//! could be forged [P: agave PR 6523, via privacy_cross_chain_survey.md]. The rules enforced here:
//!
//! * T1 Every public input of the statement is absorbed before any challenge is squeezed.
//! * T2 The first absorbed item is a [`DomainTag`](crate::domain::DomainTag) and a protocol
//!   version; contexts (contract id, network id, operation, account, versions) follow.
//! * T3 Every item is absorbed with a label and a 4-byte big-endian length prefix; encodings are
//!   the fixed canonical ones from [`encoding`](crate::encoding).
//! * T4 Challenges are derived by wide reduction (512 bits mod `r`), never by truncation.
//! * T5 A [`Statement`] declares its field list in `FIELDS`; tests use [`TranscriptRecorder`]
//!   (feature `std`) to prove each declared field was absorbed (the missing-field class of bug).

use crate::backend::{FrBackend, HashBackend};
use crate::domain::DomainTag;
use crate::encoding::{G1Point, Scalar};
use crate::CryptoError;

/// Minimal object-safe transcript interface.
pub trait Transcript {
    /// Start a transcript for `tag` at protocol version `version`.
    fn begin(&mut self, tag: DomainTag, version: u32);
    /// Absorb the concatenation of `parts` as ONE item under a label (one length prefix).
    fn append_parts(&mut self, label: &'static str, parts: &[&[u8]]);
    /// Absorb raw bytes under a label.
    fn append_bytes(&mut self, label: &'static str, bytes: &[u8]) {
        self.append_parts(label, &[bytes]);
    }
    /// Absorb a G1 point (64 canonical bytes).
    fn append_point(&mut self, label: &'static str, p: &G1Point) {
        self.append_bytes(label, &p.to_be_bytes());
    }
    /// Absorb a scalar (32 canonical bytes).
    fn append_scalar(&mut self, label: &'static str, s: &Scalar) {
        self.append_bytes(label, &s.to_be_bytes());
    }
    /// Absorb a `u64` (8 bytes big-endian).
    fn append_u64(&mut self, label: &'static str, v: u64) {
        self.append_bytes(label, &v.to_be_bytes());
    }
    /// Squeeze a challenge scalar by wide reduction.
    fn challenge_scalar(&mut self, label: &'static str) -> Result<Scalar, CryptoError>;
}

/// A proof statement: the complete set of public inputs a verifier must bind.
pub trait Statement {
    /// Names of every public input that `absorb` MUST absorb, in order. Documented in
    /// SPEC.md; a test compares this list with the spec tables.
    const FIELDS: &'static [&'static str];
    /// Absorb every field into `t`.
    fn absorb(&self, t: &mut dyn Transcript);
}

/// Label of the transcript construction itself (bound into the initial state).
pub const TRANSCRIPT_PROTOCOL: &[u8] = b"SIK-CE/transcript/sha256-chain/v1";

/// Hash-chained SHA-256 transcript with wide-reduction challenges (CE-013).
///
/// ```text
/// frame(label, bytes) = u32be(len label) || label || u32be(len bytes) || bytes
/// state_0  = SHA-256(frame("protocol", TRANSCRIPT_PROTOCOL) || frame("domain", tag)
///                    || frame("version", u32be(version)))
/// append   : state = SHA-256(state || frame(label, bytes))
/// challenge: hi = SHA-256(state || frame("challenge", label) || 0x01)
///            lo = SHA-256(state || frame("challenge", label) || 0x02)
///            e  = (hi * 2^256 + lo) mod r                       (rule T6)
///            state = SHA-256(state || frame("challenge", label) || 0x00)
/// ```
///
/// Generic over the backend so the identical code runs on-chain (Soroban host SHA-256 and Fr
/// ops) and off-chain (RustCrypto `sha2`, arkworks). Errors from the backend poison the
/// transcript; the next `challenge_scalar` returns the error.
pub struct Sha256Transcript<'b, B: HashBackend + FrBackend> {
    backend: &'b B,
    state: [u8; 32],
    begun: bool,
    error: Option<CryptoError>,
}

impl<'b, B: HashBackend + FrBackend> Sha256Transcript<'b, B> {
    /// Create an empty transcript; [`Transcript::begin`] must be called first.
    pub fn new(backend: &'b B) -> Self {
        Self {
            backend,
            state: [0u8; 32],
            begun: false,
            error: None,
        }
    }

    /// Current chaining state (for known-answer tests).
    pub fn state(&self) -> [u8; 32] {
        self.state
    }

    fn set(&mut self, r: Result<[u8; 32], CryptoError>) {
        match r {
            Ok(h) => self.state = h,
            Err(e) => {
                if self.error.is_none() {
                    self.error = Some(e)
                }
            }
        }
    }
}

fn len_be(n: usize) -> [u8; 4] {
    (n as u32).to_be_bytes()
}

impl<B: HashBackend + FrBackend> Transcript for Sha256Transcript<'_, B> {
    fn begin(&mut self, tag: DomainTag, version: u32) {
        let t = tag.as_str().as_bytes();
        let v = version.to_be_bytes();
        let r = self.backend.sha256(&[
            &len_be(8),
            b"protocol",
            &len_be(TRANSCRIPT_PROTOCOL.len()),
            TRANSCRIPT_PROTOCOL,
            &len_be(6),
            b"domain",
            &len_be(t.len()),
            t,
            &len_be(7),
            b"version",
            &len_be(4),
            &v,
        ]);
        self.set(r);
        self.begun = true;
    }

    fn append_parts(&mut self, label: &'static str, parts: &[&[u8]]) {
        if !self.begun {
            self.error.get_or_insert(CryptoError::TranscriptIncomplete);
            return;
        }
        let total: usize = parts.iter().map(|p| p.len()).sum();
        let st = self.state;
        let ll = len_be(label.len());
        let bl = len_be(total);
        // At most 8 parts per call in this crate; larger callers pre-concatenate.
        let mut v: [&[u8]; 12] = [&[]; 12];
        if parts.len() > 8 {
            self.error.get_or_insert(CryptoError::BadLength);
            return;
        }
        v[0] = &st;
        v[1] = &ll;
        v[2] = label.as_bytes();
        v[3] = &bl;
        for (i, p) in parts.iter().enumerate() {
            v[4 + i] = p;
        }
        let r = self.backend.sha256(&v[..4 + parts.len()]);
        self.set(r);
    }

    fn challenge_scalar(&mut self, label: &'static str) -> Result<Scalar, CryptoError> {
        if !self.begun {
            return Err(CryptoError::TranscriptIncomplete);
        }
        if let Some(e) = self.error {
            return Err(e);
        }
        let st = self.state;
        let cl = len_be(9);
        let ll = len_be(label.len());
        let frame: [&[u8]; 5] = [&st, &cl, b"challenge", &ll, label.as_bytes()];
        let h = |tagb: u8| -> Result<[u8; 32], CryptoError> {
            self.backend
                .sha256(&[frame[0], frame[1], frame[2], frame[3], frame[4], &[tagb]])
        };
        let hi = h(1)?;
        let lo = h(2)?;
        let next = h(0)?;
        self.state = next;
        self.backend.reduce_wide(&hi, &lo)
    }
}

/// Test helper: records absorbed labels so tests can prove statement coverage (rule T5).
/// It does not hash anything and refuses to squeeze challenges.
#[cfg(any(test, feature = "std"))]
#[derive(Debug, Default)]
pub struct TranscriptRecorder {
    /// Domain tag and version passed to `begin`, if any.
    pub begun: Option<(DomainTag, u32)>,
    /// Labels in absorption order.
    pub labels: std::vec::Vec<&'static str>,
}

#[cfg(any(test, feature = "std"))]
impl TranscriptRecorder {
    /// Check that every label in `S::FIELDS` was absorbed exactly once and nothing else was.
    pub fn assert_covers<S: Statement>(&self) -> Result<(), CryptoError> {
        if self.begun.is_none() {
            return Err(CryptoError::TranscriptIncomplete);
        }
        for f in S::FIELDS {
            if self.labels.iter().filter(|l| *l == f).count() != 1 {
                return Err(CryptoError::TranscriptIncomplete);
            }
        }
        if self.labels.len() != S::FIELDS.len() {
            return Err(CryptoError::TranscriptIncomplete);
        }
        Ok(())
    }
}

#[cfg(any(test, feature = "std"))]
impl Transcript for TranscriptRecorder {
    fn begin(&mut self, tag: DomainTag, version: u32) {
        self.begun = Some((tag, version));
    }
    fn append_parts(&mut self, label: &'static str, _parts: &[&[u8]]) {
        self.labels.push(label);
    }
    fn challenge_scalar(&mut self, _label: &'static str) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Toy {
        a: G1Point,
        b: u64,
        skip_b: bool,
    }
    impl Statement for Toy {
        const FIELDS: &'static [&'static str] = &["a", "b"];
        fn absorb(&self, t: &mut dyn Transcript) {
            t.begin(DomainTag::KeyPok, 1);
            t.append_point("a", &self.a);
            if !self.skip_b {
                t.append_u64("b", self.b);
            }
        }
    }

    /// Demonstrates the Solana-class bug being caught: a statement that forgets a field fails
    /// the coverage check.
    #[test]
    fn coverage_detects_missing_field() {
        let good = Toy {
            a: G1Point::IDENTITY,
            b: 1,
            skip_b: false,
        };
        let mut r = TranscriptRecorder::default();
        good.absorb(&mut r);
        assert_eq!(r.assert_covers::<Toy>(), Ok(()));

        let bad = Toy {
            a: G1Point::IDENTITY,
            b: 1,
            skip_b: true,
        };
        let mut r = TranscriptRecorder::default();
        bad.absorb(&mut r);
        assert_eq!(
            r.assert_covers::<Toy>(),
            Err(CryptoError::TranscriptIncomplete)
        );
    }
}
