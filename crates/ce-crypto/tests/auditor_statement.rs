// SPDX-License-Identifier: Apache-2.0
//! CSK-006: transcript coverage of the auditor statements, the new domain tag, and the issuer
//! context hash with and without an auditor (SPEC.md 14.2 to 14.4). DEMO-ONLY.
//!
//! Expected hashes come from `reference/confidential-engine/gen_context_hash_vectors.py`, written
//! from the spec, not from this crate. Bug classes: C1 and C2 (a public value missing from the
//! transcript), C4 (domain tags), C8 (independent vectors), C13, C15 (format drift).
// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::Value;
use sik_ce_client::NativeBackend;
use sik_ce_crypto::context::{context_hash, AttestOp, AttestationContext};
use sik_ce_crypto::domain::DomainTag;
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::params::{GEN_G, GEN_H};
use sik_ce_crypto::sigma::{
    AuditorKeyPokStatement, TransferContext, TransferValidityStatement, EQS_PER_LIMB_AUDITED,
    RESPONSES_PER_LIMB_AUDITED, SIGMA_VERSION, TRANSFER_MSM_POINTS, TRANSFER_MSM_POINTS_AUDITED,
    TRANSFER_PROOF_A_LEN_AUDITED, TRANSFER_PROOF_LEN, TRANSFER_PROOF_LEN_AUDITED,
};
use sik_ce_crypto::transcript::{Statement, Transcript, TranscriptRecorder};
use sik_ce_crypto::types::{ElGamalCt, TransferCiphertexts};
use sik_ce_crypto::CryptoError;

const AUDITOR_TAG: &str = "SIK-CE/v1/sigma/auditor-key-pok";

/// Records what each label absorbed. Hashes nothing.
#[derive(Default)]
struct Capture {
    begun: Option<(DomainTag, u32)>,
    items: Vec<(&'static str, Vec<u8>)>,
}

impl Transcript for Capture {
    fn begin(&mut self, tag: DomainTag, version: u32) {
        assert!(self.begun.is_none(), "begin called twice");
        assert!(self.items.is_empty(), "absorbed before begin");
        self.begun = Some((tag, version));
    }
    fn append_parts(&mut self, label: &'static str, parts: &[&[u8]]) {
        self.items.push((label, parts.concat()));
    }
    fn challenge_scalar(&mut self, _label: &'static str) -> Result<Scalar, CryptoError> {
        Err(CryptoError::BackendUnavailable)
    }
}

fn vectors() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../vectors/confidential-engine/context-hash-v1.json"
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["vectors"].as_array().unwrap().clone()
}

fn vector(id: &str) -> Value {
    vectors()
        .into_iter()
        .find(|v| v["id"] == id)
        .unwrap_or_else(|| panic!("vector {id} missing"))
}

