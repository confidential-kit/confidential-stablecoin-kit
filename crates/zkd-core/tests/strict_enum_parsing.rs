// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-1, review item A10 (`work/CSK-003/REVIEW-S8a.md`): `Verdict`, `Expectation`,
//! `RejectKind`, the circuit id, the proof flavour and the case kind parse from their JSON string
//! forms only, at the type boundary.
//!
//! serde's derived `Deserialize` for a unit variant also accepts the externally tagged form
//! `{"accept": null}`. The S8a step closed that hole for `ProverProfile` and `VerifierId`
//! (`tests/strict_id_parsing.rs`, locked); these tests ask the same of the remaining enums the
//! matrix carries. `crates/zkd-report/tests/matrix_strict_parsing.rs` checks the same values
//! through `zkd report`'s path.
//!
//! Written from CONTRACT.md (S8b-1 row: "parse from JSON strings only; `case` only as the string
//! `"positive"` or `{"negative": "<name>"}`; a test per type refuses the `{"x":null}` form"), SPEC
//! 3.3 and 3.4, and `schemas/zk-diff-harness/result-matrix.schema.json`, before any S8b-1 code. It
//! compiles at HEAD `f91116a` and fails at run time while the derived forms are in place.
//!
//! The domain is finite and covered whole: every string of the schema's `verdict`, cell
//! `expected`, `reject_kind`, `circuit_id` and `flavour` enums (read from the schema file, so the
//! list cannot drift from it), each against every non-string JSON shape (null, booleans, numbers
//! 0, 1 and `u64::MAX`, array, empty object, one-key objects with each value kind, a two-key
//! object), inside `Option<T>` too, plus near-miss strings.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C10 (strict parsing at every boundary): a non-canonical encoding (`{"accept":null}`) of a
//!   verdict, expectation, reject kind, circuit, flavour or case is accepted, so two different byte
//!   strings in `matrix.json` mean the same thing and a hand-edited file passes as a real one.
//! - C9 (spec tables are tested): the Rust enums' string forms drift from the schema's enums.
//!
//! Choice made here where the contract gives no wording, reported to the Lead: the case object's
//! mutation name must be non-empty (`{"negative": ""}` refused), because the schema's `case_kind`
//! has `minLength: 1`. It is a separate test so it can be judged on its own.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::{CaseKind, Expectation};
use sik_zkd_core::verifier::{RejectKind, Verdict};
use std::collections::BTreeSet;
use std::fmt::Debug;

const SCHEMA: &str = include_str!("../../../schemas/zk-diff-harness/result-matrix.schema.json");

fn schema() -> Value {
    serde_json::from_str(SCHEMA).expect("schema is JSON")
}

/// The string members of an `enum` node.
fn enum_strings(node: &Value, what: &str) -> Vec<String> {
    let e = node["enum"]
        .as_array()
        .unwrap_or_else(|| panic!("schema {what} has no enum: {node}"));
    let out: Vec<String> = e
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("schema {what} enum member {v} is not a string"))
                .to_string()
        })
        .collect();
    assert!(!out.is_empty(), "schema {what} enum is empty");
    out
}

fn one_key(key: &str, v: Value) -> Value {
    let mut m = Map::new();
    m.insert(key.to_string(), v);
    Value::Object(m)
}

/// Every non-string JSON shape that could carry `key` (same list as the locked
/// `tests/strict_id_parsing.rs`).
fn non_string_shapes(key: &str) -> Vec<Value> {
    let mut two = Map::new();
    two.insert(key.to_string(), Value::Null);
    two.insert("x".to_string(), Value::Null);
    vec![
        one_key(key, Value::Null),
        one_key(key, json!({})),
        one_key(key, json!([])),
        one_key(key, json!(key)),
        one_key(key, json!(0)),
        Value::Object(two),
        json!([key]),
        json!({}),
        Value::Null,
        json!(true),
        json!(false),
        json!(0),
        json!(1),
        json!(u64::MAX),
    ]
}

/// Near-miss strings; never `key` itself (`replace` is a no-op on a key with no `_`).
fn near_misses(key: &str) -> Vec<String> {
    let mut v = vec![
        key.to_ascii_uppercase(),
        format!(" {key}"),
        format!("{key} "),
        format!("{key}\n"),
        format!("{key}\0"),
        key[..key.len() - 1].to_string(),
        format!("{key}x"),
        key.replace('_', "-"),
        String::new(),
    ];
    v.retain(|s| s != key);
    v
}

