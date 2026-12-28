// SPDX-License-Identifier: Apache-2.0
//! CSK-006: transfers that carry a copy of the amount for a named auditor (SPEC.md section 14,
//! CRYPTO-SPEC.md sections 5 to 7). DEMO-ONLY.
//!
//! Every refusal test first shows that the unchanged input is accepted, so it cannot pass
//! because everything is refused. All keys are random and made here (G-SECRETS).
//!
//! `run_protocol` below follows CRYPTO-SPEC.md 6.2 step by step and is independent of
//! `prove_transfer_audited`. It is given false statements on purpose (rule C5): each one must be
//! refused. It does not search for a proof that passes (rule C18).
// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::needless_range_loop)]

use core::marker::PhantomData;

use ark_bn254::{Fr, G1Affine, G1Projective};
use ark_ec::AffineRepr;
use rand_core::{OsRng, RngCore};
use sik_ce_client::bsgs::Bsgs;
use sik_ce_client::issuer::{check_transfer, check_transfer_audited, IssuerDecision};
use sik_ce_client::keys::{AuditorKey, HolderKey, IssuerKey};
use sik_ce_client::native::{fr_from, fr_to, g1_from, g1p_to};
use sik_ce_client::rng::random_fr;
use sik_ce_client::transfer::{
    auditor_decrypt_transfer, ciphertexts_to_wire, holder_decrypt_transfer, issuer_decrypt_limbs,
    prove_transfer, prove_transfer_audited, ProvenTransfer, Side,
};
use sik_ce_client::NativeBackend;
use sik_ce_crypto::backend::HashBackend;
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::limbs::split_u64;
use sik_ce_crypto::params::{GEN_G, GEN_H};
use sik_ce_crypto::sigma::{
    transfer_challenges, verify_auditor_key_pok, verify_key_pok, verify_transfer_validity,
    AuditorKeyPokStatement, KeyPokStatement, TransferContext, TransferValidityStatement,
    KEY_POK_LEN,
};
use sik_ce_crypto::types::{ElGamalCt, TransferCiphertexts};
use sik_ce_crypto::CryptoError;

const LIMBS: usize = 4;
/// Commitments per limb with an auditor, in wire order.
const EQS: [&str; 7] = ["C", "Ds", "Dr", "E1I", "E2I", "E1A", "E2A"];
/// Responses per limb with an auditor, in wire order.
const RESPONSES: [&str; 4] = ["z_v", "z_r", "z_rho", "z_sig"];
const A_LEN: usize = 28 * 64;

type Verdict = Result<(), CryptoError>;

fn ctx_fn(wire: &[u8]) -> Result<[u8; 32], CryptoError> {
    NativeBackend.sha256(&[b"csk-006-test-context", wire])
}

/// The parties of one payment.
struct Parties {
    s: HolderKey,
    r: HolderKey,
    i: IssuerKey,
    a: AuditorKey,
}

impl Parties {
    fn new() -> Self {
        Parties {
            s: HolderKey::generate(),
            r: HolderKey::generate(),
            i: IssuerKey::generate(),
            a: AuditorKey::generate(),
        }
    }

    fn pay(&self, amount: u64) -> ProvenTransfer {
        prove_transfer_audited(
            &ctx_fn,
            &self.s.public(),
            &self.r.public(),
            &self.i.public(),
            &self.a.public(),
            amount,
        )
        .expect("audited transfer")
    }

    fn pay_unaudited(&self, amount: u64) -> ProvenTransfer {
        prove_transfer(
            &ctx_fn,
            &self.s.public(),
            &self.r.public(),
            &self.i.public(),
            amount,
        )
        .expect("transfer without auditor")
    }

    fn verify_with(
        &self,
        auditor: Option<&G1Point>,
        ctx: &[u8; 32],
        cts: &TransferCiphertexts,
        proof: &[u8],
    ) -> Verdict {
        let (sk, rk, ik) = (self.s.public(), self.r.public(), self.i.public());
        verify_transfer_validity(
            &NativeBackend,
            &TransferValidityStatement {
                context: TransferContext {
                    context_hash: ctx,
                    sender_key: &sk,
                    receiver_key: &rk,
                    issuer_key: &ik,
                    auditor_key: auditor,
                },
                ciphertexts: cts,
            },
            proof,
        )
    }

    /// Verify against this payment's auditor.
    fn verify(&self, pt: &ProvenTransfer) -> Verdict {
        self.verify_with(
            Some(&self.a.public()),
            &pt.context_hash,
            &pt.ciphertexts,
            &pt.proof,
        )
    }

