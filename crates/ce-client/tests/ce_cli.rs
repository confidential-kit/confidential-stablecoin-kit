// SPDX-License-Identifier: Apache-2.0
//! CSK-006: the auditor requests of the `ce` tool, run as `packages/engine-testnet/run.ts` runs
//! it: one JSON request on stdin, one JSON answer on stdout, exit code 2 with `{"error"}` when
//! refused. DEMO-ONLY.
//!
//! Outputs are checked with the library, not with the tool itself. Keys are random and pass
//! through the pipe only (G-SECRETS). Bug classes: C10 (strict input), C13 (the tool computes
//! the hash it proves over).

// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};
use sik_ce_client::rng::fresh32;
use sik_ce_client::NativeBackend;
use sik_ce_crypto::backend::HashBackend;
use sik_ce_crypto::context::{context_hash, AttestOp, AttestationContext};
use sik_ce_crypto::encoding::G1Point;
use sik_ce_crypto::sigma::{
    verify_auditor_key_pok, verify_transfer_validity, AuditorKeyPokStatement, TransferContext,
    TransferValidityStatement,
};
use sik_ce_crypto::types::TransferCiphertexts;

// ---------------------------------------------------------------- running the tool

fn run(op: &str, request: &Value) -> (Option<i32>, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ce"))
        .arg(op)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(request.to_string().as_bytes()).unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let answer = serde_json::from_slice(&out.stdout).expect("one JSON answer on stdout");
    (out.status.code(), answer)
}

fn ce(op: &str, request: &Value) -> Value {
    let (code, answer) = run(op, request);
    assert_eq!(code, Some(0), "ce {op}: {answer}");
    answer
}

/// The tool refuses: exit code 2 and nothing but an error message.
fn assert_error(op: &str, request: &Value) {
    let (code, answer) = run(op, request);
    assert_eq!(code, Some(2), "ce {op}: {answer}");
    let fields = answer.as_object().unwrap();
    assert!(fields.len() == 1 && answer["error"].is_string(), "{answer}");
}

fn bytes(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().expect("hex string")).unwrap()
}

fn point(v: &Value) -> G1Point {
    G1Point::from_slice_wellformed(&bytes(v)).unwrap()
}

fn hash32(v: &Value) -> [u8; 32] {
    bytes(v).try_into().unwrap()
}

/// `request` with one more field, or with one replaced.
fn with(request: &Value, field: &str, value: Value) -> Value {
    let mut r = request.clone();
    r[field] = value;
    r
}

fn without(request: &Value, field: &str) -> Value {
    let mut r = request.clone();
    r.as_object_mut().unwrap().remove(field).unwrap();
    r
}

// ---------------------------------------------------------------- one payment

/// `XDR(ScVal::Address)` of a random account address.
fn address() -> Vec<u8> {
    [&[0, 0, 0, 0x12][..], &[0; 8], &fresh32()].concat()
}

struct Setup {
    contract: Vec<u8>,
    network: [u8; 32],
    from: Vec<u8>,
    to: Vec<u8>,
    auditor_address: Vec<u8>,
    sender: Value,
    receiver: Value,
    issuer: Value,
    auditor: Value,
}

impl Setup {
    fn new() -> Self {
        let keygen = |kind: &str| ce("keygen", &json!({ "kind": kind }));
        Setup {
            contract: address(),
            network: fresh32(),
            from: address(),
            to: address(),
            auditor_address: address(),
            sender: keygen("holder"),
            receiver: keygen("holder"),
            issuer: keygen("issuer"),
            auditor: keygen("auditor"),
        }
    }

    /// The `ctx` of an ordinary payment, with the fields run.ts sends.
    fn plain_ctx(&self) -> Value {
        json!({
            "contract": hex::encode(&self.contract), "network": hex::encode(self.network),
            "issuer_epoch": 1, "auditor_epoch": 0, "range_mode": 0,
            "from": hex::encode(&self.from), "to": hex::encode(&self.to),
            "from_version": 3, "valid_until": 1_000,
        })
    }

