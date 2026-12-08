// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2a, pins side, CLI part: `zkd report --input M --out-dir D` checks every
//! `regressions[]` row against the embedded pins before it creates the output directory or writes
//! any file, and refuses a mismatch with exit `1` (CONTRACT "S8b-2 design decision", "Checks",
//! part S8b-2a, `crates/zkd-cli/tests/`; SPEC 3.4 "Regression-row checks in `zkd report`", SPEC
//! 2.4 "Pinned combined value", SPEC 3.3 "Regression expectations", SPEC 5a, SPEC 8).
//!
//! This file uses only the `zkd` binary and the existing public matrix shape, so it compiles
//! before S8b-2a. Its refusal tests fail at run time until the `zkd report` wiring lands (today
//! `zkd report` renders every row and exits 0); the control tests pass before and after.
//!
//! The valid matrix is built from the committed `pins/zk-diff-harness/forgeries.json` (rev,
//! publish list) and the SPEC 2.4 `**Value.**` line, both read at run time. No artefact SHA-256,
//! combined or per-file, is written in this file (AC8). No forgery bytes are read or produced
//! (C18); no network; no `zkd run`. Scratch files live under
//! `.cache/zk-diff-harness/test-scratch/` (gitignored), one directory per test and process.
//!
//! "Refused" means: exit status exactly `1`; the output directory does not exist afterwards (or,
//! if it existed before, holds no new file); and stderr, after the evidence notice and the G-ZK
//! status line are removed, names the failing field (`artefact_id`, `source_rev`,
//! `artefact_sha256`, `verifier` or `expected`; for `perch_zk` and `nethermind_main`, whose pair
//! also has no SPEC 3.3 row, either `verifier` or `expected`).
//!
//! Not testable here: "an artefact pinned in `forgeries.json` but absent from the combined table",
//! because the CLI uses the compiled-in constant; the library test
//! `crates/zkd-report/tests/regression_checks.rs` covers it with synthetic pins.
//!
//! Bug classes guarded (ENGINEERING section 6; review items A6, A7, C3):
//! - C7 (published forgeries kept as named regressions): `zkd report` publishes a row whose
//!   artefact id, source rev or artefact hash is not the pinned one (the placeholder `"5a"` x 32,
//!   a per-file hash, the demonstrated-against commit, near misses).
//! - C18 / G-OUTREACH (publication rule): `zkd report` writes a `perch_zk` or `nethermind_main`
//!   regression verdict into `report.md` / `report.json`.
//! - C9 / review A6: a row whose `expected` differs from SPEC 3.3 is published.
//! - Write-before-check: the output directory or a partial report is created before the check
//!   refuses (SPEC 3.4: no directory created, no file written).

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ARTEFACT_ID: &str = "pr38_libra_forged";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
const FIXED: &str = "nethermind_pr38";
/// sha256 of the 2026-11-08 run's `matrix.json` (AC12; a report file, not an artefact hash; the
/// same value as the locked `matrix_v3*.rs` tests).
const V2_MATRIX_SHA256: &str = "efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn zkd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zkd"))
        .args(args)
        .current_dir(kit_root())
        .output()
        .expect("run zkd")
}