fn unhex(v: &Value) -> Vec<u8> {
    let h = v.as_str().unwrap();
    assert!(h.len().is_multiple_of(2));
    (0..h.len() / 2)
        .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

/// Owned inputs of a context hash, so that tests can change one of them.
#[derive(Clone)]
struct Ctx {
    contract: Vec<u8>,
    network_id: [u8; 32],
    op: AttestOp,
    from: Vec<u8>,
    to: Vec<u8>,
    operator: Vec<u8>,
    from_version: u32,
    issuer_epoch: u32,
    auditor_epoch: u32,
    range_mode: u8,
    valid_until: u32,
    ct_hash: [u8; 32],
    amount: i128,
    auditor: Vec<u8>,
}

impl Ctx {
    fn from_vector(v: &Value) -> Self {
        let i = &v["input"];
        let n = |k: &str| u32::try_from(i[k].as_u64().unwrap()).unwrap();
        Ctx {
            contract: unhex(&i["contract"]),
            network_id: unhex(&i["network_id"]).try_into().unwrap(),
            op: match n("op") {
                1 => AttestOp::Transfer,
                7 => AttestOp::AuditorRegister,
                x => panic!("op {x} has no vector"),
            },
            from: unhex(&i["from"]),
            to: unhex(&i["to"]),
            operator: unhex(&i["operator"]),
            from_version: n("from_version"),
            issuer_epoch: n("issuer_epoch"),
            auditor_epoch: n("auditor_epoch"),
            range_mode: u8::try_from(n("range_mode")).unwrap(),
            valid_until: n("valid_until"),
            ct_hash: unhex(&i["ct_hash"]).try_into().unwrap(),
            amount: i["amount"].as_str().unwrap().parse().unwrap(),
            auditor: unhex(&i["auditor"]),
        }
    }

    fn hash(&self) -> Result<[u8; 32], CryptoError> {
        context_hash(
            &NativeBackend,
            &AttestationContext {
                contract: &self.contract,
                network_id: &self.network_id,
                op: self.op,
                from: &self.from,
                to: &self.to,
                operator: &self.operator,
                from_version: self.from_version,
                issuer_epoch: self.issuer_epoch,
                auditor_epoch: self.auditor_epoch,
                range_mode: self.range_mode,
                valid_until: self.valid_until,
                ct_hash: &self.ct_hash,
                amount: self.amount,
                auditor: &self.auditor,
            },
        )
    }
}

fn audited() -> Ctx {
    Ctx::from_vector(&vector("context_hash/transfer_account_auditor"))
}

// ---------------------------------------------------------------- statements

/// C1, C2: context, base and key are all absorbed, in the declared order, with their values.
#[test]
fn auditor_key_statement_absorbs_every_public_value() {
    let ctx = [0x5a; 32];
    let st = AuditorKeyPokStatement {
        context_hash: &ctx,
        key: &GEN_H,
    };
    assert_eq!(
        <AuditorKeyPokStatement as Statement>::FIELDS,
        ["context_hash", "generator_g", "key"]
    );
    let mut r = TranscriptRecorder::default();
    st.absorb(&mut r);
    assert_eq!(r.assert_covers::<AuditorKeyPokStatement>(), Ok(()));

    let mut c = Capture::default();
    st.absorb(&mut c);
    assert_eq!(c.begun, Some((DomainTag::AuditorKeyPok, SIGMA_VERSION)));
    assert_eq!(
        c.items,
        vec![
            ("context_hash", ctx.to_vec()),
            ("generator_g", GEN_G.to_be_bytes().to_vec()),
            ("key", GEN_H.to_be_bytes().to_vec()),
        ]
    );
}

/// C1: the auditor key and all eight points of the auditor copy reach the transcript, in wire
/// order; without an auditor both items are absorbed empty.
#[test]
fn transfer_statement_absorbs_auditor_key_and_copy() {
    let z = G1Point::IDENTITY;
    let zero = ElGamalCt { e1: z, e2: z };
    let mut copy = [zero; 4];
    copy[0].e1 = GEN_G;
    copy[1].e2 = GEN_H;
    copy[3].e2 = GEN_G;
    let mut wire = Vec::new();
    for ct in &copy {
        wire.extend_from_slice(&ct.e1.to_be_bytes());
        wire.extend_from_slice(&ct.e2.to_be_bytes());
    }
    let ctx = [1u8; 32];
    let absorbed = |key: Option<&G1Point>, auditor: Option<[ElGamalCt; 4]>| {
        let cts = TransferCiphertexts {
            commitments: [z; 4],
            sender_handles: [z; 4],
            receiver_handles: [z; 4],
            issuer: [zero; 4],
            auditor,
        };
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &ctx,
                sender_key: &z,
                receiver_key: &z,
                issuer_key: &z,
                auditor_key: key,
            },
            ciphertexts: &cts,
        };
        let mut r = TranscriptRecorder::default();
        st.absorb(&mut r);
        assert_eq!(r.assert_covers::<TransferValidityStatement>(), Ok(()));
        let mut c = Capture::default();
        st.absorb(&mut c);
        let get = |label: &str| c.items.iter().find(|(l, _)| *l == label).unwrap().1.clone();
        (get("auditor_key_or_absent"), get("auditor_ct_or_absent"))
    };
    assert_eq!(
        absorbed(Some(&GEN_H), Some(copy)),
        (GEN_H.to_be_bytes().to_vec(), wire)
    );
    assert_eq!(absorbed(None, None), (vec![], vec![]));
}