    fn check(&self, pt: &ProvenTransfer, balance: u64, auditor: Option<&G1Point>, t: &Bsgs) -> Dec {
        check_transfer_audited(
            &self.i,
            &pt.context_hash,
            &self.s.public(),
            &self.r.public(),
            &pt.ciphertexts,
            &pt.proof,
            balance,
            t,
            auditor,
        )
    }
}

type Dec = Result<IssuerDecision, CryptoError>;

/// The issuer reports a refusal because the proof does not verify, as `check_transfer` does.
fn assert_proof_refused(d: Dec) {
    let d = d.expect("a decision, not an error");
    assert!(!d.proof_ok && !d.approve, "{d:?}");
}

/// What one run of the protocol encrypts. Honest when all three amounts agree and
/// `copy_key` is the named auditor.
struct Run {
    committed: [Fr; LIMBS],
    auditor_copy: [Fr; LIMBS],
    copy_key: G1Point,
    with_auditor: bool,
}

fn limbs_fr(amount: u64) -> [Fr; LIMBS] {
    split_u64(amount).map(|x| Fr::from(x as u64))
}

impl Run {
    fn honest(p: &Parties, amount: u64) -> Self {
        Run {
            committed: limbs_fr(amount),
            auditor_copy: limbs_fr(amount),
            copy_key: p.a.public(),
            with_auditor: true,
        }
    }
}

/// Ciphertexts and equation commitments of one run, before the challenge.
struct Committed {
    cts: TransferCiphertexts,
    /// 28 commitments, or 20 without an auditor, in wire order.
    a: Vec<G1Projective>,
    witness: Vec<[Fr; 4]>,
    nonces: Vec<[Fr; 4]>,
}

/// CRYPTO-SPEC.md 6.2 with the statement of 6.1, first half: encrypt and commit.
fn commit(p: &Parties, run: &Run) -> Committed {
    let g = G1Affine::generator();
    let h = g1_from(&GEN_H).unwrap();
    let (ps, pr) = (
        g1_from(&p.s.public()).unwrap(),
        g1_from(&p.r.public()).unwrap(),
    );
    let (pi, pa) = (
        g1_from(&p.i.public()).unwrap(),
        g1_from(&run.copy_key).unwrap(),
    );
    let zero = ElGamalCt {
        e1: G1Point::IDENTITY,
        e2: G1Point::IDENTITY,
    };
    let mut cts = TransferCiphertexts {
        commitments: [G1Point::IDENTITY; LIMBS],
        sender_handles: [G1Point::IDENTITY; LIMBS],
        receiver_handles: [G1Point::IDENTITY; LIMBS],
        issuer: [zero; LIMBS],
        auditor: None,
    };
    let mut copy = [zero; LIMBS];
    let (mut witness, mut nonces, mut a) = (vec![], vec![], vec![]);
    for l in 0..LIMBS {
        let (v, va) = (run.committed[l], run.auditor_copy[l]);
        let [r, rho, sig, kv, kr, krho, ksig] = [(); 7].map(|_| random_fr());
        cts.commitments[l] = g1p_to(&(g * v + h * r));
        cts.sender_handles[l] = g1p_to(&(ps * r));
        cts.receiver_handles[l] = g1p_to(&(pr * r));
        cts.issuer[l] = ElGamalCt {
            e1: g1p_to(&(g * rho)),
            e2: g1p_to(&(g * v + pi * rho)),
        };
        copy[l] = ElGamalCt {
            e1: g1p_to(&(g * sig)),
            e2: g1p_to(&(g * va + pa * sig)),
        };
        a.extend([
            g * kv + h * kr,
            ps * kr,
            pr * kr,
            g * krho,
            g * kv + pi * krho,
        ]);
        if run.with_auditor {
            a.extend([g * ksig, g * kv + pa * ksig]);
        }
        witness.push([v, r, rho, sig]);
        nonces.push([kv, kr, krho, ksig]);
    }
    if run.with_auditor {
        cts.auditor = Some(copy);
    }
    Committed {
        cts,
        a,
        witness,
        nonces,
    }
}