    fn audited_ctx(&self) -> Value {
        let c = with(&self.plain_ctx(), "auditor_epoch", json!(1));
        with(&c, "auditor", json!(hex::encode(&self.auditor_address)))
    }

    fn plain_transfer(&self, amount: u64) -> Value {
        json!({
            "sender_key": self.sender["public"], "receiver_key": self.receiver["public"],
            "issuer_key": self.issuer["public"], "amount": amount.to_string(),
            "ctx": self.plain_ctx(),
        })
    }

    fn audited_transfer(&self, amount: u64) -> Value {
        let t = with(&self.plain_transfer(amount), "ctx", self.audited_ctx());
        with(&t, "auditor_key", self.auditor["public"].clone())
    }

    /// The issuer's request for a payment that `ce transfer` answered with `made`.
    fn issuer_check(&self, transfer: &Value, made: &Value, balance: u64) -> Value {
        let mut r = json!({
            "issuer_secret": self.issuer["secret"],
            "sender_key": transfer["sender_key"], "receiver_key": transfer["receiver_key"],
            "ciphertexts": made["ciphertexts"], "proof": made["proof"],
            "sender_shadow_balance": balance.to_string(), "ctx": transfer["ctx"],
        });
        if let Some(k) = transfer.get("auditor_key") {
            r["auditor_key"] = k.clone();
        }
        r
    }

    /// SPEC.md 7 and 14.4, from the library.
    fn transfer_hash(&self, ciphertexts: &[u8], auditor: &[u8]) -> [u8; 32] {
        context_hash(
            &NativeBackend,
            &AttestationContext {
                contract: &self.contract,
                network_id: &self.network,
                op: AttestOp::Transfer,
                from: &self.from,
                to: &self.to,
                operator: &[],
                from_version: 3,
                issuer_epoch: 1,
                auditor_epoch: u32::from(!auditor.is_empty()),
                range_mode: 0,
                valid_until: 1_000,
                ct_hash: &NativeBackend.sha256(&[ciphertexts]).unwrap(),
                amount: 0,
                auditor,
            },
        )
        .expect("context hash")
    }

    /// Lengths, context hash and proof of a `ce transfer` answer.
    fn check_transfer_answer(&self, made: &Value, auditor: Option<&Value>) {
        let (ct, proof) = (bytes(&made["ciphertexts"]), bytes(&made["proof"]));
        let (address, lengths) = match auditor {
            Some(_) => (&self.auditor_address[..], (1_792, 2_304)),
            None => (&[][..], (1_280, 1_664)),
        };
        assert_eq!((ct.len(), proof.len()), lengths);
        let hash = self.transfer_hash(&ct, address);
        assert_eq!(hash32(&made["context_hash"]), hash);
        let auditor_key = auditor.map(point);
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &hash,
                sender_key: &point(&self.sender["public"]),
                receiver_key: &point(&self.receiver["public"]),
                issuer_key: &point(&self.issuer["public"]),
                auditor_key: auditor_key.as_ref(),
            },
            ciphertexts: &TransferCiphertexts::from_wire(&ct).unwrap(),
        };
        assert_eq!(
            verify_transfer_validity(&NativeBackend, &st, &proof),
            Ok(())
        );
    }
}

// ---------------------------------------------------------------- auditor keys

#[test]
fn keygen_makes_auditor_keys() {
    let request = json!({ "kind": "auditor" });
    let (a, b) = (ce("keygen", &request), ce("keygen", &request));
    assert_ne!(a, b);
    for k in [&a, &b] {
        assert_eq!(k.as_object().unwrap().len(), 2);
        let secret = sik_ce_crypto::encoding::Scalar::from_slice_canonical(&bytes(&k["secret"]));
        let key = sik_ce_client::keys::AuditorKey::from_secret(&secret.unwrap()).unwrap();
        assert_eq!(key.public(), point(&k["public"]));
    }
}