/// SPEC.md 3.3 and 14.3: sizes of the audited proof.
#[test]
fn audited_proof_sizes() {
    assert_eq!(EQS_PER_LIMB_AUDITED, 7);
    assert_eq!(RESPONSES_PER_LIMB_AUDITED, 4);
    assert_eq!(TRANSFER_PROOF_A_LEN_AUDITED, 1_792);
    assert_eq!(TRANSFER_PROOF_LEN_AUDITED, 2_304);
    assert_eq!(TRANSFER_MSM_POINTS_AUDITED, 62);
    assert_eq!((TRANSFER_PROOF_LEN, TRANSFER_MSM_POINTS), (1_664, 45));
}

// ---------------------------------------------------------------- domain tag

/// C4: the new tag has its own string, and no tag equals or starts another.
#[test]
fn auditor_tag_is_distinct_and_prefix_free() {
    assert_eq!(DomainTag::AuditorKeyPok.as_str(), AUDITOR_TAG);
    assert_eq!(DomainTag::ALL.len(), 13);
    let same = DomainTag::ALL
        .iter()
        .filter(|t| **t == DomainTag::AuditorKeyPok)
        .count();
    assert_eq!(same, 1);
    for t in DomainTag::ALL {
        if t != DomainTag::AuditorKeyPok {
            let s = t.as_str();
            assert!(!s.starts_with(AUDITOR_TAG) && !AUDITOR_TAG.starts_with(s));
        }
    }
}

// ---------------------------------------------------------------- context hash

/// C15: the version-1 hash cannot drift. The value was signed by the issuer and accepted on
/// testnet on 2026-11-08, and the Python generator reproduces it.
#[test]
fn hash_without_auditor_is_the_recorded_version_1_hash() {
    let v = vector("context_hash/v1_testnet_transfer");
    let want = "5e27c708d0427ac15113ecb16ba17bb0578fa920a3448c091bffff004f8c7441";
    assert_eq!(v["expected"]["context_hash"], want);
    let c = Ctx::from_vector(&v);
    assert!(c.auditor.is_empty() && c.auditor_epoch == 0);
    assert_eq!(
        c.hash().unwrap().to_vec(),
        unhex(&v["expected"]["context_hash"])
    );
}

/// C8: every context-hash vector, accepted and refused, matches the Python reference.
#[test]
fn context_hash_matches_the_python_reference() {
    let all = vectors();
    assert_eq!(all.len(), 6);
    assert!(all.iter().all(|v| v["kind"] == "context_hash"));
    for v in &all {
        let got = Ctx::from_vector(v).hash();
        if v["negative"] == true {
            assert_eq!(v["expected"]["error"], "FeatureUnsupported");
            assert_eq!(got, Err(CryptoError::FeatureUnsupported), "{}", v["id"]);
        } else {
            let want = unhex(&v["expected"]["context_hash"]);
            assert_eq!(got.map(|h| h.to_vec()), Ok(want), "{}", v["id"]);
        }
    }
}

/// C13: naming an auditor changes the hash, and so does naming a different one.
#[test]
fn hash_covers_the_auditor_address() {
    let a = audited();
    let with = a.hash().unwrap();

    let mut none = a.clone();
    none.auditor = vec![];
    none.auditor_epoch = 0;
    assert_ne!(none.hash().unwrap(), with);

    for i in 0..a.auditor.len() {
        let mut other = a.clone();
        other.auditor[i] ^= 1;
        assert_ne!(
            other.hash().unwrap(),
            with,
            "auditor byte {i} is not covered"
        );
    }
}

/// SPEC.md 14.3: an epoch without an address, or an address without an epoch, has no hash.
#[test]
fn auditor_and_epoch_must_agree() {
    let a = audited();
    a.hash().expect("matching auditor and epoch");

    let mut no_epoch = a.clone();
    no_epoch.auditor_epoch = 0;
    assert_eq!(no_epoch.hash(), Err(CryptoError::FeatureUnsupported));

    let mut no_address = a;
    no_address.auditor = vec![];
    assert_eq!(no_address.hash(), Err(CryptoError::FeatureUnsupported));
}

/// C4: operation codes are part of the interface; registering an auditor has its own.
#[test]
fn auditor_register_op_code() {
    assert_eq!(AttestOp::AuditorRegister as u8, 7);
    let c = Ctx::from_vector(&vector("context_hash/auditor_register"));
    let mut holder = c.clone();
    holder.op = AttestOp::Register;
    assert_ne!(c.hash().unwrap(), holder.hash().unwrap());
}