/// Second half: absorb, squeeze, respond. `edit` may change the equation commitments before the
/// challenge is computed over them. (Calling this twice on one `Committed` reuses nonces; the
/// keys and amounts here are throwaway.)
fn respond(p: &Parties, c: &Committed, edit: &dyn Fn(&mut [G1Projective])) -> ProvenTransfer {
    let mut a = c.a.clone();
    edit(&mut a);
    let cts = c.cts;
    let with_auditor = cts.auditor.is_some();
    let wire = ciphertexts_to_wire(&cts);
    let context_hash = ctx_fn(&wire).unwrap();
    let (sk, rk, ik, ak) = (p.s.public(), p.r.public(), p.i.public(), p.a.public());
    let st = TransferValidityStatement {
        context: TransferContext {
            context_hash: &context_hash,
            sender_key: &sk,
            receiver_key: &rk,
            issuer_key: &ik,
            auditor_key: with_auditor.then_some(&ak),
        },
        ciphertexts: &cts,
    };
    let mut proof: Vec<u8> = a.iter().flat_map(|x| g1p_to(x).to_be_bytes()).collect();
    let (e, _) = transfer_challenges(&NativeBackend, &st, &proof, None).unwrap();
    let e = fr_from(&e);
    let n = if with_auditor { 4 } else { 3 };
    for (k, w) in c.nonces.iter().zip(&c.witness) {
        for j in 0..n {
            proof.extend_from_slice(&fr_to(&(k[j] + e * w[j])).to_be_bytes());
        }
    }
    ProvenTransfer {
        ciphertexts: cts,
        ciphertexts_wire: wire,
        context_hash,
        proof,
    }
}

fn unedited(_: &mut [G1Projective]) {}

fn run_protocol(p: &Parties, run: &Run) -> ProvenTransfer {
    respond(p, &commit(p, run), &unedited)
}

fn boundary_amounts() -> Vec<u64> {
    let mut v = vec![
        0,
        1,
        65_535,
        65_536,
        (1 << 32) - 1,
        1 << 32,
        (1 << 48) - 1,
        1 << 48,
        u64::MAX - 1,
        u64::MAX,
    ];
    v.extend((0..4).map(|_| OsRng.next_u64()));
    v
}

// ---------------------------------------------------------------- accepted transfers

/// Contract: "that auditor recovers the exact amount; another auditor's key recovers nothing";
/// sender, receiver and issuer still read it. C11: domain edges and limb edges.
#[test]
fn round_trip_over_boundary_amounts() {
    let p = Parties::new();
    let t = Bsgs::new(16);
    let stranger = AuditorKey::generate();
    for amount in boundary_amounts() {
        let pt = p.pay(amount);
        assert_eq!(p.verify(&pt), Ok(()), "amount {amount}");
        let c = &pt.ciphertexts;
        assert_eq!(auditor_decrypt_transfer(&p.a, c, &t), Ok(Some(amount)));
        assert_eq!(auditor_decrypt_transfer(&stranger, c, &t), Ok(None));
        let holder = |k, side| holder_decrypt_transfer(k, c, side, &t);
        assert_eq!(holder(&p.s, Side::Sender), Ok(Some(amount)));
        assert_eq!(holder(&p.r, Side::Receiver), Ok(Some(amount)));
        assert_eq!(
            issuer_decrypt_limbs(&p.i, c, &t),
            Ok(split_u64(amount).map(|x| Some(x as u64)))
        );
    }
}

/// SPEC.md 3.2, 3.3: 1,792 B and 2,304 B; the wire form parses back to the same bundle; the
/// proof is bound to the hash of exactly those bytes.
#[test]
fn audited_wire_lengths() {
    let pt = Parties::new().pay(77);
    assert_eq!(pt.ciphertexts_wire.len(), 1_792);
    assert_eq!(pt.proof.len(), 2_304);
    assert_eq!(
        TransferCiphertexts::from_wire(&pt.ciphertexts_wire),
        Ok(pt.ciphertexts)
    );
    assert_eq!(Ok(pt.context_hash), ctx_fn(&pt.ciphertexts_wire));
}

/// The verifier accepts a proof built from the spec text alone: base, equation order and
/// response order are those of SPEC.md 14.3 (C8, C9).
#[test]
fn verifier_follows_the_spec_equations() {
    let p = Parties::new();
    let pt = run_protocol(&p, &Run::honest(&p, 0x0001_2345_6789_abcd));
    assert_eq!(pt.proof.len(), 2_304);
    assert_eq!(p.verify(&pt), Ok(()));
}

/// Rule N2: every limb and channel has its own randomness, and a second payment of the same
/// amount shares no point with the first.
#[test]
fn auditor_copy_uses_fresh_randomness() {
    let p = Parties::new();
    let mut seen = Vec::new();
    for _ in 0..2 {
        let pt = p.pay(0);
        let copy = pt.ciphertexts.auditor.expect("auditor copy");
        for l in 0..LIMBS {
            seen.extend([copy[l].e1, copy[l].e2, pt.ciphertexts.issuer[l].e1]);
        }
        for a in pt.proof[..A_LEN].chunks(64) {
            seen.push(G1Point::from_slice_wellformed(a).unwrap());
        }
    }
    for (i, x) in seen.iter().enumerate() {
        assert!(!seen[i + 1..].contains(x), "point {i} repeats");
    }
}

