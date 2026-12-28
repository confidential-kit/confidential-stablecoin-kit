// SPDX-License-Identifier: Apache-2.0
//! CSK-006, security review N1 and N2: `ce verify` uses the auditor key it is given, and
//! `ce issuer-check` says which auditor and key it checked and accepts only the auditor epoch of
//! SPEC.md 14.3. DEMO-ONLY. Keys are random and pass through the pipe only (G-SECRETS).
//! Bug classes: C1 (an input that is ignored), C10 (strict input).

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

fn with(request: &Value, field: &str, value: Value) -> Value {
    let mut r = request.clone();
    r[field] = value;
    r
}

/// `XDR(ScVal::Address)` of a random account address.
fn address() -> String {
    hex::encode([&[0, 0, 0, 0x12][..], &[0; 8], &fresh32()].concat())
}

fn auditor_public_key() -> Value {
    ce("keygen", &json!({ "kind": "auditor" }))["public"].clone()
}

/// The same proof with its last bit changed.
fn tampered(proof: &Value) -> Value {
    let mut b = hex::decode(proof.as_str().unwrap()).unwrap();
    *b.last_mut().unwrap() ^= 1;
    json!(hex::encode(b))
}

/// A payment made by `ce transfer`, as requests for `verify` and `issuer-check`.
struct Requests {
    verify: Value,
    issuer_check: Value,
}

fn payment(with_auditor: bool) -> Requests {
    let keygen = |kind: &str| ce("keygen", &json!({ "kind": kind }));
    let issuer = keygen("issuer");
    let mut ctx = json!({
        "contract": address(), "network": hex::encode(fresh32()), "issuer_epoch": 1,
        "auditor_epoch": 0, "range_mode": 0, "from": address(), "to": address(),
        "from_version": 1, "valid_until": 1_000,
    });
    let mut keys = json!({
        "sender_key": keygen("holder")["public"], "receiver_key": keygen("holder")["public"],
    });
    if with_auditor {
        ctx["auditor"] = json!(address());
        ctx["auditor_epoch"] = json!(1);
        keys["auditor_key"] = auditor_public_key();
    }
    let transfer = with(&keys, "issuer_key", issuer["public"].clone());
    let transfer = with(&transfer, "amount", json!("5"));
    let made = ce("transfer", &with(&transfer, "ctx", ctx.clone()));

    let mut shown = keys;
    shown["ciphertexts"] = made["ciphertexts"].clone();
    shown["proof"] = made["proof"].clone();
    let mut verify = with(&shown, "issuer_key", issuer["public"].clone());
    verify["context_hash"] = made["context_hash"].clone();
    if with_auditor {
        verify["ctx"] = ctx.clone();
    }
    let mut issuer_check = with(&shown, "ctx", ctx);
    issuer_check["issuer_secret"] = issuer["secret"].clone();
    issuer_check["sender_shadow_balance"] = json!("100");
    Requests {
        verify,
        issuer_check,
    }
}

/// N1.
#[test]
fn verify_uses_the_auditor_key() {
    let request = payment(true).verify;
    assert_eq!(ce("verify", &request), json!({ "ok": true, "error": null }));
    for bad in [
        with(&request, "proof", tampered(&request["proof"])),
        with(&request, "auditor_key", auditor_public_key()),
    ] {
        assert_eq!(
            ce("verify", &bad),
            json!({ "ok": false, "error": "ProofInvalid" })
        );
    }
}

/// Guard: a request without auditor fields, and without `ctx`, as before.
#[test]
fn verify_without_an_auditor_is_unchanged() {
    let request = payment(false).verify;
    assert!(request.get("ctx").is_none());
    assert_eq!(ce("verify", &request), json!({ "ok": true, "error": null }));
    assert_eq!(
        ce(
            "verify",
            &with(&request, "proof", tampered(&request["proof"]))
        ),
        json!({ "ok": false, "error": "ProofInvalid" })
    );
}

/// N2: SPEC.md 14.3 allows epoch 1 only when an auditor is named.
#[test]
fn issuer_check_refuses_other_auditor_epochs() {
    let request = payment(true).issuer_check;
    assert_eq!(ce("issuer-check", &request)["approve"], true);
    for epoch in [0, 2, u32::MAX] {
        let ctx = with(&request["ctx"], "auditor_epoch", json!(epoch));
        let (code, answer) = run("issuer-check", &with(&request, "ctx", ctx));
        assert_eq!(code, Some(2), "epoch {epoch}: {answer}");
        assert!(answer["error"].is_string(), "{answer}");
    }
}

/// N2: the person who signs sees whom the payment names and which key was checked.
#[test]
fn issuer_check_names_the_auditor_it_checked() {
    let audited = payment(true).issuer_check;
    let other_key = with(&audited, "auditor_key", auditor_public_key());
    for (request, approve) in [(&audited, true), (&other_key, false)] {
        let d = ce("issuer-check", request);
        assert_eq!(d["approve"], approve, "{d}");
        assert_eq!(d.get("auditor"), request["ctx"].get("auditor"), "{d}");
        assert_eq!(d.get("auditor_key"), request.get("auditor_key"), "{d}");
    }
    let d = ce("issuer-check", &payment(false).issuer_check);
    assert_eq!(d["approve"], true, "{d}");
    assert_eq!(d.get("auditor"), Some(&Value::Null), "{d}");
    assert_eq!(d.get("auditor_key"), Some(&Value::Null), "{d}");
}
