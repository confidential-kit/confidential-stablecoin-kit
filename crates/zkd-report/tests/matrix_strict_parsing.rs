// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-1: strict parsing of the result matrix on `zkd report`'s path (C10). Review
//! items A10, B4, B6 (`work/CSK-003/REVIEW-S8a.md`) and C4 (`work/CSK-003/REVIEW-claims.md`).
//!
//! Written from CONTRACT.md (S8b-1 row, "From the S8a reviews", 2026-12-07 re-approval), SPEC 2.4,
//! 3.3, 3.4 (including the "Unknown keys" paragraph) and
//! `schemas/zk-diff-harness/result-matrix.schema.json`, before any S8b-1 code. Same public API and
//! the same "refused" rule as the locked `tests/matrix_v3.rs` and `tests/matrix_v3_refusals.rs`
//! (helpers copied, not shared): a document is refused when `serde_json::from_str::<ResultMatrix>`
//! fails, or when both `to_markdown` and `to_json` return an error; one renderer failing alone is a
//! half report and fails here. Every refusal test first checks that its unmodified documents
//! render, so a reader that refuses everything cannot pass. Compiles at HEAD `f91116a`; fails at
//! run time where the tree is lax.
//!
//! - A10 (C10): every enum-valued field of a cell, witness-hiding row and regression row given in
//!   the one-key object form `{"<valid value>": null}` (or `[value]`) is refused, in `/3` and `/2`.
//! - B4 (C10, C9): one extra key on the document, a `verifiers[]` record, a `cells[]` cell, a cell's
//!   `{"negative": ..}` case object, or a `witness_hiding[]` row is refused, in `/3` and `/2`
//!   (SPEC 3.4 "Unknown keys"; schema `additionalProperties: false`). Regression rows are covered
//!   by the locked `tests/matrix_v3_guards.rs` (B1) and are not repeated.
//! - C4 (C15, C10): a `/2` document with an explicit `"prover_profile": null` or
//!   `"regressions": null` is refused (absent is the only `/2` form); same check on the historical
//!   file. A `/3` document with either set to `null` stays refused.
//! - B6 (C10, C9, C7): a regression row whose `artefact_id` is empty, whose `artefact_sha256` is
//!   not 64 lower-case hex (`^[0-9a-f]{64}$`), or whose `source_rev` is not 40 lower-case hex
//!   (`^[0-9a-f]{40}$`) is refused (the schema's exact patterns). Lengths 0, 1, n-1, n+1, 2n and
//!   the other field's length, upper case, non-hex ASCII, whitespace, NUL, a `0x` prefix, and
//!   non-ASCII strings whose UTF-8 byte length equals n are all tried.
//! - Control for AC9: the committed historical `/2` file still renders with every object strict.
//!
//! Valid documents here are built to also pass the S8b-2 report rules (SPEC 2.4 "Pinned combined
//! value", 3.3 regression table, 5a publication rule), so that S8b-2 does not turn these controls
//! red: rows use the pinned artefact id, the pinned `source_rev` from
//! `pins/zk-diff-harness/forgeries.json`, the SPEC 3.3 expectations, and the pinned combined
//! `artefact_sha256` read at run time from the SPEC 2.4 paragraph. That hash is not written in
//! this file (AC8 limits where it may appear in the tracked tree). No forgery bytes are read or
//! produced here (C18).

use serde_json::{Map, Value, json};
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::{to_json, to_markdown};
use std::path::{Path, PathBuf};

const V2: &str = "zkd-result-matrix/2";
const V3: &str = "zkd-result-matrix/3";
const ARTEFACT_ID: &str = "pr38_libra_forged";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
const FIXED: &str = "nethermind_pr38";
/// sha256 of the 2026-11-08 run's `matrix.json` (AC12; same value as the locked tests).
const V2_MATRIX_SHA256: &str = "efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127";

const SPEC: &str = include_str!("../../../docs/zk-diff-harness/SPEC.md");
const FORGERIES_JSON: &str = include_str!("../../../pins/zk-diff-harness/forgeries.json");

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn is_lower_hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// SPEC 2.4 "Pinned combined value", the `**Value.**` bullet for `pr38_libra_forged`.
fn pinned_combined_sha256() -> String {
    let marker = format!("**Value.** `{ARTEFACT_ID}`: `");
    let line = SPEC
        .lines()
        .find(|l| l.contains(&marker))
        .unwrap_or_else(|| panic!("SPEC 2.4 has no line with {marker:?}"));
    let rest = &line[line.find(&marker).unwrap() + marker.len()..];
    let v = &rest[..rest.find('`').expect("closing backtick")];
    assert!(is_lower_hex(v, 64), "SPEC 2.4 pinned value is not 64 hex");
    v.to_string()
}

