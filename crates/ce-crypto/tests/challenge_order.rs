// SPDX-License-Identifier: Apache-2.0
//! CSK-006, spec review: the order in which a transfer proof enters its two challenges
//! (CRYPTO-SPEC.md rule T5, ENGINEERING.md rule C3). `e` depends on the statement and on every
//! commitment. The batching weight `omega` depends on all of that and on every response; if it
//! did not, the weights would be known before the responses are chosen. DEMO-ONLY.

// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;

use sik_ce_client::keys::{AuditorKey, HolderKey, IssuerKey};
use sik_ce_client::transfer::{prove_transfer, prove_transfer_audited, ProvenTransfer};
use sik_ce_client::NativeBackend;
use sik_ce_crypto::backend::{FrBackend, G1Backend, HashBackend};
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::params::{GEN_G, GEN_H};
use sik_ce_crypto::sigma::{
    transfer_challenges, verify_transfer_validity, TransferContext, TransferValidityStatement,
};
use sik_ce_crypto::types::TransferCiphertexts;
use sik_ce_crypto::CryptoError;

/// One valid payment with its public keys, in one of the two shapes.
struct Case {
    keys: [G1Point; 3],
    auditor: Option<G1Point>,
    pt: ProvenTransfer,
    a_len: usize,
}

impl Case {
    fn new(with_auditor: bool) -> Self {
        let keys = [
            HolderKey::generate().public(),
            HolderKey::generate().public(),
            IssuerKey::generate().public(),
        ];
        let auditor = with_auditor.then(|| AuditorKey::generate().public());
        let ctx = |_: &[u8]| Ok([7; 32]);
        let [s, r, i] = &keys;
        let pt = match &auditor {
            Some(a) => prove_transfer_audited(&ctx, s, r, i, a, 300_123),
            None => prove_transfer(&ctx, s, r, i, 300_123),
        }
        .unwrap();
        let (a_len, len) = if with_auditor {
            (1_792, 2_304)
        } else {
            (1_280, 1_664)
        };
        assert_eq!(pt.proof.len(), len);
        Case {
            keys,
            auditor,
            pt,
            a_len,
        }
    }

    fn both() -> [Self; 2] {
        [Self::new(false), Self::new(true)]
    }

    /// Commitments and responses of the proof.
    fn parts(&self) -> (&[u8], &[u8]) {
        self.pt.proof.split_at(self.a_len)
    }