/// SPEC.md 14.2. The answer has the fields of the existing `register`: `key`, `context_hash`,
/// `pok`.
#[test]
fn auditor_register_proves_the_key_over_the_registration_hash() {
    let s = Setup::new();
    let ctx = json!({
        "contract": hex::encode(&s.contract), "network": hex::encode(s.network),
        "issuer_epoch": 0, "from": hex::encode(&s.auditor_address),
    });
    let request = json!({ "secret": s.auditor["secret"], "ctx": ctx });
    let answer = ce("auditor-register", &request);
    assert_eq!(answer.as_object().unwrap().len(), 3, "no other field");
    assert_eq!(answer["key"], s.auditor["public"]);
    let hash = context_hash(
        &NativeBackend,
        &AttestationContext {
            contract: &s.contract,
            network_id: &s.network,
            op: AttestOp::AuditorRegister,
            from: &s.auditor_address,
            to: &[],
            operator: &[],
            from_version: 0,
            issuer_epoch: 0,
            auditor_epoch: 0,
            range_mode: 0,
            valid_until: 0,
            ct_hash: &NativeBackend.sha256(&[&bytes(&answer["key"])]).unwrap(),
            amount: 0,
            auditor: &[],
        },
    )
    .unwrap();
    assert_eq!(hash32(&answer["context_hash"]), hash);
    let st = AuditorKeyPokStatement {
        context_hash: &hash,
        key: &point(&answer["key"]),
    };
    let pok = bytes(&answer["pok"]);
    assert_eq!(verify_auditor_key_pok(&NativeBackend, &st, &pok), Ok(()));

    assert_error(
        "auditor-register",
        &with(&request, "secret", json!("00".repeat(32))),
    );
    assert_error("auditor-register", &without(&request, "ctx"));
}

// ---------------------------------------------------------------- audited payments

#[test]
fn audited_transfer_and_decrypt() {
    let s = Setup::new();
    let stranger = ce("keygen", &json!({ "kind": "auditor" }));
    for amount in [0, 1, 300_123, u64::MAX] {
        let made = ce("transfer", &s.audited_transfer(amount));
        s.check_transfer_answer(&made, Some(&s.auditor["public"]));
        let request = json!({
            "secret": s.auditor["secret"], "ciphertexts": made["ciphertexts"],
        });
        assert_eq!(
            ce("auditor-decrypt", &request),
            json!({ "amount": amount.to_string() })
        );
        let other = with(&request, "secret", stranger["secret"].clone());
        assert_eq!(ce("auditor-decrypt", &other), json!({ "amount": null }));

        // Holders read audited payments with the existing request.
        let holder = json!({
            "secret": s.receiver["secret"], "ciphertexts": made["ciphertexts"],
            "side": "receiver",
        });
        assert_eq!(
            ce("holder-decrypt", &holder),
            json!({ "amount": amount.to_string() })
        );
    }
}

#[test]
fn auditor_decrypt_refuses_bad_input() {
    let s = Setup::new();
    let made = ce("transfer", &s.audited_transfer(5));
    let request = json!({
        "secret": s.auditor["secret"], "ciphertexts": made["ciphertexts"],
    });
    assert_eq!(ce("auditor-decrypt", &request), json!({ "amount": "5" }));
    let plain = ce("transfer", &s.plain_transfer(5));
    let hex_ct = made["ciphertexts"].as_str().unwrap();
    for bad in [
        plain["ciphertexts"].clone(),
        json!(hex_ct[..hex_ct.len() - 2]),
        json!(""),
    ] {
        assert_error("auditor-decrypt", &with(&request, "ciphertexts", bad));
    }
    for bad in ["00".repeat(32), "ff".repeat(32)] {
        assert_error("auditor-decrypt", &with(&request, "secret", json!(bad)));
    }
}