/// `forgeries.json`: the pinned `rev` of `pr38_libra_forged`.
fn pinned_source_rev() -> String {
    let f: Value = serde_json::from_str(FORGERIES_JSON).expect("forgeries.json");
    let a = f["artefacts"]
        .as_array()
        .expect("artefacts[]")
        .iter()
        .find(|a| a["id"] == json!(ARTEFACT_ID))
        .expect("pr38_libra_forged pinned");
    let rev = a["rev"].as_str().expect("rev").to_string();
    assert!(is_lower_hex(&rev, 40), "pinned rev is not 40 hex");
    rev
}

/// A regression row as SPEC 3.3 expects it for `verifier` (vulnerable accepts, fixed rejects).
fn row(verifier: &str) -> Value {
    let (expected, verdict, kind) = if verifier == VULNERABLE {
        ("accept", "accept", Value::Null)
    } else {
        ("reject", "reject", json!("invalid_input"))
    };
    json!({
        "verifier": verifier,
        "artefact_id": ARTEFACT_ID,
        "artefact_sha256": pinned_combined_sha256(),
        "source_rev": pinned_source_rev(),
        "expected": expected,
        "verdict": verdict,
        "reject_kind": kind,
        "detail": "synthetic",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// A valid `/3` matrix: one positive and one negative cell (so every enum field and the case
/// object appear), one witness-hiding row, both published regression rows.
fn v3_doc() -> Value {
    json!({
        "schema": V3,
        "generated_on": "2026-12-07",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": "nargo 1.0.0-beta.11, bb 0.87.0",
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": "oz",
        "verifiers": [{
            "verifier": FIXED,
            "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
            "rev": pinned_source_rev(),
            "licence": "MIT",
            "audit_status": "synthetic",
        }],
        "cells": [
            {
                "verifier": FIXED,
                "circuit": "register",
                "proof_flavour": "ultra_keccak",
                "case": "positive",
                "required_flavour": null,
                "input_sha256": "",
                "oracle_verdict": "accept",
                "expected": "accept",
                "verdict": "accept",
                "reject_kind": null,
                "detail": "",
                "cpu_instructions": 131_000_000u64,
                "memory_bytes": 5_300_000u64,
            },
            {
                "verifier": FIXED,
                "circuit": "withdraw",
                "proof_flavour": "ultra_keccak",
                "case": {"negative": "drop_public_input"},
                "required_flavour": "ultra_keccak",
                "input_sha256": "",
                "oracle_verdict": "reject",
                "expected": "reject",
                "verdict": "reject",
                "reject_kind": "invalid_input",
                "detail": "synthetic",
                "cpu_instructions": 1,
                "memory_bytes": 0,
            }
        ],
        "witness_hiding": [{
            "circuit": "register",
            "flavour": "ultra_keccak_zk",
            "proofs": 5,
            "distinct": 5,
            "mean_word_difference": 0.5,
            "matches_expectation": true,
        }],
        "regressions": [row(VULNERABLE), row(FIXED)],
    })
}

/// A valid `/2` matrix: the `/3` document without its `/3` additions (SPEC 3.4).
fn v2_doc() -> Value {
    let mut d = v3_doc();
    let o = d.as_object_mut().unwrap();
    o.remove("prover_profile");
    o.remove("regressions");
    o.insert("schema".into(), json!(V2));
    d
}

fn sha256_file(p: &Path) -> String {
    let out = std::process::Command::new("sha256sum")
        .arg(p)
        .output()
        .expect("run sha256sum (coreutils)");
    assert!(out.status.success(), "sha256sum {}", p.display());
    String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

/// The historical 2026-11-08 `/2` `matrix.json`, found by its sha256 (as in the locked tests;
/// `latest/` today, AC12 may rename the directory).
fn historical_v2() -> Value {
    let reports = kit_root().join("reports/zk-diff-harness");
    let mut found = Vec::new();
    for e in std::fs::read_dir(&reports).expect("reports/zk-diff-harness") {
        let m = e.unwrap().path().join("matrix.json");
        if m.is_file() && sha256_file(&m) == V2_MATRIX_SHA256 {
            found.push(m);
        }
    }
    assert_eq!(found.len(), 1, "the 2026-11-08 /2 matrix.json: {found:?}");
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(&found[0]).unwrap()).expect("JSON");
    assert_eq!(
        v["schema"],
        json!(V2),
        "precondition: historical file is /2"
    );
    v
}

enum Outcome {
    Refused,
    Rendered,
    Half(String),
}

/// `zkd report`'s path: read with serde, then render Markdown and JSON.
fn outcome(doc: &Value) -> Outcome {
    let Ok(m) = serde_json::from_str::<ResultMatrix>(&doc.to_string()) else {
        return Outcome::Refused;
    };
    match (to_markdown(&m), to_json(&m)) {
        (Ok(_), Ok(_)) => Outcome::Rendered,
        (Err(_), Err(_)) => Outcome::Refused,
        (md, js) => Outcome::Half(format!(
            "to_markdown ok: {}, to_json ok: {}",
            md.is_ok(),
            js.is_ok()
        )),
    }
}

fn assert_renders(doc: &Value, why: &str) {
    match outcome(doc) {
        Outcome::Rendered => {}
        Outcome::Refused => panic!("{why}: refused, but it is a valid matrix"),
        Outcome::Half(h) => panic!("{why}: half report ({h})"),
    }
}

/// Collects a failure unless `doc` is refused.
fn expect_refused(doc: &Value, why: String, failures: &mut Vec<String>) {
    match outcome(doc) {
        Outcome::Refused => {}
        Outcome::Rendered => failures.push(format!("{why}: not refused")),
        Outcome::Half(h) => failures.push(format!("{why}: half report ({h})")),
    }
}

fn report(failures: Vec<String>, tried: usize) {
    assert!(
        failures.is_empty(),
        "{} of {tried} documents not refused:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn controls() {
    assert_renders(&v3_doc(), "control: valid /3");
    assert_renders(&v2_doc(), "control: valid /2");
}

fn bases() -> [(&'static str, Value); 2] {
    [("/3", v3_doc()), ("/2", v2_doc())]
}

// ---------------------------------------------------------------------------------------------
// A10
// ---------------------------------------------------------------------------------------------

/// Enum-valued string fields: (array, index, field). Each holds a string in both base documents.
const ENUM_SITES: [(&str, usize, &str); 13] = [
    ("cells", 0, "circuit"),
    ("cells", 0, "proof_flavour"),
    ("cells", 0, "oracle_verdict"),
    ("cells", 0, "expected"),
    ("cells", 0, "verdict"),
    ("cells", 1, "required_flavour"),
    ("cells", 1, "oracle_verdict"),
    ("cells", 1, "expected"),
    ("cells", 1, "verdict"),
    ("cells", 1, "reject_kind"),
    ("cells", 0, "case"),
    ("witness_hiding", 0, "circuit"),
    ("witness_hiding", 0, "flavour"),
];
/// The same for regression rows (`/3` only).
const ROW_SITES: [(usize, &str); 5] = [
    (0, "expected"),
    (0, "verdict"),
    (1, "expected"),
    (1, "verdict"),
    (1, "reject_kind"),
];

fn one_key(key: &str, v: Value) -> Value {
    let mut m = Map::new();
    m.insert(key.to_string(), v);
    Value::Object(m)
}

/// Review A10 (C10): every enum-valued field of a cell, witness-hiding row and regression row,
/// given as `{"<its own valid value>": null}` (the derived unit-variant form) or as
/// `["<value>"]`, is refused in `/3` and `/2`; `case` given as `{"positive": null}` is refused.
#[test]
fn csk003_s8b1_a10_matrix_enum_fields_refuse_the_one_key_object_form() {
    controls();
    let mut failures = Vec::new();
    let mut tried = 0;
    for (name, base) in bases() {
        let mut sites: Vec<(String, usize, String)> = ENUM_SITES
            .iter()
            .map(|(a, i, f)| (a.to_string(), *i, f.to_string()))
            .collect();
        if name == "/3" {
            sites.extend(
                ROW_SITES
                    .iter()
                    .map(|(i, f)| ("regressions".to_string(), *i, f.to_string())),
            );
        }
        for (arr, i, field) in sites {
            let v = base[&arr][i][&field]
                .as_str()
                .unwrap_or_else(|| panic!("setup: {name} {arr}[{i}].{field} is not a string"))
                .to_string();
            for bad in [
                one_key(&v, Value::Null),
                one_key(&v, json!({})),
                json!([v.clone()]),
            ] {
                let mut d = base.clone();
                d[&arr][i][&field] = bad.clone();
                tried += 1;
                expect_refused(
                    &d,
                    format!("{name} {arr}[{i}].{field} = {bad}"),
                    &mut failures,
                );
            }
        }
    }
    report(failures, tried);
}

/// Review A10 (C10): `case` is the string `"positive"` or `{"negative": "<name>"}` only. On a
/// cell, in `/3` and `/2`: `{"positive":null}`, a bare `"negative"`, a non-string or empty
/// mutation name, near-miss tags, and other shapes are refused.
#[test]
fn csk003_s8b1_a10_matrix_case_only_positive_or_negative_object() {
    controls();
    let bad = [
        json!({"positive": null}),
        json!({"positive": {}}),
        json!({"positive": "x"}),
        json!("negative"),
        json!({"negative": null}),
        json!({"negative": 0}),
        json!({"negative": ["drop_public_input"]}),
        json!({"negative": {}}),
        json!({"negative": ""}),
        json!({"Negative": "drop_public_input"}),
        json!({"negative ": "drop_public_input"}),
        json!("Positive"),
        json!("positive "),
        json!(["negative", "drop_public_input"]),
        json!({}),
        Value::Null,
        json!(0),
    ];
    let mut failures = Vec::new();
    let mut tried = 0;
    for (name, base) in bases() {
        for i in [0, 1] {
            for b in &bad {
                let mut d = base.clone();
                d["cells"][i]["case"] = b.clone();
                tried += 1;
                expect_refused(&d, format!("{name} cells[{i}].case = {b}"), &mut failures);
            }
        }
    }
    report(failures, tried);
}

// ---------------------------------------------------------------------------------------------
// B4
// ---------------------------------------------------------------------------------------------

/// Extra keys tried on every object: neutral names, the empty key, a case variant and a
/// whitespace variant of a real key, and a key that belongs to another matrix object.
fn extra_keys(real: &str, foreign: &[&str]) -> Vec<String> {
    let mut k: Vec<String> = vec![
        "x".into(),
        String::new(),
        "extra_field".into(),
        real.to_ascii_uppercase(),
        format!("{real} "),
        format!("{real}_"),
    ];
    k.extend(foreign.iter().map(|s| s.to_string()));
    k
}

const EXTRA_VALUES: [&str; 3] = ["null", "\"x\"", "{}"];

/// Adds each extra key (with each value) to the object at `path` in each base, expecting refusal.
fn refuse_extra_keys(
    path: &[&str],
    real: &str,
    foreign: &[&str],
    label: &str,
) -> (Vec<String>, usize) {
    let mut failures = Vec::new();
    let mut tried = 0;
    for (name, base) in bases() {
        for key in extra_keys(real, foreign) {
            for raw in EXTRA_VALUES {
                let val: Value = serde_json::from_str(raw).unwrap();
                let mut d = base.clone();
                let mut node = &mut d;
                for p in path {
                    node = match p.parse::<usize>() {
                        Ok(i) => &mut node[i],
                        Err(_) => &mut node[*p],
                    };
                }
                let obj = node
                    .as_object_mut()
                    .unwrap_or_else(|| panic!("setup: {label} is not an object"));
                assert!(
                    !obj.contains_key(&key),
                    "setup: {label} already has {key:?}"
                );
                obj.insert(key.clone(), val);
                tried += 1;
                expect_refused(
                    &d,
                    format!("{name} {label} + {key:?}: {raw}"),
                    &mut failures,
                );
            }
        }
    }
    (failures, tried)
}

/// Review B4, SPEC 3.4 "Unknown keys" (C10, C9 schema `additionalProperties: false`): an extra
/// key on the document is refused, in `/3` and `/2`.
#[test]
fn csk003_s8b1_b4_document_with_an_unknown_key_is_refused() {
    controls();
    let (f, n) = refuse_extra_keys(
        &[],
        "schema",
        &["$schema", "verdict", "artefact_id", "matrix", "witness"],
        "document",
    );
    report(f, n);
}

/// Review B4 (C10, C9): an extra key on a `verifiers[]` record is refused, in `/3` and `/2`.
#[test]
fn csk003_s8b1_b4_verifier_record_with_an_unknown_key_is_refused() {
    controls();
    let (f, n) = refuse_extra_keys(
        &["verifiers", "0"],
        "rev",
        &[
            "soroban_sdk_major",
            "crate_path",
            "verdict",
            "prover_profile",
        ],
        "verifiers[0]",
    );
    report(f, n);
}

/// Review B4 (C10, C9): an extra key on a `cells[]` cell is refused, in `/3` and `/2`; tried on a
/// positive and a negative cell.
#[test]
fn csk003_s8b1_b4_cell_with_an_unknown_key_is_refused() {
    controls();
    let mut failures = Vec::new();
    let mut tried = 0;
    for i in ["0", "1"] {
        let (f, n) = refuse_extra_keys(
            &["cells", i],
            "verdict",
            &[
                "artefact_sha256",
                "artefact_id",
                "prover_profile",
                "uninformative",
            ],
            &format!("cells[{i}]"),
        );
        failures.extend(f);
        tried += n;
    }
    report(failures, tried);
}

/// Review B4 (C10, C9; schema `case_kind` object `additionalProperties: false`): an extra key on a
/// cell's `{"negative": ..}` case object is refused, in `/3` and `/2`.
#[test]
fn csk003_s8b1_b4_case_object_with_an_unknown_key_is_refused() {
    controls();
    let (f, n) = refuse_extra_keys(
        &["cells", "1", "case"],
        "negative",
        &["positive", "name", "mutation"],
        "cells[1].case",
    );
    report(f, n);
}

/// Review B4 (C10, C9): an extra key on a `witness_hiding[]` row is refused, in `/3` and `/2`.
#[test]
fn csk003_s8b1_b4_witness_hiding_row_with_an_unknown_key_is_refused() {
    controls();
    let (f, n) = refuse_extra_keys(
        &["witness_hiding", "0"],
        "distinct",
        &["zero_knowledge", "verdict", "proof_flavour"],
        "witness_hiding[0]",
    );
    report(f, n);
}

/// AC9 control under B4 and C4 (C15): the committed historical `/2` file (2026-11-08) still
/// renders, unchanged on disk, with every matrix object strict. It defines no key its objects do
/// not define, and carries no `prover_profile` or `regressions` key at all.
#[test]
fn csk003_s8b1_control_historical_v2_file_still_renders_under_strict_parsing() {
    let h = historical_v2();
    let o = h.as_object().unwrap();
    assert!(
        !o.contains_key("prover_profile") && !o.contains_key("regressions"),
        "precondition: the historical file has no /3 keys"
    );
    assert_renders(&h, "historical /2 file");
}

// ---------------------------------------------------------------------------------------------
// C4
// ---------------------------------------------------------------------------------------------

/// Review C4 (C15 versioned formats, C10): a `/2` document with an explicit `null` for
/// `prover_profile`, for `regressions`, or for both is refused; the synthetic `/2` and the
/// historical file alike. Absent is the only `/2` form.
#[test]
fn csk003_s8b1_c4_v2_with_explicit_null_profile_or_regressions_is_refused() {
    controls();
    let mut failures = Vec::new();
    let mut tried = 0;
    for (name, base) in [
        ("synthetic /2", v2_doc()),
        ("historical /2", historical_v2()),
    ] {
        assert_renders(&base, &format!("control: {name}"));
        for keys in [
            vec!["prover_profile"],
            vec!["regressions"],
            vec!["prover_profile", "regressions"],
        ] {
            let mut d = base.clone();
            for k in &keys {
                d.as_object_mut()
                    .unwrap()
                    .insert(k.to_string(), Value::Null);
            }
            tried += 1;
            expect_refused(
                &d,
                format!("{name} with explicit null {keys:?}"),
                &mut failures,
            );
        }
    }
    report(failures, tried);
}

/// C4 companion (C15): in `/3`, `null` for `prover_profile` or `regressions` stays refused (the
/// locked S8a tests cover each alone; this pins the pair, so a C4 fix that maps `null` to
/// "absent" for both versions cannot pass).
#[test]
fn csk003_s8b1_c4_v3_with_null_profile_or_regressions_stays_refused() {
    controls();
    let mut failures = Vec::new();
    let mut tried = 0;
    for keys in [
        vec!["prover_profile"],
        vec!["regressions"],
        vec!["prover_profile", "regressions"],
    ] {
        let mut d = v3_doc();
        for k in &keys {
            d[*k] = Value::Null;
        }
        tried += 1;
        expect_refused(&d, format!("/3 with null {keys:?}"), &mut failures);
    }
    report(failures, tried);
}

// ---------------------------------------------------------------------------------------------
// B6
// ---------------------------------------------------------------------------------------------

/// Strings that are not `n` lower-case hex digits, built around a valid value `good`.
fn not_lower_hex(good: &str, n: usize) -> Vec<String> {
    assert!(is_lower_hex(good, n), "setup: good value");
    let other = if n == 64 { 40 } else { 64 };
    let mut v = vec![
        String::new(),
        "0".into(),
        "a".into(),
        good[..n - 1].to_string(),
        format!("{good}0"),
        format!("{good}{good}"),
        "0".repeat(other),
        good.to_ascii_uppercase(),
        format!("{}A", &good[..n - 1]),
        format!("{}g", &good[..n - 1]),
        format!("{}G", &good[..n - 1]),
        format!("{}x", &good[..n - 1]),
        format!("{} ", &good[..n - 1]),
        format!(" {}", &good[1..]),
        format!("{good} "),
        format!(" {good}"),
        format!("{good}\n"),
        format!("{good}\0"),
        format!("{}\0", &good[..n - 1]),
        format!("0x{}", &good[2..]),
        format!("0x{good}"),
        "-".repeat(n),
        " ".repeat(n),
        // Non-ASCII strings whose UTF-8 length is n bytes (a byte-length check alone passes them).
        "é".repeat(n / 2),
        "\u{0660}".repeat(n / 2), // ARABIC-INDIC DIGIT ZERO, a Unicode decimal digit
        // Full-width digits: n characters, 3n bytes.
        "\u{FF10}".repeat(n),
    ];
    // Same character count, one non-ASCII hex-looking character (U+FF41, full-width a).
    v.push(format!("{}\u{FF41}", &good[..n - 1]));
    for s in &v {
        assert!(!is_lower_hex(s, n), "setup: {s:?} is valid");
    }
    v
}

/// Review B6 (C10, C9 schema `minLength: 1`; C7 a row names its artefact): a regression row with
/// an empty `artefact_id` is refused, in either published row.
#[test]
fn csk003_s8b1_b6_regression_row_empty_artefact_id_is_refused() {
    controls();
    let mut failures = Vec::new();
    let mut tried = 0;
    for r in 0..2 {
        let mut d = v3_doc();
        d["regressions"][r]["artefact_id"] = json!("");
        tried += 1;
        expect_refused(
            &d,
            format!("regressions[{r}].artefact_id = \"\""),
            &mut failures,
        );
    }
    report(failures, tried);
}

/// Review B6 (C10, C9 schema pattern `^[0-9a-f]{64}$`; C7 the row names the exact bytes): a
/// regression row whose `artefact_sha256` is not 64 lower-case hex digits is refused.
#[test]
fn csk003_s8b1_b6_regression_row_artefact_sha256_must_be_64_lower_hex() {
    controls();
    let good = pinned_combined_sha256();
    let mut failures = Vec::new();
    let mut tried = 0;
    // Failure messages name the pinned value by placeholder, so it is not copied into test logs.
    let redact = |s: &str| {
        s.replace(&good.to_ascii_uppercase(), "<PINNED>")
            .replace(&good, "<pinned>")
            .replace(&good[..63], "<pinned[..63]>")
            .replace(&good[2..], "<pinned[2..]>")
            .replace(&good[1..], "<pinned[1..]>")
    };
    for r in 0..2 {
        for bad in not_lower_hex(&good, 64) {
            let mut d = v3_doc();
            d["regressions"][r]["artefact_sha256"] = json!(bad);
            tried += 1;
            expect_refused(
                &d,
                format!("regressions[{r}].artefact_sha256 = {:?}", redact(&bad)),
                &mut failures,
            );
        }
    }
    report(failures, tried);
}

/// Review B6 (C10, C9 schema pattern `^[0-9a-f]{40}$`; C7 the row names the exact source
/// commit): a regression row whose `source_rev` is not 40 lower-case hex digits is refused,
/// including a 7-hex short rev (the verifier record's looser pattern does not apply to rows).
#[test]
fn csk003_s8b1_b6_regression_row_source_rev_must_be_40_lower_hex() {
    controls();
    let good = pinned_source_rev();
    let mut failures = Vec::new();
    let mut tried = 0;
    for r in 0..2 {
        let mut bads = not_lower_hex(&good, 40);
        bads.push(good[..7].to_string());
        bads.push(good[..12].to_string());
        for bad in bads {
            let mut d = v3_doc();
            d["regressions"][r]["source_rev"] = json!(bad);
            tried += 1;
            expect_refused(
                &d,
                format!("regressions[{r}].source_rev = {bad:?}"),
                &mut failures,
            );
        }
    }
    report(failures, tried);
}
