// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2a, review fix round, item E2 of `work/CSK-003/REVIEW-S8b2a.md` (user
//! 2026-12-07): `zkd report` renders both outputs in memory before it creates the output
//! directory (SPEC 3.4: on refusal "no directory created, no file written"; CONTRACT "S8b-2
//! design decision", `Cmd::Report`: "render both outputs to memory; only then create the output
//! directory and write both files").
//!
//! Every refusal in `report_regression_checks.rs` fails inside the regression-row checks, before
//! rendering. This file covers the other refusal path: a `/3` matrix that passes the row checks
//! (`regressions: []`) but that the renderer refuses (a wrong evidence notice; a wrong G-ZK
//! status line). `zkd report` must exit `1` and the output directory, a not-yet-existing path,
//! must not exist afterwards.
//!
//! Bug class guarded (ENGINEERING section 6): write-before-check (SPEC 3.4; review E2): the
//! output directory is created before rendering fails, for example `create_dir_all` moved above
//! `to_markdown`, which leaves an empty directory behind on a refused matrix.
//!
//! Uses only the `zkd` binary and the public matrix shape. No artefact hash, per-file or
//! combined, is written or read here (AC8); no forgery bytes (C18); no network; no `zkd run`.
//! Scratch files live under `.cache/zk-diff-harness/test-scratch/` (gitignored), one directory per
//! test and process.

use serde_json::{Value, json};
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIXED: &str = "nethermind_pr38";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh scratch directory under `.cache/zk-diff-harness/test-scratch/`.
fn scratch(name: &str) -> PathBuf {
    let d = kit_root()
        .join(".cache/zk-diff-harness/test-scratch")
        .join(format!("csk003-s8b2a-e2-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("create scratch dir");
    d
}

fn report(input: &Path, out_dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zkd"))
        .args([
            "report",
            "--input",
            input.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .current_dir(kit_root())
        .output()
        .expect("run zkd")
}

/// A `/3` matrix with no regression rows (so the row checks pass) and the given header lines.
fn v3_doc(notice: &str, gate_status: &str) -> Value {
    json!({
        "schema": "zkd-result-matrix/3",
        "generated_on": "2026-12-07",
        "notice": notice,
        "gate_status": gate_status,
        "toolchain": "nargo 1.0.0-beta.11, bb 0.87.0",
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": "oz",
        "verifiers": [{
            "verifier": FIXED,
            "repo": "https://github.com/example/synthetic",
            "rev": "0123456789abcdef0123456789abcdef01234567",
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
        "regressions": [],
    })
}

/// Control: the same matrix with the right notice and status renders (exit 0, both files), so
/// the refusals below come from the changed header line, not from the matrix shape.
#[test]
fn csk003_s8b2a_e2_control_valid_header_renders() {
    let dir = scratch("control");
    let input = dir.join("m.json");
    std::fs::write(&input, v3_doc(EVIDENCE_NOTICE, G_ZK_STATUS).to_string()).unwrap();
    let out_dir = dir.join("not-yet").join("out");
    let out = report(&input, &out_dir);
    assert_eq!(
        out.status.code(),
        Some(0),
        "control: exit {:?}, stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    for f in ["report.md", "report.json"] {
        assert!(out_dir.join(f).is_file(), "control: {f} not written");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Write-before-check (SPEC 3.4, review E2): a `/3` matrix with `regressions: []` and a wrong
/// notice or G-ZK status passes the row checks but fails rendering. `zkd report` exits 1, and the
/// output directory (and its not-yet-existing parent) does not exist afterwards.
#[test]
fn csk003_s8b2a_e2_render_refusal_creates_no_out_dir() {
    let dir = scratch("render-refusal");
    let wrong_notice = format!("{EVIDENCE_NOTICE} (edited)");
    let cases = [
        ("notice changed", v3_doc(&wrong_notice, G_ZK_STATUS)),
        ("notice empty", v3_doc("", G_ZK_STATUS)),
        ("gate_status empty", v3_doc(EVIDENCE_NOTICE, "")),
    ];
    let mut failures = Vec::new();
    for (n, (label, doc)) in cases.into_iter().enumerate() {
        let input = dir.join(format!("m{n}.json"));
        std::fs::write(&input, doc.to_string()).unwrap();
        let parent = dir.join(format!("not-yet-{n}"));
        let out_dir = parent.join("out");
        assert!(!parent.exists(), "precondition: {parent:?} must not exist");
        let out = report(&input, &out_dir);
        if out.status.code() != Some(1) {
            failures.push(format!(
                "{label}: exit {:?}, expected 1; stderr: {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        if out_dir.exists() {
            failures.push(format!("{label}: output directory {out_dir:?} created"));
        }
        if parent.exists() {
            failures.push(format!("{label}: parent directory {parent:?} created"));
        }
    }
    assert!(
        failures.is_empty(),
        "render refusal: {} miss(es): {failures:#?}",
        failures.len()
    );
    let _ = std::fs::remove_dir_all(dir);
}