// ---------------------------------------------------------------- unchanged version-1 behaviour

/// Guard: no auditor keeps today's sizes, verifies, and has nothing for an auditor to open.
#[test]
fn unaudited_transfer_is_unchanged() {
    let p = Parties::new();
    let t = Bsgs::new(16);
    let pt = p.pay_unaudited(300_123);
    assert_eq!(pt.ciphertexts_wire.len(), 1_280);
    assert_eq!(pt.proof.len(), 1_664);
    assert!(pt.ciphertexts.auditor.is_none());
    let v = p.verify_with(None, &pt.context_hash, &pt.ciphertexts, &pt.proof);
    assert_eq!(v, Ok(()));
    assert_eq!(
        auditor_decrypt_transfer(&p.a, &pt.ciphertexts, &t),
        Err(CryptoError::FeatureUnsupported)
    );
}

/// Guard (C15): the two payments recorded on testnet on 2026-11-08 still verify, so neither the
/// version-1 transcript nor its equations changed.
#[test]
fn recorded_version_1_payments_still_verify() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/confidential-engine/testnet-run/run-2026-11-08.json"
    );
    let run: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let hex_of = |v: &serde_json::Value| hex::decode(v.as_str().unwrap()).unwrap();
    let key = |who: &str| {
        G1Point::from_slice_wellformed(&hex_of(&run["parties"][who]["enc_key"])).unwrap()
    };
    let (sk, rk, ik) = (key("alice"), key("bob"), key("issuer"));
    let transfers = run["transfers"].as_array().unwrap();
    assert_eq!(transfers.len(), 2);
    for t in transfers {
        let ctx: [u8; 32] = hex_of(&t["context_hash"]).try_into().unwrap();
        let cts = TransferCiphertexts::from_wire(&hex_of(&t["ciphertexts"])).unwrap();
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &ctx,
                sender_key: &sk,
                receiver_key: &rk,
                issuer_key: &ik,
                auditor_key: None,
            },
            ciphertexts: &cts,
        };
        let v = verify_transfer_validity(&NativeBackend, &st, &hex_of(&t["proof"]));
        assert_eq!(v, Ok(()), "{}", t["tx"]);
    }
}

// ---------------------------------------------------------------- the copy must match the payment

/// C5: the auditor's copy holds another amount in one limb, for each of the four limbs. All
/// other equations hold, so only the `E2A` equation of that limb can refuse it.
#[test]
fn auditor_copy_with_another_amount_is_refused() {
    let p = Parties::new();
    let amount = 0x0004_0003_0002_0001;
    assert_eq!(
        p.verify(&run_protocol(&p, &Run::honest(&p, amount))),
        Ok(())
    );
    let one = Fr::from(1u64);
    for l in 0..LIMBS {
        for wrong in [limbs_fr(amount)[l] + one, limbs_fr(amount)[l] - one] {
            let mut run = Run::honest(&p, amount);
            run.auditor_copy[l] = wrong;
            let pt = run_protocol(&p, &run);
            assert_eq!(p.verify(&pt), Err(CryptoError::ProofInvalid), "limb {l}");
        }
    }
    // Two wrong limbs whose errors cancel, and the same total split differently.
    for (d0, d1) in [(one, -one), (Fr::from(65_536u64), -one)] {
        let mut run = Run::honest(&p, amount);
        run.auditor_copy[0] += d0;
        run.auditor_copy[1] += d1;
        let pt = run_protocol(&p, &run);
        assert_eq!(p.verify(&pt), Err(CryptoError::ProofInvalid));
    }
}

/// C1: a limb of the copy replaced after the proof was made.
#[test]
fn auditor_copy_replaced_after_proving_is_refused() {
    let p = Parties::new();
    let pt = p.pay(500);
    assert_eq!(p.verify(&pt), Ok(()));
    let other = p.pay(500).ciphertexts.auditor.expect("auditor copy");
    for l in 0..LIMBS {
        let mut cts = pt.ciphertexts;
        cts.auditor.as_mut().unwrap()[l] = other[l];
        let v = p.verify_with(Some(&p.a.public()), &pt.context_hash, &cts, &pt.proof);
        assert_eq!(v, Err(CryptoError::ProofInvalid), "limb {l}");
    }
}

