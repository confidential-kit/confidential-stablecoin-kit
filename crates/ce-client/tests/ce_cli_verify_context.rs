// SPDX-License-Identifier: Apache-2.0
//! CSK-006, spec review: `ce verify` does not report on a payment whose `ctx` is not the one
//! behind `context_hash`, and never says ok when an auditor key and an auditor copy do not come
//! together. DEMO-ONLY. Keys are random and pass through the pipe only (G-SECRETS).
//! Bug classes: C10 (strict input), C13 (recompute the hash, do not trust it).

// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};
use sik_ce_client::rng::fresh32;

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

/// Exit code 2 and only an error message: no `ok` field at all.
fn assert_error(request: &Value, what: &str) {
    let (code, answer) = run("verify", request);
    assert_eq!(code, Some(2), "{what}: {answer}");
    let fields = answer.as_object().unwrap();
    assert!(
        fields.len() == 1 && answer["error"].is_string(),
        "{what}: {answer}"
    );
}

fn assert_ok(request: &Value) {
    assert_eq!(ce("verify", request), json!({ "ok": true, "error": null }));
}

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

/// `XDR(ScVal::Address)` of a random account address.
fn address() -> String {
    hex::encode([&[0, 0, 0, 0x12][..], &[0; 8], &fresh32()].concat())
}

fn auditor_public_key() -> Value {
    ce("keygen", &json!({ "kind": "auditor" }))["public"].clone()
}

/// The `verify` request, `ctx` included, of a payment made by `ce transfer`.
fn verify_request(with_auditor: bool) -> Value {
    let key = |kind: &str| ce("keygen", &json!({ "kind": kind }))["public"].clone();
    let mut request = json!({
        "sender_key": key("holder"), "receiver_key": key("holder"), "issuer_key": key("issuer"),
        "ctx": {
            "contract": address(), "network": hex::encode(fresh32()), "issuer_epoch": 1,
            "auditor_epoch": 0, "range_mode": 0, "from": address(), "to": address(),
            "from_version": 1, "valid_until": 1_000,
        },
    });
    if with_auditor {
        request["auditor_key"] = auditor_public_key();
        request["ctx"]["auditor"] = json!(address());
        request["ctx"]["auditor_epoch"] = json!(1);
    }
    let made = ce("transfer", &with(&request, "amount", json!("5")));
    for field in ["ciphertexts", "proof", "context_hash"] {
        request[field] = made[field].clone();
    }
    request
}

#[test]
fn ctx_must_hash_to_the_context_hash() {
    for with_auditor in [false, true] {
        let request = verify_request(with_auditor);
        assert_ok(&request);
        let mut changes = vec![
            ("valid_until", json!(1_001)),
            ("from_version", json!(2)),
            ("issuer_epoch", json!(2)),
            ("from", json!(address())),
            ("to", json!(address())),
            ("contract", json!(address())),
            ("network", json!(hex::encode(fresh32()))),
        ];
        if with_auditor {
            changes.push(("auditor", json!(address())));
        }
        for (field, value) in changes {
            let ctx = with(&request["ctx"], field, value);
            assert_error(&with(&request, "ctx", ctx), field);
        }
        let other = with(&request, "context_hash", json!(hex::encode(fresh32())));
        assert_error(&other, "context_hash");
        // Ciphertexts of another payment do not belong to this hash either.
        let swapped = verify_request(with_auditor)["ciphertexts"].clone();
        assert_error(&with(&request, "ciphertexts", swapped), "ciphertexts");
    }
}

/// Without `ctx` the verifier itself refuses; with `ctx` the request is an error.
#[test]
fn auditor_key_and_copy_must_come_together() {
    let (audited, plain) = (verify_request(true), verify_request(false));
    assert_ok(&audited);
    assert_ok(&without(&audited, "ctx"));
    assert_ok(&plain);
    assert_ok(&without(&plain, "ctx"));

    let key_only = with(&plain, "auditor_key", auditor_public_key());
    let copy_only = without(&audited, "auditor_key");
    for (request, what) in [(key_only, "key only"), (copy_only, "copy only")] {
        assert_error(&request, what);
        assert_eq!(
            ce("verify", &without(&request, "ctx")),
            json!({ "ok": false, "error": "FeatureUnsupported" }),
            "{what}"
        );
    }
}
