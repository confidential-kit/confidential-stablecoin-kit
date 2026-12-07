// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-1, review item B5 (`work/CSK-003/REVIEW-S8a.md`), user decision **restrict**
//! (CONTRACT.md, Re-approval 2026-12-07, item 2): the code that writes `matrix.json` for `zkd run`
//! refuses, writing nothing, any document that is not `zkd-result-matrix/3` with `prover_profile`
//! and `regressions` present. Test from the contract: hand it `ResultMatrix::new(..)`.
//!
//! SEAM. At HEAD `f91116a` the write is inline in `runcmd::run` (`std::fs::write(a.out.join(
//! "matrix.json"), ..)`), reachable only through a real `zkd run`, which is forbidden before S9.
//! So these tests name the smallest function the contract's files in scope let the Implementer
//! add, in `crates/zkd-cli/src/runcmd.rs`:
//!
//! ```text
//! pub(crate) fn write_matrix_json(out: &std::path::Path, m: &ResultMatrix)
//!     -> Result<(), Box<dyn std::error::Error>>
//! ```
//!
//! It writes `<out>/matrix.json` for a complete `/3` document and otherwise returns an error with
//! nothing written; `run` writes `matrix.json` only through it. This module also needs the line
//! `#[cfg(test)] mod run_matrix_writer_tests;` in `crates/zkd-cli/src/main.rs` (the same wiring as
//! `scratch_defaults_tests`). Until both exist the module fails to compile: that is the red state,
//! and the only one possible without a production change.
//!
//! Written from CONTRACT.md (S8b-1 row, Re-approval 2026-12-07, "What these checks cannot catch":
//! B5 is guarded at one writer only) and SPEC 3.4 before any S8b-1 code.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C15 (versioned proof and result formats): `zkd run` writes a profile-less `/2` document, or a
//!   `/3` document with no `prover_profile` or no `regressions`, so a result does not name its
//!   proof format or silently drops the regression family.
//! - C10 (strict checks at the output boundary): a writer that opens or truncates `matrix.json`
//!   before deciding, so a refused document still destroys or half-writes the previous output.
//!
//! The last test is a source-text check (`run` reaches `matrix.json` only through the guard). Like
//! the `native.rs` scratch-path check it reads source, not behaviour; its limit is in the doc
//! comment there.

use crate::runcmd::write_matrix_json;
use serde_json::{Value, json};
use sik_zkd_core::matrix::{MATRIX_SCHEMA_VERSION, MATRIX_SCHEMA_VERSION_V2, ResultMatrix};
use sik_zkd_core::profile::ProverProfile;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use std::path::{Path, PathBuf};

const SPEC: &str = include_str!("../../../docs/zk-diff-harness/SPEC.md");
const FORGERIES_JSON: &str = include_str!("../../../pins/zk-diff-harness/forgeries.json");
const RUNCMD_RS: &str = include_str!("runcmd.rs");
const ARTEFACT_ID: &str = "pr38_libra_forged";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh, empty scratch directory under the gitignored `.cache/zk-diff-harness/` (SPEC I5).
fn scratch(name: &str) -> PathBuf {
    let d = kit_root()
        .join(".cache/zk-diff-harness/test-scratch/run-matrix-writer")
        .join(format!("{name}-{}", std::process::id()));
    if d.exists() {
        std::fs::remove_dir_all(&d).expect("clear scratch");
    }
    std::fs::create_dir_all(&d).expect("make scratch");
    d
}

