// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC9, step S8a: the result matrix `zkd-result-matrix/3` (SPEC 3.4), its schema file, and
//! `zkd report` rendering both `/3` and the historical `/2` file (the 2026-11-08 run).
//!
//! Written from CONTRACT.md (AC9, "Carried from reviews" lines tagged S8a) and SPEC 2.2, 2.4, 3.3,
//! 3.4, 5a and 10 before the implementation. The tests use only the public API that exists at HEAD
//! `176067c` (`ResultMatrix` read with `serde_json` as `zkd report` does, `to_markdown`, `to_json`,
//! `MATRIX_SCHEMA_VERSION`, `ProverProfile`, `VerifierId`), and build every matrix as JSON. So they
//! compile before S8a and fail at run time; they name no Rust field or type the spec does not name.
//!
//! What they expect, on the wire (SPEC 3.4):
//! - A `/3` matrix is the `/2` shape plus header `prover_profile` (`"oz"` or `"nethermind"`, a JSON
//!   string) and `regressions[]`, each row with exactly `verifier`, `artefact_id`,
//!   `artefact_sha256`, `source_rev`, `expected`, `verdict`, `reject_kind`, `detail`,
//!   `cpu_instructions`, `memory_bytes` (no `oracle_verdict`).
//! - `schemas/zk-diff-harness/result-matrix.schema.json` has title and `schema` const `/3`, its
//!   `required` lists equal the keys `to_json` writes, `properties.prover_profile` is the stock
//!   profile enum and `properties.regressions.items` is the row (`$ref`s are followed, so the
//!   `$defs` names are the implementer's choice).
//! - "Refused" means `serde_json::from_str::<ResultMatrix>` fails, or both `to_markdown` and
//!   `to_json` return an error (the same rule as the existing notice test, so no half report is
//!   written). Every refusal test first checks that the unmodified `/3` document renders, so a
//!   reader that refuses all of `/3` cannot pass it.
//! - The historical `/2` file renders, keeps `schema` `/2` and every `/2` value, writes no
//!   `prover_profile` and no `regressions` value, and its Markdown says there is no prover profile
//!   and no regression rows without naming a profile id.
//!
//! Choices made here where the spec gives no wording, reported to the Lead:
//! - The Markdown names the prover profile on a line that contains "prover profile" (or
//!   `prover_profile`, any case) and the id as a word; each regression row is one line (a table
//!   row, as cells are) holding the artefact id, the verifier id and its verdict.
//! - For `/2`, `to_json` writes `prover_profile` and `regressions` as absent or `null`, never as a
//!   value and never as `[]` (an empty list would claim the family ran and found nothing).
//! - A `/3` file without `regressions` is refused rather than read as `[]` (same reason).
//!
//! Regression-row values below are synthetic. `artefact_sha256` is a placeholder, not the
//! artefact's hash: AC8 allows the real hashes only in the pins file, SPEC 2.4, `work/CSK-003/`
//! and published rows. No forgery bytes are read or produced here (C18).
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C15 (versioned proof and result formats): a result that does not name its proof format, a
//!   `/3` file labelled `/2`, or a reader that invents a profile or regression rows for `/2`.
//! - C10 (strict parsing at every boundary): `{"oz":null}` or a near-miss id read as a profile or
//!   verifier id (serde's externally tagged unit-variant form), or a missing header defaulted.
//! - C9 (spec tables are tested): the schema's `required` lists, enums or title drift from the
//!   Rust types and from SPEC 3.4.
//! - C7 (published forgeries kept as named regressions): regression rows dropped or altered on the
//!   way from `matrix.json` to `report.json` and `report.md`.