    fn with_statement<T>(
        &self,
        auditor: Option<&G1Point>,
        cts: &TransferCiphertexts,
        f: impl FnOnce(&TransferValidityStatement<'_>) -> T,
    ) -> T {
        f(&TransferValidityStatement {
            context: TransferContext {
                context_hash: &self.pt.context_hash,
                sender_key: &self.keys[0],
                receiver_key: &self.keys[1],
                issuer_key: &self.keys[2],
                auditor_key: auditor,
            },
            ciphertexts: cts,
        })
    }

    fn challenges_for(
        &self,
        auditor: Option<&G1Point>,
        cts: &TransferCiphertexts,
        a: &[u8],
        z: &[u8],
    ) -> (Scalar, Scalar) {
        self.with_statement(auditor, cts, |st| {
            let (e, omega) = transfer_challenges(&NativeBackend, st, a, Some(z)).unwrap();
            // The prover asks before it has responses and must get the same `e`.
            let early = transfer_challenges(&NativeBackend, st, a, None).unwrap();
            assert_eq!(early, (e, None));
            (e, omega.expect("omega"))
        })
    }

    fn challenges(&self, a: &[u8], z: &[u8]) -> (Scalar, Scalar) {
        self.challenges_for(self.auditor.as_ref(), &self.pt.ciphertexts, a, z)
    }
}

/// C3: any change to any response changes `omega`, and never `e`.
#[test]
fn omega_depends_on_every_response_byte() {
    for c in Case::both() {
        let (a, z) = c.parts();
        let (e, omega) = c.challenges(a, z);
        assert_ne!(e, omega);
        for pos in 0..z.len() {
            let mut other = z.to_vec();
            other[pos] ^= 1;
            let (e2, omega2) = c.challenges(a, &other);
            assert_eq!(e2, e, "response byte {pos} of {} changed e", z.len());
            assert_ne!(omega2, omega, "response byte {pos} of {}", z.len());
        }
    }
}

/// T5: any change to any commitment changes both challenges.
#[test]
fn both_challenges_depend_on_every_commitment_byte() {
    for c in Case::both() {
        let (a, z) = c.parts();
        let (e, omega) = c.challenges(a, z);
        for pos in 0..a.len() {
            let mut other = a.to_vec();
            other[pos] ^= 1;
            let (e2, omega2) = c.challenges(&other, z);
            assert_ne!(e2, e, "commitment byte {pos} of {}", a.len());
            assert_ne!(omega2, omega, "commitment byte {pos} of {}", a.len());
        }
    }
}

/// C1: the auditor key and each of the eight points of the copy change both challenges.
#[test]
fn both_challenges_depend_on_the_auditor_key_and_copy() {
    let c = Case::new(true);
    let (a, z) = c.parts();
    let (e, omega) = c.challenges(a, z);
    let assert_differs = |(e2, omega2): (Scalar, Scalar), what: &str| {
        assert_ne!(e2, e, "{what}");
        assert_ne!(omega2, omega, "{what}");
    };
    let cts = &c.pt.ciphertexts;
    assert_differs(c.challenges_for(Some(&GEN_G), cts, a, z), "other key");
    assert_differs(c.challenges_for(None, cts, a, z), "no key");
    for point in 0..8 {
        let mut other = *cts;
        let ct = &mut other.auditor.as_mut().unwrap()[point / 2];
        *(if point % 2 == 0 {
            &mut ct.e1
        } else {
            &mut ct.e2
        }) = GEN_H;
        assert_differs(
            c.challenges_for(c.auditor.as_ref(), &other, a, z),
            &format!("copy point {point}"),
        );
    }
    let mut none = *cts;
    none.auditor = None;
    assert_differs(c.challenges_for(c.auditor.as_ref(), &none, a, z), "no copy");
}

// ---------------------------------------------------------------- inside the verifier

/// The native backend, writing down every hash input and output in order.
#[derive(Default)]
struct Recorder(RefCell<Vec<(Vec<u8>, [u8; 32])>>);

impl HashBackend for Recorder {
    fn sha256(&self, parts: &[&[u8]]) -> Result<[u8; 32], CryptoError> {
        let out = NativeBackend.sha256(parts)?;
        self.0.borrow_mut().push((parts.concat(), out));
        Ok(out)
    }
}

impl FrBackend for Recorder {
    fn add(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        FrBackend::add(&NativeBackend, a, b)
    }
    fn sub(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        FrBackend::sub(&NativeBackend, a, b)
    }
    fn mul(&self, a: &Scalar, b: &Scalar) -> Result<Scalar, CryptoError> {
        FrBackend::mul(&NativeBackend, a, b)
    }
    fn inv(&self, a: &Scalar) -> Result<Scalar, CryptoError> {
        FrBackend::inv(&NativeBackend, a)
    }
    fn reduce_wide(&self, hi: &[u8; 32], lo: &[u8; 32]) -> Result<Scalar, CryptoError> {
        NativeBackend.reduce_wide(hi, lo)
    }
}

impl G1Backend for Recorder {
    fn add(&self, a: &G1Point, b: &G1Point) -> Result<G1Point, CryptoError> {
        G1Backend::add(&NativeBackend, a, b)
    }
    fn mul(&self, p: &G1Point, k: &Scalar) -> Result<G1Point, CryptoError> {
        G1Backend::mul(&NativeBackend, p, k)
    }
    fn msm(&self, points: &[G1Point], scalars: &[Scalar]) -> Result<G1Point, CryptoError> {
        NativeBackend.msm(points, scalars)
    }
    fn is_on_curve(&self, p: &G1Point) -> Result<bool, CryptoError> {
        NativeBackend.is_on_curve(p)
    }
}

/// `u32be(len label) || label || u32be(len bytes) || bytes` (transcript.rs, rule T4).
fn frame(label: &str, bytes: &[u8]) -> Vec<u8> {
    let len = |n: usize| u32::try_from(n).unwrap().to_be_bytes();
    [
        &len(label.len()),
        label.as_bytes(),
        &len(bytes.len()),
        bytes,
    ]
    .concat()
}

/// The verifier itself hashes all commitments, then draws `e`, then hashes all responses, then
/// draws `omega`, each step chained to the one before. The tests above would not notice a
/// verifier that hands `transfer_challenges` something other than the proof's responses.
#[test]
fn verifier_absorbs_the_whole_proof_before_omega() {
    for c in Case::both() {
        let (a, z) = c.parts();
        let recorder = Recorder::default();
        let verdict = c.with_statement(c.auditor.as_ref(), &c.pt.ciphertexts, |st| {
            verify_transfer_validity(&recorder, st, &c.pt.proof)
        });
        assert_eq!(verdict, Ok(()));
        let log = recorder.0.into_inner();
        assert!(log.len() >= 8);

        // The last eight hashes: absorb, three for `e`, absorb, three for `omega`. A challenge
        // hashes the state with 1 and 2 for the value and with 0 for the next state.
        let steps = [
            frame("proof_commitments", a),
            [frame("challenge", b"e"), vec![1]].concat(),
            [frame("challenge", b"e"), vec![2]].concat(),
            [frame("challenge", b"e"), vec![0]].concat(),
            frame("proof_responses", z),
            [frame("challenge", b"omega"), vec![1]].concat(),
            [frame("challenge", b"omega"), vec![2]].concat(),
            [frame("challenge", b"omega"), vec![0]].concat(),
        ];
        let tail = &log[log.len() - 8..];
        for (i, ((input, _), step)) in tail.iter().zip(&steps).enumerate() {
            assert_eq!(
                &input[32..],
                &step[..],
                "hash {i} from the end of the transcript"
            );
        }
        let state_after = |i: usize| &tail[i].1[..];
        for (i, from) in [(1, 0), (2, 0), (3, 0), (4, 3), (5, 4), (6, 4), (7, 4)] {
            assert_eq!(
                &tail[i].0[..32],
                state_after(from),
                "hash {i} is not chained"
            );
        }
    }
}