/// C5: the copy is encrypted to somebody else's key while the payment names this auditor.
#[test]
fn copy_encrypted_to_another_key_is_refused() {
    let p = Parties::new();
    assert_eq!(p.verify(&run_protocol(&p, &Run::honest(&p, 9))), Ok(()));
    let mut run = Run::honest(&p, 9);
    run.copy_key = AuditorKey::generate().public();
    let pt = run_protocol(&p, &run);
    assert_eq!(p.verify(&pt), Err(CryptoError::ProofInvalid));
}

/// C1: a valid payment checked against a different auditor's key.
#[test]
fn auditor_key_swapped_at_verification_is_refused() {
    let p = Parties::new();
    let pt = p.pay(1_000);
    assert_eq!(p.verify(&pt), Ok(()));
    for key in [AuditorKey::generate().public(), p.i.public(), GEN_G] {
        let v = p.verify_with(Some(&key), &pt.context_hash, &pt.ciphertexts, &pt.proof);
        assert_eq!(v, Err(CryptoError::ProofInvalid));
    }
    let mut ctx = pt.context_hash;
    ctx[31] ^= 1;
    let v = p.verify_with(Some(&p.a.public()), &ctx, &pt.ciphertexts, &pt.proof);
    assert_eq!(v, Err(CryptoError::ProofInvalid));
}

// ---------------------------------------------------------------- every equation, every field

/// C6: one equation is false and the other 27 (or 19) hold. A verifier that skips any single
/// equation accepts one of these.
#[test]
fn each_equation_is_checked() {
    let p = Parties::new();
    let g = G1Affine::generator();
    for with_auditor in [false, true] {
        let mut run = Run::honest(&p, 123_456_789);
        run.with_auditor = with_auditor;
        let key = p.a.public();
        let named = with_auditor.then_some(&key);
        let c = commit(&p, &run);
        let verdict = |edit: &dyn Fn(&mut [G1Projective])| {
            let pt = respond(&p, &c, edit);
            p.verify_with(named, &pt.context_hash, &pt.ciphertexts, &pt.proof)
        };
        let per_limb = if with_auditor { 7 } else { 5 };
        assert_eq!(verdict(&unedited), Ok(()), "auditor: {with_auditor}");
        for j in 0..LIMBS * per_limb {
            assert_eq!(
                verdict(&|a| a[j] += g),
                Err(CryptoError::ProofInvalid),
                "auditor: {with_auditor}, limb {}, equation {}",
                j / per_limb,
                EQS[j % per_limb]
            );
        }
    }
}

/// C3: two equations are false by opposite amounts, so an unweighted sum of all equations is
/// still zero. Pairs: all within limb 0, all between limbs 0 and 1, and the same equation in
/// limb 0 and each other limb, so weights repeated per limb, per equation or by a wrong stride
/// (five instead of seven) are caught.
#[test]
fn errors_that_cancel_across_equations_are_refused() {
    let p = Parties::new();
    let g = G1Affine::generator();
    let c = commit(&p, &Run::honest(&p, 5));
    assert_eq!(p.verify(&respond(&p, &c, &unedited)), Ok(()));
    let mut pairs = Vec::new();
    for j in 0..7 {
        pairs.extend((j + 1..14).map(|k| (j, k)));
        pairs.extend([(j, j + 14), (j, j + 21)]);
    }
    assert_eq!(pairs.len(), 84);
    for (j, k) in pairs {
        let pt = respond(&p, &c, &|a| {
            a[j] += g;
            a[k] -= g;
        });
        assert_eq!(
            p.verify(&pt),
            Err(CryptoError::ProofInvalid),
            "equations {j} and {k}"
        );
    }
}

/// C6: each of the 28 commitments and 16 responses of a finished proof changed alone, to
/// another well-formed value.
#[test]
fn each_proof_field_altered_is_refused() {
    let p = Parties::new();
    let pt = p.pay(42);
    assert_eq!(p.verify(&pt), Ok(()));
    let g = G1Affine::generator();
    let verdict = |proof: &[u8]| {
        p.verify_with(
            Some(&p.a.public()),
            &pt.context_hash,
            &pt.ciphertexts,
            proof,
        )
    };
    for j in 0..28 {
        let at = 64 * j..64 * (j + 1);
        let mut proof = pt.proof.clone();
        let a = g1_from(&G1Point::from_slice_wellformed(&proof[at.clone()]).unwrap()).unwrap();
        proof[at].copy_from_slice(&g1p_to(&(a + g)).to_be_bytes());
        assert_eq!(
            verdict(&proof),
            Err(CryptoError::ProofInvalid),
            "limb {}, commitment {}",
            j / 7,
            EQS[j % 7]
        );
    }
    for j in 0..16 {
        let at = A_LEN + 32 * j..A_LEN + 32 * (j + 1);
        let mut proof = pt.proof.clone();
        let z = fr_from(&Scalar::from_slice_canonical(&proof[at.clone()]).unwrap());
        proof[at].copy_from_slice(&fr_to(&(z + Fr::from(1u64))).to_be_bytes());
        assert_eq!(
            verdict(&proof),
            Err(CryptoError::ProofInvalid),
            "limb {}, response {}",
            j / 4,
            RESPONSES[j % 4]
        );
    }
}