use serde_json::{Map, Value, json};
use sik_zkd_core::matrix::{MATRIX_SCHEMA_VERSION, ResultMatrix};
use sik_zkd_core::profile::ProverProfile;
use sik_zkd_core::verifier::VerifierId;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::{to_json, to_markdown};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const V2: &str = "zkd-result-matrix/2";
const V3: &str = "zkd-result-matrix/3";
const ARTEFACT_ID: &str = "pr38_libra_forged";
/// The pinned source rev of the artefact (SPEC 2.4); public.
const SOURCE_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
/// SPEC 3.4: the regression row fields, exactly.
const ROW_FIELDS: [&str; 10] = [
    "verifier",
    "artefact_id",
    "artefact_sha256",
    "source_rev",
    "expected",
    "verdict",
    "reject_kind",
    "detail",
    "cpu_instructions",
    "memory_bytes",
];
/// sha256 of the 2026-11-08 run's files (AC12; the manifest at HEAD `176067c`).
const V2_RUN_FILES: [(&str, &str); 4] = [
    (
        "matrix.json",
        "efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127",
    ),
    (
        "report.json",
        "efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127",
    ),
    (
        "report.md",
        "9e4d647850e38cc09cd672b08a1e81eea0b0f79f1fff3e78cfc5c5cd473f052d",
    ),
    (
        "run.json",
        "c36d23138f271788337886f063b3c69989d4ba9c1c56e648e8cb2181d80b2113",
    ),
];

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn schema() -> Value {
    let p = kit_root().join("schemas/zk-diff-harness/result-matrix.schema.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("read schema")).expect("schema JSON")
}

/// Follows local `$ref`s ("#/..."), so tests do not depend on `$defs` names.
fn resolve<'a>(schema: &'a Value, mut node: &'a Value) -> &'a Value {
    for _ in 0..8 {
        match node.get("$ref").and_then(Value::as_str) {
            Some(r) => {
                let ptr = r.strip_prefix('#').expect("local $ref");
                node = schema
                    .pointer(ptr)
                    .unwrap_or_else(|| panic!("dangling $ref {r}"));
            }
            None => return node,
        }
    }
    panic!("$ref chain too long");
}

fn required(v: &Value) -> BTreeSet<String> {
    v["required"]
        .as_array()
        .unwrap_or_else(|| panic!("no `required` list in {v}"))
        .iter()
        .map(|x| x.as_str().expect("string").to_string())
        .collect()
}

fn keys(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("not an object: {v}"))
        .keys()
        .cloned()
        .collect()
}

fn enum_strings(schema: &Value, node: &Value, what: &str) -> BTreeSet<String> {
    let n = resolve(schema, node);
    n["enum"]
        .as_array()
        .unwrap_or_else(|| panic!("{what}: no `enum` in {n}"))
        .iter()
        .map(|x| {
            x.as_str()
                .unwrap_or_else(|| panic!("{what}: non-string enum value {x}"))
                .to_string()
        })
        .collect()
}

fn set<I: IntoIterator<Item = S>, S: Into<String>>(i: I) -> BTreeSet<String> {
    i.into_iter().map(Into::into).collect()
}