/// A fresh scratch directory under `.cache/zk-diff-harness/test-scratch/`.
fn scratch(name: &str) -> PathBuf {
    let d = kit_root()
        .join(".cache/zk-diff-harness/test-scratch")
        .join(format!("csk003-s8b2a-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("create scratch dir");
    d
}

fn is_lower_hex(x: &str, len: usize) -> bool {
    x.len() == len
        && x.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn forgeries() -> Value {
    let p = kit_root().join("pins/zk-diff-harness/forgeries.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("read forgeries.json"))
        .expect("forgeries.json is JSON")
}

fn pinned_artefact() -> Value {
    forgeries()["artefacts"]
        .as_array()
        .expect("artefacts[]")
        .iter()
        .find(|a| a["id"] == json!(ARTEFACT_ID))
        .expect("pr38_libra_forged pinned")
        .clone()
}

fn pinned_str(key: &str) -> String {
    let v = pinned_artefact()[key].as_str().expect(key).to_string();
    assert!(is_lower_hex(&v, 40), "pinned {key} is not 40 hex");
    v
}

/// The SPEC 2.4 combined value of `pr38_libra_forged`, read at run time (never written here).
fn pinned_combined() -> String {
    let spec = std::fs::read_to_string(kit_root().join("docs/zk-diff-harness/SPEC.md"))
        .expect("read SPEC.md");
    let marker = format!("**Value.** `{ARTEFACT_ID}`: `");
    let line = spec
        .lines()
        .find(|l| l.contains(&marker))
        .unwrap_or_else(|| panic!("SPEC 2.4 has no line with {marker:?}"));
    let rest = &line[line.find(&marker).unwrap() + marker.len()..];
    let v = rest[..rest.find('`').expect("closing backtick")].to_string();
    assert!(
        is_lower_hex(&v, 64),
        "SPEC 2.4 combined value is not 64 hex"
    );
    v
}

/// The pinned per-file SHA-256 of the artefact's `proof` file, read at run time.
fn pinned_proof_sha256() -> String {
    pinned_artefact()["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["role"] == json!("proof"))
        .expect("proof file pinned")["sha256"]
        .as_str()
        .unwrap()
        .to_string()
}

/// A regression row that matches the pins and SPEC 3.3 for `verifier`.
fn row(verifier: &str) -> Value {
    let (expected, kind) = if verifier == VULNERABLE {
        ("accept", Value::Null)
    } else {
        ("reject", json!("invalid_input"))
    };
    json!({
        "verifier": verifier,
        "artefact_id": ARTEFACT_ID,
        "artefact_sha256": pinned_combined(),
        "source_rev": pinned_str("rev"),
        "expected": expected,
        "verdict": expected,
        "reject_kind": kind,
        "detail": "synthetic",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// A valid `/3` matrix with `rows` (same shape as the locked `matrix_v3*.rs` documents).
fn v3_doc(rows: Vec<Value>) -> Value {
    json!({
        "schema": "zkd-result-matrix/3",
        "generated_on": "2026-12-07",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": "nargo 1.0.0-beta.11, bb 0.87.0",
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": "oz",
        "verifiers": [{
            "verifier": FIXED,
            "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
            "rev": pinned_str("rev"),
            "licence": "MIT",
            "audit_status": "synthetic",
        }],
        "cells": [{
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
        }],
        "witness_hiding": [{
            "circuit": "register",
            "flavour": "ultra_keccak_zk",
            "proofs": 5,
            "distinct": 5,
            "mean_word_difference": 0.5,
            "matches_expectation": true,
        }],
        "regressions": rows,
    })
}

fn report(input: &Path, out_dir: &Path) -> Output {
    zkd(&[
        "report",
        "--input",
        input.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
    ])
}

/// stderr without the evidence notice and the G-ZK status line (the notice contains the word
/// "verifier", so it must not count as naming the field).
fn stderr_without_banner(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr)
        .replace(EVIDENCE_NOTICE, "")
        .replace(G_ZK_STATUS, "")
}

fn rendered_ok(out: &Output, out_dir: &Path, what: &str) {
    assert_eq!(
        out.status.code(),
        Some(0),
        "{what}: exit {:?}, stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    for f in ["report.md", "report.json"] {
        assert!(out_dir.join(f).is_file(), "{what}: {f} not written");
    }
}

/// Control (C7): a valid `/3` matrix built from the committed pins and the SPEC 2.4 value makes
/// `zkd report` exit 0 and write both files, with the rows in either order.
#[test]
fn csk003_s8b2a_cli_report_renders_valid_v3() {
    let dir = scratch("valid-v3");
    for (k, rows) in [
        vec![row(VULNERABLE), row(FIXED)],
        vec![row(FIXED), row(VULNERABLE)],
    ]
    .into_iter()
    .enumerate()
    {
        let input = dir.join(format!("m{k}.json"));
        std::fs::write(&input, v3_doc(rows).to_string()).unwrap();
        let out_dir = dir.join(format!("out{k}"));
        rendered_ok(
            &report(&input, &out_dir),
            &out_dir,
            &format!("valid /3, order {k}"),
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Control (SPEC 3.4): the historical 2026-11-08 `/2` file (no rows) exits 0, with output to
/// scratch (never next to the historical file).
#[test]
fn csk003_s8b2a_cli_report_renders_historical_v2() {
    let reports = kit_root().join("reports/zk-diff-harness");
    let mut found = Vec::new();
    for e in std::fs::read_dir(&reports).expect("reports/zk-diff-harness") {
        let m = e.unwrap().path().join("matrix.json");
        if m.is_file()
            && hex::encode(Sha256::digest(std::fs::read(&m).unwrap())) == V2_MATRIX_SHA256
        {
            found.push(m);
        }
    }
    assert_eq!(found.len(), 1, "the 2026-11-08 /2 matrix.json: {found:?}");
    let dir = scratch("historical-v2");
    let out_dir = dir.join("out");
    rendered_ok(&report(&found[0], &out_dir), &out_dir, "historical /2");
    let _ = std::fs::remove_dir_all(dir);
}

/// Replaces the last hex digit with a different one (stays lower-case hex, same length).
fn flip_last(s: &str) -> String {
    let mut b = s.as_bytes().to_vec();
    let i = b.len() - 1;
    b[i] = if b[i] == b'0' { b'1' } else { b'0' };
    String::from_utf8(b).unwrap()
}

/// One mismatch case: label, the published row it changes, the change, and the fields that may
/// be named.
type Case = (
    String,
    &'static str,
    Box<dyn Fn(&mut Value)>,
    &'static [&'static str],
);

fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    for target in [VULNERABLE, FIXED] {
        let set = |k: &'static str, v: Value| -> Box<dyn Fn(&mut Value)> {
            Box::new(move |r: &mut Value| r[k] = v.clone())
        };
        out.push((
            format!("{target}: artefact_id not pinned"),
            target,
            set("artefact_id", json!("pr38_libra_forged_v2")),
            &["artefact_id", "expected"],
        ));
        out.push((
            format!("{target}: source_rev = demonstrated_against"),
            target,
            set("source_rev", json!(pinned_str("demonstrated_against"))),
            &["source_rev"],
        ));
        out.push((
            format!("{target}: source_rev last digit changed"),
            target,
            set("source_rev", json!(flip_last(&pinned_str("rev")))),
            &["source_rev"],
        ));
        out.push((
            format!("{target}: artefact_sha256 placeholder 5a x 32"),
            target,
            set("artefact_sha256", json!("5a".repeat(32))),
            &["artefact_sha256"],
        ));
        out.push((
            format!("{target}: artefact_sha256 = the proof file's SHA-256"),
            target,
            set("artefact_sha256", json!(pinned_proof_sha256())),
            &["artefact_sha256"],
        ));
        out.push((
            format!("{target}: artefact_sha256 last digit changed"),
            target,
            set("artefact_sha256", json!(flip_last(&pinned_combined()))),
            &["artefact_sha256"],
        ));
        for v in ["perch_zk", "nethermind_main"] {
            out.push((
                format!("{target}: verifier {v}"),
                target,
                set("verifier", json!(v)),
                &["verifier", "expected"],
            ));
        }
        let flipped = if target == VULNERABLE {
            "reject"
        } else {
            "accept"
        };
        out.push((
            format!("{target}: expected flipped to {flipped}"),
            target,
            set("expected", json!(flipped)),
            &["expected"],
        ));
    }
    out
}

/// Builds the matrix for one case with the changed row at `index` (0 or 1).
fn case_doc(target: &str, change: &dyn Fn(&mut Value), index: usize) -> Value {
    let other = if target == VULNERABLE {
        FIXED
    } else {
        VULNERABLE
    };
    let mut changed = row(target);
    change(&mut changed);
    let rows = if index == 0 {
        vec![changed, row(other)]
    } else {
        vec![row(other), changed]
    };
    v3_doc(rows)
}

/// C7, C18 / G-OUTREACH, C9 / A6, C10: each mismatch, in both row positions, makes `zkd report`
/// exit 1 without creating the output directory, and stderr names the field.
#[test]
fn csk003_s8b2a_cli_report_refuses_each_row_mismatch() {
    let dir = scratch("mismatch");
    let mut failures = Vec::new();
    for (n, (label, target, change, fields)) in cases().into_iter().enumerate() {
        for index in [0usize, 1] {
            let input = dir.join(format!("m{n}-{index}.json"));
            std::fs::write(&input, case_doc(target, &*change, index).to_string()).unwrap();
            let out_dir = dir.join(format!("out{n}-{index}"));
            let out = report(&input, &out_dir);
            let what = format!("{label} (row index {index})");
            if out.status.code() != Some(1) {
                failures.push(format!("{what}: exit {:?}, expected 1", out.status.code()));
            }
            if out_dir.exists() {
                failures.push(format!("{what}: output directory created"));
            }
            let err = stderr_without_banner(&out);
            if !fields.iter().any(|f| err.contains(f)) {
                failures.push(format!("{what}: stderr names none of {fields:?}: {err:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "zkd report row checks: {} miss(es): {failures:#?}",
        failures.len()
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Write-before-check: when the output directory already exists, a refused matrix leaves it
/// empty (no `report.md`, no `report.json`, no partial file).
#[test]
fn csk003_s8b2a_cli_report_refusal_writes_nothing_into_existing_out_dir() {
    let dir = scratch("existing-out");
    let input = dir.join("m.json");
    let change = |r: &mut Value| r["verifier"] = json!("perch_zk");
    std::fs::write(&input, case_doc(FIXED, &change, 1).to_string()).unwrap();
    let out_dir = dir.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let out = report(&input, &out_dir);
    let left: Vec<_> = std::fs::read_dir(&out_dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(
        out.status.code(),
        Some(1),
        "perch_zk row: exit {:?}, expected 1",
        out.status.code()
    );
    assert!(
        left.is_empty(),
        "files written before the refusal: {left:?}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