/// For each string in `keys`: the string reads and writes back as itself; every non-string shape
/// is refused as `T`, and (except `null`) as `Option<T>`; near misses are refused. All failures
/// are collected, so the red run lists every hole, not the first.
fn check_string_only<T>(what: &str, keys: &[String]) -> Vec<String>
where
    T: DeserializeOwned + Serialize + Debug,
{
    let mut failures = Vec::new();
    for k in keys {
        match serde_json::from_value::<T>(json!(k)) {
            Ok(v) => {
                let back = serde_json::to_value(&v).expect("serialise");
                if back != json!(k) {
                    failures.push(format!("{what} {k:?} writes back as {back}"));
                }
            }
            Err(e) => failures.push(format!("{what} refused its own string {k:?}: {e}")),
        }
        for bad in non_string_shapes(k) {
            if let Ok(v) = serde_json::from_value::<T>(bad.clone()) {
                failures.push(format!("{what} accepted {bad} as {v:?}"));
            }
            // Same from text, as `zkd report` reads a file.
            if let Ok(v) = serde_json::from_str::<T>(&bad.to_string()) {
                failures.push(format!("{what} accepted text {bad} as {v:?}"));
            }
            if !bad.is_null()
                && let Ok(v) = serde_json::from_value::<Option<T>>(bad.clone())
            {
                failures.push(format!("Option<{what}> accepted {bad} as {v:?}"));
            }
        }
        for s in near_misses(k) {
            if let Ok(v) = serde_json::from_value::<T>(json!(s)) {
                failures.push(format!("{what} accepted near miss {s:?} as {v:?}"));
            }
        }
    }
    failures
}

fn assert_none(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} non-string forms accepted:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// A10, `Verdict` (C10, C9): `accept | reject | crash | unsupported` from strings only;
/// `{"accept":null}` and every other non-string shape refused.
#[test]
fn csk003_s8b1_a10_verdict_deserialises_from_a_json_string_only() {
    let s = schema();
    let keys = enum_strings(&s["$defs"]["verdict"], "verdict");
    assert_eq!(
        keys.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(["accept", "reject", "crash", "unsupported"]),
        "SPEC 3.3 verdict set vs schema"
    );
    assert_none(check_string_only::<Verdict>("Verdict", &keys));
}

/// A10, `Expectation` (C10, C9): `accept | reject | none` from strings only; `{"none":null}` and
/// every other non-string shape refused.
#[test]
fn csk003_s8b1_a10_expectation_deserialises_from_a_json_string_only() {
    let s = schema();
    let keys = enum_strings(
        &s["$defs"]["cell"]["properties"]["expected"],
        "cell.expected",
    );
    assert_eq!(
        keys.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(["accept", "reject", "none"]),
        "SPEC 3.3 expectation set vs schema"
    );
    assert_none(check_string_only::<Expectation>("Expectation", &keys));
}

/// A10, `RejectKind` (C10, C9): every schema reject kind from strings only; `{"other":null}` and
/// every other non-string shape refused.
#[test]
fn csk003_s8b1_a10_reject_kind_deserialises_from_a_json_string_only() {
    let s = schema();
    let keys = enum_strings(&s["$defs"]["reject_kind"], "reject_kind");
    assert_none(check_string_only::<RejectKind>("RejectKind", &keys));
}