#[test]
fn issuer_check_with_an_auditor() {
    let s = Setup::new();
    let transfer = s.audited_transfer(70_000);
    let made = ce("transfer", &transfer);
    let request = s.issuer_check(&transfer, &made, 100_000);
    let good = ce("issuer-check", &request);
    assert_eq!(good["approve"], true, "{good}");
    assert_eq!(good["proof_ok"], true);
    assert_eq!(good["amount"], "70000");
    assert_eq!(good["context_hash"], made["context_hash"]);

    let refused = |request: &Value, proof_ok: bool| {
        let d = ce("issuer-check", request);
        assert_eq!(d["approve"], false, "{d}");
        assert_eq!(d["proof_ok"], proof_ok, "{d}");
    };
    // Another auditor's key, another auditor's address, and too little balance.
    let stranger = ce("keygen", &json!({ "kind": "auditor" }));
    refused(
        &with(&request, "auditor_key", stranger["public"].clone()),
        false,
    );
    let other = with(&s.audited_ctx(), "auditor", json!(hex::encode(address())));
    refused(&with(&request, "ctx", other), false);
    refused(&s.issuer_check(&transfer, &made, 69_999), true);
}

/// C10: the key and the address come together or not at all.
#[test]
fn auditor_key_and_address_must_come_together() {
    let s = Setup::new();
    let good = s.audited_transfer(5);
    let made = ce("transfer", &good);

    let key_only = with(&good, "ctx", s.plain_ctx());
    let address_only = without(&good, "auditor_key");
    let no_epoch = with(&good["ctx"], "auditor_epoch", json!(0));
    let epoch_only = with(&s.plain_ctx(), "auditor_epoch", json!(1));
    for bad in [
        &key_only,
        &address_only,
        &with(&good, "ctx", no_epoch),
        &with(&good, "ctx", epoch_only.clone()),
        &with(&s.plain_transfer(5), "ctx", epoch_only),
    ] {
        assert_error("transfer", bad);
    }
    // The issuer never approves such a request, by an error or by a refusal.
    for bad in [&key_only, &address_only] {
        let (code, answer) = run("issuer-check", &s.issuer_check(bad, &made, 100));
        let refused = match code {
            Some(0) => answer["approve"] == false,
            Some(2) => answer["error"].is_string(),
            _ => false,
        };
        assert!(refused, "{answer}");
    }
}

// ---------------------------------------------------------------- unchanged behaviour

/// Guard: requests as run.ts sends them today, with no auditor field at all.
#[test]
fn transfer_without_an_auditor_is_unchanged() {
    let s = Setup::new();
    let transfer = s.plain_transfer(300_123);
    let made = ce("transfer", &transfer);
    assert_eq!(made.as_object().unwrap().len(), 3);
    s.check_transfer_answer(&made, None);
    let d = ce("issuer-check", &s.issuer_check(&transfer, &made, 300_123));
    assert_eq!(d["approve"], true, "{d}");
    assert_eq!(d["context_hash"], made["context_hash"]);
}

/// `context-hash` agrees with the Python reference: without an auditor (the hash recorded on
/// testnet on 2026-11-08; `ctx` has no auditor field) and with one.
#[test]
fn context_hash_request_matches_the_reference() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/confidential-engine/testnet-run/run-2026-11-08.json"
    );
    let run: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../vectors/confidential-engine/context-hash-v1.json"
    );
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for id in ["v1_testnet_transfer", "transfer_account_auditor"] {
        let v = file["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == format!("context_hash/{id}"))
            .unwrap();
        let mut ctx = v["input"].clone();
        ctx["network"] = ctx["network_id"].clone();
        for unused in ["network_id", "op", "ct_hash"] {
            ctx = without(&ctx, unused);
        }
        if ctx["auditor"] == "" {
            ctx = without(&ctx, "auditor");
        }
        let request = json!({
            "op": "transfer", "ct": run["transfers"][0]["ciphertexts"], "ctx": ctx,
        });
        assert_eq!(ce("context-hash", &request), v["expected"], "{id}");
    }
}