fn row(verifier: &str, expected: &str, verdict: &str) -> Value {
    json!({
        "verifier": verifier,
        "artefact_id": ARTEFACT_ID,
        "artefact_sha256": "5a".repeat(32),
        "source_rev": SOURCE_REV,
        "expected": expected,
        "verdict": verdict,
        "reject_kind": null,
        "detail": "",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// A minimal valid `/3` matrix with both published regression rows (SPEC 3.3 expectations).
fn v3_doc(profile: &str) -> Value {
    let toolchain = if profile == "nethermind" {
        "nargo 1.0.0-beta.9, bb 0.87.0"
    } else {
        "nargo 1.0.0-beta.11, bb 0.87.0"
    };
    let mut fixed = row("nethermind_pr38", "reject", "reject");
    fixed["reject_kind"] = json!("invalid_input");
    fixed["detail"] = json!("synthetic detail | with a pipe");
    fixed["cpu_instructions"] = json!(u64::MAX);
    fixed["memory_bytes"] = json!(u64::MAX - 1);
    json!({
        "schema": V3,
        "generated_on": "2026-12-06",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": toolchain,
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": profile,
        "verifiers": [{
            "verifier": "nethermind_pr38",
            "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
            "rev": SOURCE_REV,
            "licence": "MIT",
            "audit_status": "synthetic",
        }],
        "cells": [{
            "verifier": "nethermind_pr38",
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
        }],
        "witness_hiding": [{
            "circuit": "register",
            "flavour": "ultra_keccak_zk",
            "proofs": 5,
            "distinct": 5,
            "mean_word_difference": 0.5,
            "matches_expectation": true,
        }],
        "regressions": [row("nethermind_pr38_vulnerable", "accept", "accept"), fixed],
    })
}

/// `zkd report`'s path: read with serde, then render Markdown and JSON.
fn render(doc: &Value) -> Result<(String, Value), String> {
    let m: ResultMatrix =
        serde_json::from_str(&doc.to_string()).map_err(|e| format!("parse: {e}"))?;
    let md = to_markdown(&m).map_err(|e| format!("to_markdown: {e:?}"))?;
    let js = to_json(&m).map_err(|e| format!("to_json: {e:?}"))?;
    Ok((md, serde_json::from_str(&js).expect("to_json writes JSON")))
}

fn assert_refused(doc: &Value, why: &str) {
    let Ok(m) = serde_json::from_str::<ResultMatrix>(&doc.to_string()) else {
        return;
    };
    let (md, js) = (to_markdown(&m), to_json(&m));
    assert!(
        md.is_err() && js.is_err(),
        "{why}: not refused (to_markdown ok: {}, to_json ok: {})",
        md.is_ok(),
        js.is_ok()
    );
}

fn control_renders() {
    for p in ProverProfile::ALL {
        if let Err(e) = render(&v3_doc(p.key())) {
            panic!(
                "control: a valid /3 matrix with prover_profile {:?} must render: {e}",
                p.key()
            );
        }
    }
}

/// Words of a line: runs of `[A-Za-z0-9_-]`, so `nethermind_pr38` and `nethermind_pr38_vulnerable`
/// are different words and `` `oz` `` is the word `oz`.
fn words(line: &str) -> BTreeSet<String> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn profile_lines(md: &str) -> Vec<&str> {
    md.lines()
        .filter(|l| {
            let l = l.to_ascii_lowercase();
            l.contains("prover profile") || l.contains("prover_profile")
        })
        .collect()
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

/// The 2026-11-08 `/2` run, wherever it lives (`latest/` now; AC12 may rename it), found by the
/// sha256 of its `matrix.json`. Exactly one directory must hold it.
fn v2_run_dir() -> PathBuf {
    let reports = kit_root().join("reports/zk-diff-harness");
    let mut found = Vec::new();
    for e in std::fs::read_dir(&reports).expect("reports/zk-diff-harness") {
        let dir = e.unwrap().path();
        let m = dir.join("matrix.json");
        if m.is_file() && sha256_file(&m) == V2_RUN_FILES[0].1 {
            found.push(dir);
        }
    }
    assert_eq!(
        found.len(),
        1,
        "the 2026-11-08 /2 matrix.json (sha256 {}) must exist byte-identical in exactly one run directory: {found:?}",
        V2_RUN_FILES[0].1
    );
    found.pop().unwrap()
}

/// AC9 and review line "S8a: the schema title and const move to `/3`": the schema file, the
/// `schema` const and the code constant all say `/3` (C15, C9).
#[test]
fn csk003_ac9_schema_title_const_and_code_version_are_v3() {
    let s = schema();
    assert_eq!(s["title"], json!(V3), "schema title");
    assert_eq!(
        s["properties"]["schema"]["const"],
        json!(V3),
        "schema const"
    );
    assert_eq!(MATRIX_SCHEMA_VERSION, V3, "MATRIX_SCHEMA_VERSION");
}

/// AC9 check "schema `required` sync test" for `/3` (C9): every `required` list equals the keys
/// `to_json` writes, the header requires `prover_profile` and `regressions`, and the regression row
/// is exactly the SPEC 3.4 field list, closed, with no `oracle_verdict`.
#[test]
fn csk003_ac9_schema_required_lists_match_serialised_v3_keys() {
    let s = schema();
    let top = required(&s);
    for k in ["prover_profile", "regressions"] {
        assert!(top.contains(k), "schema `required` lacks {k}: {top:?}");
    }
    let row_def = resolve(&s, &s["properties"]["regressions"]["items"]);
    assert!(
        !row_def.is_null(),
        "schema has no properties.regressions.items"
    );
    assert_eq!(
        required(row_def),
        set(ROW_FIELDS),
        "regression row `required` vs SPEC 3.4"
    );
    assert_eq!(
        keys(&row_def["properties"]),
        set(ROW_FIELDS),
        "regression row `properties` vs SPEC 3.4 (no optional extras, no oracle_verdict)"
    );
    assert_eq!(
        row_def["additionalProperties"],
        json!(false),
        "regression row is closed"
    );

    let (_, out) = render(&v3_doc("oz")).expect("a valid /3 matrix renders");
    assert_eq!(top, keys(&out), "top-level `required` vs to_json keys");
    for (prop, what) in [
        ("verifiers", "verifier record"),
        ("cells", "cell"),
        ("witness_hiding", "witness-hiding row"),
        ("regressions", "regression row"),
    ] {
        let def = resolve(&s, &s["properties"][prop]["items"]);
        assert_eq!(
            required(def),
            keys(&out[prop][0]),
            "{what}: `required` vs to_json keys"
        );
    }
    assert!(!keys(&out["regressions"][0]).contains("oracle_verdict"));
}

/// SPEC 3.4 and 2.2 (C15, C10): the header `prover_profile` is a non-null string enum of exactly
/// the stock profiles, and equals `ProverProfile::ALL`.
#[test]
fn csk003_ac9_schema_prover_profile_is_the_stock_profile_enum() {
    let s = schema();
    let node = resolve(&s, &s["properties"]["prover_profile"]);
    assert!(!node.is_null(), "schema has no properties.prover_profile");
    assert!(
        node.get("oneOf").is_none() && node.get("anyOf").is_none(),
        "prover_profile must not be nullable or a union in /3: {node}"
    );
    let e = enum_strings(&s, node, "prover_profile");
    assert_eq!(
        e,
        set(["oz", "nethermind"]),
        "SPEC 3.4: `oz` or `nethermind`"
    );
    assert_eq!(
        e,
        set(ProverProfile::ALL.iter().map(|p| p.key())),
        "schema vs ProverProfile::ALL"
    );
}

/// SPEC 3.4 "the verifier enum gains `nethermind_pr38_vulnerable`" (C9): the schema's verifier
/// enum equals `VerifierId::KNOWN`, and every place a verifier id appears, regression rows
/// included, uses that enum.
#[test]
fn csk003_ac9_schema_verifier_enum_is_known_ids_in_every_row_type() {
    let s = schema();
    let known = set(VerifierId::KNOWN.iter().map(|v| v.key()));
    assert!(known.contains("nethermind_pr38_vulnerable"));
    assert_eq!(
        enum_strings(&s, &s["$defs"]["verifier_id"], "$defs.verifier_id"),
        known
    );
    for prop in ["verifiers", "cells", "regressions"] {
        let def = resolve(&s, &s["properties"][prop]["items"]);
        assert!(!def.is_null(), "schema has no properties.{prop}.items");
        assert_eq!(
            enum_strings(&s, &def["properties"]["verifier"], prop),
            known,
            "{prop}[].verifier enum"
        );
    }
    let row_def = resolve(&s, &s["properties"]["regressions"]["items"]);
    assert_eq!(
        enum_strings(
            &s,
            &row_def["properties"]["verdict"],
            "regressions[].verdict"
        ),
        set(["accept", "reject", "crash", "unsupported"]),
        "SPEC 3.3 Verdict"
    );
}

/// AC9, C15, C7: a `/3` matrix keeps its header profile and every regression row value through
/// `to_json`, for each stock profile and for 0, 1, max-1 and max costs; it reads back equal; and
/// an empty `regressions` is written as `[]`, not dropped.
#[test]
fn csk003_ac9_v3_round_trips_profile_and_regression_rows() {
    let check = |doc: &Value, why: &str| {
        let (_, out) = render(doc).unwrap_or_else(|e| panic!("{why}: {e}"));
        for (k, v) in doc.as_object().unwrap() {
            assert_eq!(&out[k], v, "{why}: `{k}` changed by to_json");
        }
        let a: ResultMatrix = serde_json::from_value(doc.clone()).unwrap();
        let b: ResultMatrix = serde_json::from_value(out).unwrap();
        assert_eq!(a, b, "{why}: read-back differs");
    };
    for p in ProverProfile::ALL {
        check(&v3_doc(p.key()), p.key());
    }
    let max = json!(u64::MAX);
    let max1 = json!(u64::MAX - 1);
    for (cpu, mem) in [
        (json!(0), json!(1)),
        (json!(1), json!(0)),
        (max1.clone(), max.clone()),
        (max, max1),
        (Value::Null, Value::Null),
    ] {
        let mut d = v3_doc("oz");
        d["regressions"][0]["cpu_instructions"] = cpu.clone();
        d["regressions"][0]["memory_bytes"] = mem.clone();
        check(&d, &format!("costs {cpu} {mem}"));
    }
    for verdict in ["crash", "unsupported"] {
        let mut d = v3_doc("nethermind");
        d["regressions"][1]["verdict"] = json!(verdict);
        d["regressions"][1]["reject_kind"] = Value::Null;
        check(&d, verdict);
    }
    let mut empty = v3_doc("oz");
    empty["regressions"] = json!([]);
    check(&empty, "no published verifier in the run");
}

/// Review line "S8a (S4 review): the matrix header ... parse profile ... ids from strings only
/// (negative test for `{"oz":null}`)" (C10, C15): a `/3` header whose `prover_profile` is missing,
/// null, a one-key object, an array, a near miss or the M3b patched id is refused.
#[test]
fn csk003_ac9_v3_header_prover_profile_parses_from_a_string_only() {
    control_renders();
    let mut missing = v3_doc("oz");
    missing.as_object_mut().unwrap().remove("prover_profile");
    assert_refused(&missing, "/3 without prover_profile");
    for bad in [
        json!({"oz": null}),
        json!({"nethermind": null}),
        json!({"oz": {}}),
        json!({"oz": []}),
        json!(["oz"]),
        Value::Null,
        json!(""),
        json!("OZ"),
        json!("oz "),
        json!("Nethermind"),
        json!("oz-libra-boundary"),
        json!(0),
        json!(true),
    ] {
        let mut d = v3_doc("oz");
        d["prover_profile"] = bad.clone();
        assert_refused(&d, &format!("/3 prover_profile {bad}"));
    }
}

/// SPEC 3.4 (C15): `/3` has `regressions[]`; a `/3` file without it, or with a non-array, is
/// refused rather than read as "no rows".
#[test]
fn csk003_ac9_v3_requires_a_regressions_array() {
    control_renders();
    let mut missing = v3_doc("oz");
    missing.as_object_mut().unwrap().remove("regressions");
    assert_refused(&missing, "/3 without regressions");
    for bad in [Value::Null, json!({}), json!("[]"), json!(0)] {
        let mut d = v3_doc("oz");
        d["regressions"] = bad.clone();
        assert_refused(&d, &format!("/3 regressions {bad}"));
    }
}

/// Review line "S8a: ... rows parse ... verifier ids from strings only" (C10): a verifier id given
/// as `{"<id>":null}`, another one-key object, an array or a near-miss string is refused in a
/// regression row, a cell and a verifier record.
#[test]
fn csk003_ac9_row_verifier_ids_parse_from_strings_only() {
    control_renders();
    let sites: [(&str, usize); 4] = [
        ("regressions", 0),
        ("regressions", 1),
        ("cells", 0),
        ("verifiers", 0),
    ];
    for (prop, i) in sites {
        let base = v3_doc("oz");
        let id = base[prop][i]["verifier"].as_str().unwrap().to_string();
        let mut one_key = Map::new();
        one_key.insert(id.clone(), Value::Null);
        let mut one_key_obj = Map::new();
        one_key_obj.insert(id.clone(), json!({}));
        for bad in [
            Value::Object(one_key),
            Value::Object(one_key_obj),
            json!([id.clone()]),
            json!(id.to_ascii_uppercase()),
            json!(format!("{id} ")),
            json!("perch"),
            json!(""),
            Value::Null,
        ] {
            let mut d = base.clone();
            d[prop][i]["verifier"] = bad.clone();
            assert_refused(&d, &format!("{prop}[{i}].verifier = {bad}"));
        }
    }
}

/// AC9 "`zkd report` ... rendering /3" (C15): `report.md` names the run's prover profile, and only
/// that one, and `report.json` carries it.
#[test]
fn csk003_ac9_v3_report_names_its_prover_profile() {
    for p in ProverProfile::ALL {
        let (md, out) = render(&v3_doc(p.key())).unwrap_or_else(|e| panic!("{}: {e}", p.key()));
        assert_eq!(out["prover_profile"], json!(p.key()));
        let lines = profile_lines(&md);
        assert!(
            lines.iter().any(|l| words(l).contains(p.key())),
            "report.md has no line naming prover profile {:?}:\n{md}",
            p.key()
        );
        for q in ProverProfile::ALL.into_iter().filter(|&q| q != p) {
            assert!(
                !lines.iter().any(|l| words(l).contains(q.key())),
                "report.md for {:?} names profile {:?}: {lines:?}",
                p.key(),
                q.key()
            );
        }
    }
}

/// AC9 "`regressions[]` rows" in the report (C7): each published row appears in `report.md` as
/// one line with the artefact id, its verifier id and its verdict.
#[test]
fn csk003_ac9_v3_report_lists_each_regression_row() {
    let (md, _) = render(&v3_doc("oz")).expect("a valid /3 matrix renders");
    let find = |verifier: &str, verdict: &str| {
        md.lines().any(|l| {
            let w = words(l);
            w.contains(ARTEFACT_ID) && w.contains(verifier) && w.contains(verdict)
        })
    };
    assert!(
        find("nethermind_pr38_vulnerable", "accept"),
        "no report.md line for the vulnerable control's row:\n{md}"
    );
    assert!(
        find("nethermind_pr38", "reject"),
        "no report.md line for the fixed pin's row:\n{md}"
    );
}

/// AC9 check "a `/2` render test" and AC12 (C15): the historical 2026-11-08 run is byte-identical;
/// `zkd report` still renders its `/2` matrix with every `/2` value kept and `schema` still `/2`;
/// it writes no prover profile and no regression rows; and `report.md` says both are absent
/// without naming a profile id or an artefact.
#[test]
fn csk003_ac9_historical_v2_run_is_unchanged_and_still_renders() {
    let dir = v2_run_dir();
    for (name, want) in V2_RUN_FILES {
        assert_eq!(
            sha256_file(&dir.join(name)),
            want,
            "{} changed",
            dir.join(name).display()
        );
    }
    let text = std::fs::read_to_string(dir.join("matrix.json")).unwrap();
    let orig: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        orig["schema"],
        json!(V2),
        "precondition: the historical file is /2"
    );
    let m: ResultMatrix = serde_json::from_str(&text).expect("zkd report reads the /2 file");
    let md = to_markdown(&m).expect("zkd report renders the /2 file (markdown)");
    let out: Value = serde_json::from_str(&to_json(&m).expect("renders /2 (json)")).unwrap();

    for (k, v) in orig.as_object().unwrap() {
        assert!(&out[k] == v, "/2 value `{k}` changed by to_json");
    }
    for k in ["prover_profile", "regressions"] {
        assert!(
            out.get(k).is_none_or(Value::is_null),
            "/2 report.json invents `{k}`: {}",
            out[k]
        );
    }

    assert!(md.contains(EVIDENCE_NOTICE) && md.contains(G_ZK_STATUS));
    assert!(md.contains("2026-11-08"));
    for v in orig["verifiers"].as_array().unwrap() {
        assert!(
            md.contains(v["rev"].as_str().unwrap()),
            "verifier rev {}",
            v["rev"]
        );
    }
    assert!(!md.contains(V3), "/2 report.md calls itself /3");
    assert!(
        !md.contains(ARTEFACT_ID),
        "/2 report.md invents a regression row"
    );

    let lines = profile_lines(&md);
    assert!(
        !lines.is_empty(),
        "/2 report.md must say it has no prover profile (SPEC 3.4)"
    );
    for l in &lines {
        for p in ProverProfile::ALL {
            assert!(
                !words(l).contains(p.key()),
                "/2 report.md invents prover profile {:?}: {l:?}",
                p.key()
            );
        }
    }
    assert!(
        md.lines()
            .any(|l| l.to_ascii_lowercase().contains("regression")),
        "/2 report.md must say it has no regression rows (SPEC 3.4)"
    );
}