/// The errors one flipped bit may cause: a malformed encoding, a point off the curve, or a
/// failed proof. Never `FeatureUnsupported`.
fn assert_flip_refused(v: Verdict, what: &str) {
    let e = v.expect_err(what);
    assert!(
        matches!(
            e,
            CryptoError::ProofInvalid
                | CryptoError::PointNotOnCurve
                | CryptoError::BadPointFlags
                | CryptoError::NonCanonicalFieldElement
                | CryptoError::NonCanonicalScalar
        ),
        "{what}: {e:?}"
    );
}

/// T10 (sampled): one bit flipped in the proof or in the ciphertexts. The step is coprime to
/// 32 and 64, so every field is hit at varying offsets.
#[test]
fn sampled_byte_flips_are_refused() {
    let p = Parties::new();
    let pt = p.pay(65_537);
    assert_eq!(p.verify(&pt), Ok(()));
    let key = p.a.public();
    for pos in (0..pt.proof.len()).step_by(13) {
        let mut proof = pt.proof.clone();
        proof[pos] ^= 1;
        let v = p.verify_with(Some(&key), &pt.context_hash, &pt.ciphertexts, &proof);
        assert_flip_refused(v, &format!("proof byte {pos}"));
    }
    for pos in (0..pt.ciphertexts_wire.len()).step_by(13) {
        let mut wire = pt.ciphertexts_wire.clone();
        wire[pos] ^= 1;
        let v = TransferCiphertexts::from_wire(&wire)
            .and_then(|c| p.verify_with(Some(&key), &pt.context_hash, &c, &pt.proof));
        assert_flip_refused(v, &format!("ciphertext byte {pos}"));
    }
}

// ---------------------------------------------------------------- shapes and encodings

/// C10: the proof length must be the one of the statement's shape.
#[test]
fn proof_length_must_match_the_shape() {
    let p = Parties::new();
    let (with, without) = (p.pay(3), p.pay_unaudited(3));
    let key = p.a.public();
    let audited =
        |proof: &[u8]| p.verify_with(Some(&key), &with.context_hash, &with.ciphertexts, proof);
    let plain =
        |proof: &[u8]| p.verify_with(None, &without.context_hash, &without.ciphertexts, proof);
    assert_eq!(audited(&with.proof), Ok(()));
    assert_eq!(plain(&without.proof), Ok(()));

    let mut long = with.proof.clone();
    long.push(0);
    for proof in [&with.proof[..2_303], &long, &without.proof, &[]] {
        assert_eq!(audited(proof), Err(CryptoError::BadLength));
    }
    let mut long = without.proof.clone();
    long.push(0);
    for proof in [&without.proof[..1_663], &long, &with.proof, &[]] {
        assert_eq!(plain(proof), Err(CryptoError::BadLength));
    }
}

/// C1, C5: a key without a copy, or a copy without a key, is refused, not ignored.
#[test]
fn key_and_copy_must_come_together() {
    let p = Parties::new();
    let (with, without) = (p.pay(3), p.pay_unaudited(3));
    assert_eq!(p.verify(&with), Ok(()));
    let key = p.a.public();
    for proof in [&with.proof, &without.proof] {
        assert_eq!(
            p.verify_with(None, &with.context_hash, &with.ciphertexts, proof),
            Err(CryptoError::FeatureUnsupported)
        );
        assert_eq!(
            p.verify_with(
                Some(&key),
                &without.context_hash,
                &without.ciphertexts,
                proof
            ),
            Err(CryptoError::FeatureUnsupported)
        );
    }
}