/// A10, circuit id (C10, C9): the six circuits from strings only; `{"register":null}` and every
/// other non-string shape refused. The schema's set equals `CircuitId::ALL`'s string forms.
#[test]
fn csk003_s8b1_a10_circuit_id_deserialises_from_a_json_string_only() {
    let s = schema();
    let keys = enum_strings(&s["$defs"]["circuit_id"], "circuit_id");
    let code: BTreeSet<String> = CircuitId::ALL
        .iter()
        .map(|c| {
            serde_json::to_value(c)
                .unwrap()
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(
        keys.iter().cloned().collect::<BTreeSet<_>>(),
        code,
        "schema circuit_id vs CircuitId::ALL"
    );
    assert_none(check_string_only::<CircuitId>("CircuitId", &keys));
}

/// A10, proof flavour (C10, C9): both flavours from strings only; `{"ultra_keccak_zk":null}` and
/// every other non-string shape refused. The schema's set equals `ProofFlavour::ALL`'s forms.
#[test]
fn csk003_s8b1_a10_proof_flavour_deserialises_from_a_json_string_only() {
    let s = schema();
    let keys = enum_strings(&s["$defs"]["flavour"], "flavour");
    let code: BTreeSet<String> = ProofFlavour::ALL
        .iter()
        .map(|f| {
            serde_json::to_value(f)
                .unwrap()
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(
        keys.iter().cloned().collect::<BTreeSet<_>>(),
        code,
        "schema flavour vs ProofFlavour::ALL"
    );
    assert_none(check_string_only::<ProofFlavour>("ProofFlavour", &keys));
}

/// A10, case kind (C10): only the string `"positive"` or the object `{"negative": "<name>"}`.
/// Refused: `{"positive":null}` (the derived unit-variant form) and every other shape below.
#[test]
fn csk003_s8b1_a10_case_is_positive_string_or_negative_object_only() {
    // Controls: both legal forms read and write back unchanged.
    for good in [json!("positive"), json!({"negative": "drop_public_input"})] {
        let c: CaseKind = serde_json::from_value(good.clone())
            .unwrap_or_else(|e| panic!("CaseKind refused legal {good}: {e}"));
        assert_eq!(serde_json::to_value(&c).unwrap(), good, "{good} round trip");
    }
    assert_eq!(
        serde_json::from_value::<CaseKind>(json!("positive")).unwrap(),
        CaseKind::Positive
    );

    let mut bad: Vec<Value> = Vec::new();
    // The unit variant in object form, with each value kind.
    for v in [
        Value::Null,
        json!({}),
        json!([]),
        json!("x"),
        json!(0),
        json!(true),
    ] {
        bad.push(one_key("positive", v));
    }
    // The newtype variant with a non-string payload, or as a bare string.
    for v in [
        Value::Null,
        json!(0),
        json!(true),
        json!([]),
        json!(["drop_public_input"]),
        json!({}),
        json!({"drop_public_input": null}),
    ] {
        bad.push(one_key("negative", v));
    }
    bad.push(json!("negative"));
    // Extra or doubled keys.
    bad.push(json!({"negative": "drop_public_input", "x": null}));
    bad.push(json!({"negative": "drop_public_input", "positive": null}));
    // Near-miss tags.
    for tag in [
        "Negative",
        "NEGATIVE",
        " negative",
        "negative ",
        "negativ",
        "neg",
    ] {
        bad.push(one_key(tag, json!("drop_public_input")));
    }
    for s in [
        "Positive",
        "POSITIVE",
        " positive",
        "positive ",
        "positive\n",
        "positiv",
        "",
    ] {
        bad.push(json!(s));
    }
    // Other shapes.
    bad.extend([
        json!(["negative", "drop_public_input"]),
        json!(["positive"]),
        json!({}),
        Value::Null,
        json!(true),
        json!(0),
        json!(u64::MAX),
    ]);

    let mut failures = Vec::new();
    for b in &bad {
        if let Ok(c) = serde_json::from_value::<CaseKind>(b.clone()) {
            failures.push(format!("CaseKind accepted {b} as {c:?}"));
        }
        if let Ok(c) = serde_json::from_str::<CaseKind>(&b.to_string()) {
            failures.push(format!("CaseKind accepted text {b} as {c:?}"));
        }
    }
    assert_none(failures);
}

/// Schema `case_kind` (`negative` has `minLength: 1`), C10: a negative case with an empty
/// mutation name is refused; a one-character name is the lower bound and reads.
#[test]
fn csk003_s8b1_a10_case_negative_name_must_be_non_empty() {
    let one: CaseKind = serde_json::from_value(json!({"negative": "a"}))
        .expect("control: a one-character mutation name reads");
    assert_eq!(one, CaseKind::Negative("a".into()));
    let b = json!({"negative": ""});
    assert!(
        serde_json::from_value::<CaseKind>(b.clone()).is_err(),
        "CaseKind accepted {b} (schema case_kind: negative minLength 1)"
    );
    assert!(
        serde_json::from_str::<CaseKind>(&b.to_string()).is_err(),
        "CaseKind accepted text {b}"
    );
}