fn entries(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .expect("read scratch")
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

fn is_lower_hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// SPEC 2.4 "Pinned combined value" for `pr38_libra_forged`, read at run time (AC8 keeps the
/// hash out of this file).
fn pinned_combined_sha256() -> String {
    let marker = format!("**Value.** `{ARTEFACT_ID}`: `");
    let line = SPEC
        .lines()
        .find(|l| l.contains(&marker))
        .expect("SPEC 2.4 pinned value line");
    let rest = &line[line.find(&marker).unwrap() + marker.len()..];
    let v = &rest[..rest.find('`').expect("closing backtick")];
    assert!(is_lower_hex(v, 64), "SPEC 2.4 pinned value is not 64 hex");
    v.to_string()
}

fn pinned_source_rev() -> String {
    let f: Value = serde_json::from_str(FORGERIES_JSON).expect("forgeries.json");
    let a = f["artefacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == json!(ARTEFACT_ID))
        .expect("pinned artefact");
    a["rev"].as_str().unwrap().to_string()
}

/// A complete `/3` document with both published regression rows (SPEC 3.3 expectations; values
/// valid under the S8b-2 report rules too).
fn complete_v3(profile: ProverProfile) -> ResultMatrix {
    let row = |verifier: &str, expected: &str, kind: Value| {
        json!({
            "verifier": verifier,
            "artefact_id": ARTEFACT_ID,
            "artefact_sha256": pinned_combined_sha256(),
            "source_rev": pinned_source_rev(),
            "expected": expected,
            "verdict": expected,
            "reject_kind": kind,
            "detail": "synthetic",
            "cpu_instructions": 1,
            "memory_bytes": 0,
        })
    };
    let doc = json!({
        "schema": MATRIX_SCHEMA_VERSION,
        "generated_on": "2026-12-07",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": "nargo 1.0.0-beta.11, bb 0.87.0",
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": profile.key(),
        "verifiers": [],
        "cells": [],
        "witness_hiding": [],
        "regressions": [
            row("nethermind_pr38_vulnerable", "accept", Value::Null),
            row("nethermind_pr38", "reject", json!("invalid_input")),
        ],
    });
    serde_json::from_value(doc).expect("setup: complete /3 document parses")
}

fn new_v2() -> ResultMatrix {
    ResultMatrix::new(
        "2026-12-07",
        "nargo 1.0.0-beta.11, bb 0.87.0",
        "ddc327eb92d63709436da3a8455f641c2d5476c5",
    )
}

/// Documents that are not a complete `/3`, each with a label.
fn incomplete() -> Vec<(String, ResultMatrix)> {
    let mut v: Vec<(String, ResultMatrix)> = Vec::new();
    v.push((
        "ResultMatrix::new(..) (/2, the contract's case)".into(),
        new_v2(),
    ));
    for p in ProverProfile::ALL {
        let k = p.key();
        let mut m = complete_v3(p);
        m.prover_profile = None;
        v.push((format!("/3 ({k}) without prover_profile"), m));

        let mut m = complete_v3(p);
        m.regressions = None;
        v.push((format!("/3 ({k}) without regressions"), m));

        let mut m = complete_v3(p);
        m.prover_profile = None;
        m.regressions = None;
        v.push((format!("/3 ({k}) without both"), m));

        let mut m = complete_v3(p);
        m.schema = MATRIX_SCHEMA_VERSION_V2.to_string();
        v.push((format!("/3 content ({k}) labelled /2"), m));

        for s in [
            "",
            "zkd-result-matrix/4",
            "zkd-result-matrix/3 ",
            "ZKD-RESULT-MATRIX/3",
        ] {
            let mut m = complete_v3(p);
            m.schema = s.to_string();
            v.push((format!("/3 content ({k}) with schema {s:?}"), m));
        }

        let mut m = new_v2();
        m.prover_profile = Some(p);
        m.regressions = Some(Vec::new());
        v.push((
            format!("ResultMatrix::new(..) + profile {k} + [] (still /2)"),
            m,
        ));
    }
    let mut m = new_v2();
    m.schema = MATRIX_SCHEMA_VERSION.to_string();
    v.push((
        "ResultMatrix::new(..) relabelled /3, no profile, no regressions".into(),
        m,
    ));
    v
}

/// Positive control (C15): a complete `/3` document is written to `<out>/matrix.json`, and only
/// that file; it reads back as the same document, still `/3` with its profile and rows.
/// `ResultMatrix::for_profile(..)` (what `run` builds today, `regressions: []`) is complete too.
#[test]
fn csk003_s8b1_b5_writer_writes_a_complete_v3_document() {
    let mut docs: Vec<(String, ResultMatrix)> = Vec::new();
    for p in ProverProfile::ALL {
        docs.push((format!("complete /3 ({})", p.key()), complete_v3(p)));
        docs.push((
            format!("ResultMatrix::for_profile({})", p.key()),
            ResultMatrix::for_profile(
                "2026-12-07",
                "nargo 1.0.0-beta.11, bb 0.87.0",
                "ddc327eb92d63709436da3a8455f641c2d5476c5",
                p,
            ),
        ));
    }
    for (i, (what, m)) in docs.iter().enumerate() {
        let dir = scratch(&format!("ok-{i}"));
        let r: Result<(), Box<dyn std::error::Error>> = write_matrix_json(&dir, m);
        if let Err(e) = r {
            panic!("{what}: refused a complete /3 document: {e}");
        }
        assert_eq!(entries(&dir), vec!["matrix.json".to_string()], "{what}");
        let text = std::fs::read_to_string(dir.join("matrix.json")).unwrap();
        let back: ResultMatrix = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("{what}: written file does not read back: {e}"));
        assert_eq!(
            serde_json::to_value(&back).unwrap(),
            serde_json::to_value(m).unwrap(),
            "{what}: written document differs"
        );
        let raw: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(raw["schema"], json!(MATRIX_SCHEMA_VERSION), "{what}");
        assert!(raw["prover_profile"].is_string(), "{what}: profile");
        assert!(raw["regressions"].is_array(), "{what}: regressions");
        std::fs::remove_dir_all(&dir).ok();
    }
}

/// Review B5, decision restrict (C15): every document that is not a complete `/3`, starting with
/// `ResultMatrix::new(..)`, is refused with an error, and the output directory stays empty.
#[test]
fn csk003_s8b1_b5_writer_refuses_incomplete_documents_and_writes_nothing() {
    let mut failures = Vec::new();
    let cases = incomplete();
    for (i, (what, m)) in cases.iter().enumerate() {
        let dir = scratch(&format!("refuse-{i}"));
        let r: Result<(), Box<dyn std::error::Error>> = write_matrix_json(&dir, m);
        let left = entries(&dir);
        if r.is_ok() {
            failures.push(format!("{what}: written (not refused); dir now {left:?}"));
        } else if !left.is_empty() {
            failures.push(format!("{what}: refused but wrote {left:?}"));
        }
        std::fs::remove_dir_all(&dir).ok();
    }
    assert!(
        failures.is_empty(),
        "{} of {} incomplete documents not refused cleanly:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

/// Review B5 "writes nothing" (C10, C15): a refusal does not create a missing output directory,
/// and leaves an existing `matrix.json` from an earlier run byte-identical (no open-then-check
/// truncation, no partial write).
#[test]
fn csk003_s8b1_b5_refusal_creates_nothing_and_keeps_an_existing_matrix_json() {
    let parent = scratch("keep");
    let missing = parent.join("not-created");
    let r: Result<(), Box<dyn std::error::Error>> = write_matrix_json(&missing, &new_v2());
    assert!(r.is_err(), "ResultMatrix::new(..) written to a missing dir");
    assert!(!missing.exists(), "refusal created {}", missing.display());

    let before = b"{\"sentinel\": \"earlier run, must survive a refused write\"}\n";
    let mut failures = Vec::new();
    for (what, m) in incomplete() {
        std::fs::write(parent.join("matrix.json"), before).unwrap();
        let r: Result<(), Box<dyn std::error::Error>> = write_matrix_json(&parent, &m);
        let after = std::fs::read(parent.join("matrix.json")).unwrap();
        if r.is_ok() {
            failures.push(format!("{what}: written over the earlier matrix.json"));
        } else if after != before {
            failures.push(format!(
                "{what}: refused but changed the earlier matrix.json"
            ));
        }
        if entries(&parent) != vec!["matrix.json".to_string()] {
            failures.push(format!("{what}: left extra files {:?}", entries(&parent)));
        }
    }
    std::fs::remove_dir_all(&parent).ok();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Body of the top-level `fn <name>(` in `src`, up to the first line that is exactly `}`.
fn fn_body<'a>(src: &'a str, name: &str) -> &'a str {
    let needle = format!("fn {name}(");
    let start = src
        .find(&needle)
        .unwrap_or_else(|| panic!("runcmd.rs has no `fn {name}(`"));
    let end = src[start..]
        .find("\n}\n")
        .map(|e| start + e + 3)
        .unwrap_or(src.len());
    &src[start..end]
}

/// Review B5 (C15), source text: `run` writes `matrix.json` only through `write_matrix_json`. The
/// literal `"matrix.json"` appears in `runcmd.rs` only inside `write_matrix_json`'s body, and
/// `run`'s body calls it. Limit: this reads source; a path built another way (a constant, a
/// `format!`) would pass it. The behavioural guard is the two tests above.
#[test]
fn csk003_s8b1_b5_run_reaches_matrix_json_only_through_the_guard() {
    let run = fn_body(RUNCMD_RS, "run");
    assert!(
        run.contains("write_matrix_json("),
        "runcmd::run does not call write_matrix_json"
    );
    let writer = fn_body(RUNCMD_RS, "write_matrix_json");
    let total = RUNCMD_RS.matches("\"matrix.json\"").count();
    let inside = writer.matches("\"matrix.json\"").count();
    assert!(inside >= 1, "write_matrix_json does not name matrix.json");
    assert_eq!(
        total, inside,
        "runcmd.rs names \"matrix.json\" outside write_matrix_json ({total} total, {inside} inside)"
    );
}