/// Rule T7: identity and off-curve points in the auditor fields.
#[test]
fn identity_and_off_curve_auditor_points_are_refused() {
    let p = Parties::new();
    let pt = p.pay(3);
    assert_eq!(p.verify(&pt), Ok(()));
    let mut b = [0u8; 64];
    b[31] = 1;
    b[63] = 3;
    let off_curve = G1Point::from_be_bytes_wellformed(&b).unwrap();
    for (bad, want) in [
        (G1Point::IDENTITY, CryptoError::IdentityNotAllowed),
        (off_curve, CryptoError::PointNotOnCurve),
    ] {
        let v = p.verify_with(Some(&bad), &pt.context_hash, &pt.ciphertexts, &pt.proof);
        assert_eq!(v, Err(want), "auditor key");
        for l in 0..LIMBS {
            for second in [false, true] {
                let mut cts = pt.ciphertexts;
                let ct = &mut cts.auditor.as_mut().unwrap()[l];
                *(if second { &mut ct.e2 } else { &mut ct.e1 }) = bad;
                let v = p.verify_with(Some(&p.a.public()), &pt.context_hash, &cts, &pt.proof);
                assert_eq!(v, Err(want), "limb {l}");
            }
        }
        for j in 0..28 {
            let mut proof = pt.proof.clone();
            proof[64 * j..64 * (j + 1)].copy_from_slice(&bad.to_be_bytes());
            let v = p.verify_with(
                Some(&p.a.public()),
                &pt.context_hash,
                &pt.ciphertexts,
                &proof,
            );
            assert_eq!(v, Err(want), "commitment {j}");
        }
        let made = prove_transfer_audited(
            &ctx_fn,
            &p.s.public(),
            &p.r.public(),
            &p.i.public(),
            &bad,
            3,
        );
        assert_eq!(made.map(|_| ()), Err(want), "prover");
    }
}

/// A limb above 16 bits is not an amount: the auditor gets nothing instead of a wrong number.
#[test]
fn out_of_range_limb_does_not_open() {
    let p = Parties::new();
    let t = Bsgs::new(16);
    let honest = run_protocol(&p, &Run::honest(&p, 7));
    assert_eq!(
        auditor_decrypt_transfer(&p.a, &honest.ciphertexts, &t),
        Ok(Some(7))
    );
    // A table that covers more than one limb must not let the value through either.
    let wide = Bsgs::new(20);
    for l in 0..LIMBS {
        let mut run = Run::honest(&p, 7);
        run.committed[l] = Fr::from(65_536u64);
        run.auditor_copy[l] = Fr::from(65_536u64);
        let pt = run_protocol(&p, &run);
        for table in [&t, &wide] {
            assert_eq!(
                auditor_decrypt_transfer(&p.a, &pt.ciphertexts, table),
                Ok(None),
                "limb {l}"
            );
        }
    }
}

// ---------------------------------------------------------------- auditor keys

fn verify_pok(ctx: &[u8; 32], key: &G1Point, proof: &[u8]) -> Verdict {
    let st = AuditorKeyPokStatement {
        context_hash: ctx,
        key,
    };
    verify_auditor_key_pok(&NativeBackend, &st, proof)
}

/// C1, C5: the key proof is bound to the context and to the key.
#[test]
fn auditor_key_proof_is_bound_to_context_and_key() {
    let k = AuditorKey::generate();
    let ctx = [7u8; 32];
    let pok = k.prove_pok(&ctx).expect("auditor key proof");
    assert_eq!(pok.len(), KEY_POK_LEN);
    assert_eq!(verify_pok(&ctx, &k.public(), &pok), Ok(()));

    let mut other_ctx = ctx;
    other_ctx[0] ^= 1;
    assert_eq!(
        verify_pok(&other_ctx, &k.public(), &pok),
        Err(CryptoError::ProofInvalid)
    );
    assert_eq!(
        verify_pok(&ctx, &AuditorKey::generate().public(), &pok),
        Err(CryptoError::ProofInvalid)
    );
    assert_eq!(
        verify_pok(&ctx, &G1Point::IDENTITY, &pok),
        Err(CryptoError::IdentityNotAllowed)
    );
}

/// C6, C10: every byte of the 96-byte proof matters, and so does its length.
#[test]
fn altered_auditor_key_proof_is_refused() {
    let k = AuditorKey::generate();
    let ctx = [7u8; 32];
    let pok = k.prove_pok(&ctx).expect("auditor key proof");
    let key = k.public();
    assert_eq!(verify_pok(&ctx, &key, &pok), Ok(()));
    for pos in 0..pok.len() {
        let mut bad = pok;
        bad[pos] ^= 1;
        assert_flip_refused(
            verify_pok(&ctx, &key, &bad),
            &format!("key proof byte {pos}"),
        );
    }
    let mut long = pok.to_vec();
    long.push(0);
    for bad in [&pok[..95], &long, &[]] {
        assert_eq!(verify_pok(&ctx, &key, bad), Err(CryptoError::BadLength));
    }
}

/// C4: holder and auditor key proofs are not interchangeable, even for the same secret.
#[test]
fn holder_and_auditor_key_proofs_do_not_mix() {
    let a = AuditorKey::generate();
    let h = HolderKey::from_secret(&a.secret()).unwrap();
    let ctx = [7u8; 32];
    let auditor_pok = a.prove_pok(&ctx).expect("auditor key proof");
    let holder_pok = h.prove_pok(&ctx).unwrap();
    assert_eq!(verify_pok(&ctx, &a.public(), &auditor_pok), Ok(()));
    for key in [a.public(), h.public()] {
        assert_eq!(
            verify_pok(&ctx, &key, &holder_pok),
            Err(CryptoError::ProofInvalid)
        );
        let st = KeyPokStatement {
            context_hash: &ctx,
            key: &key,
        };
        assert_eq!(
            verify_key_pok(&NativeBackend, &st, &auditor_pok),
            Err(CryptoError::ProofInvalid)
        );
    }
}

/// `Probe::<T>::CLONES` is the inherent constant when `T: Clone`, else the trait's.
struct Probe<T>(PhantomData<T>);
trait NotClone {
    const CLONES: bool = false;
}
impl<T> NotClone for Probe<T> {}
impl<T: Clone> Probe<T> {
    const CLONES: bool = true;
}

/// C16: the secret does not leak through `Debug`, copies or zero values; public = x*G.
#[test]
fn auditor_key_hides_its_secret() {
    let k = AuditorKey::generate();
    assert_eq!(format!("{k:?}"), "AuditorKey(<secret>)");
    let same = AuditorKey::from_secret(&k.secret()).unwrap();
    assert_eq!(same.public(), k.public());
    assert_eq!(
        k.public(),
        g1p_to(&(G1Affine::generator() * fr_from(&k.secret())))
    );
    assert_eq!(
        AuditorKey::from_secret(&Scalar::ZERO).map(|_| ()),
        Err(CryptoError::ZeroScalar)
    );
    assert_ne!(k.public(), AuditorKey::generate().public());
    const { assert!(Probe::<HolderKey>::CLONES) };
    const { assert!(!Probe::<AuditorKey>::CLONES) };
    assert!(core::mem::needs_drop::<AuditorKey>(), "not wiped on drop");
}

// ---------------------------------------------------------------- the issuer's check

/// SPEC.md 7 and API: the issuer re-verifies the audited proof before it signs.
#[test]
fn issuer_check_of_an_audited_transfer() {
    let p = Parties::new();
    let t = Bsgs::new(16);
    let key = p.a.public();
    let pt = p.pay(70_000);
    let good = p.check(&pt, 100_000, Some(&key), &t).expect("decision");
    assert!(good.approve && good.proof_ok, "{good:?}");
    assert_eq!(good.amount, Some(70_000));

    let poor = p.check(&pt, 69_999, Some(&key), &t).expect("decision");
    assert!(poor.proof_ok && !poor.sufficient && !poor.approve);

    let mut tampered = pt.clone();
    *tampered.proof.last_mut().unwrap() ^= 1;
    assert_proof_refused(p.check(&tampered, 100_000, Some(&key), &t));

    let stranger = AuditorKey::generate().public();
    assert_proof_refused(p.check(&pt, 100_000, Some(&stranger), &t));
    assert_proof_refused(p.check(&pt, 100_000, None, &t));

    let mut run = Run::honest(&p, 70_000);
    run.auditor_copy[0] += Fr::from(1u64);
    let lying = run_protocol(&p, &run);
    assert_proof_refused(p.check(&lying, 100_000, Some(&key), &t));
}

/// Without an auditor the new function decides exactly as `check_transfer`.
#[test]
fn issuer_check_without_auditor_matches_the_old_one() {
    let p = Parties::new();
    let t = Bsgs::new(16);
    let pt = p.pay_unaudited(70_000);
    for balance in [100_000, 69_999] {
        let old = check_transfer(
            &p.i,
            &pt.context_hash,
            &p.s.public(),
            &p.r.public(),
            &pt.ciphertexts,
            &pt.proof,
            balance,
            &t,
        );
        assert_eq!(p.check(&pt, balance, None, &t), old);
        assert_eq!(old.unwrap().approve, balance == 100_000);
    }
    assert_proof_refused(p.check(&pt, 100_000, Some(&p.a.public()), &t));
}
