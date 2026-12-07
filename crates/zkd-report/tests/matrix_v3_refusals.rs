// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC9, step S8a fix round: review rows A1-A4 of `work/CSK-003/REVIEW-S8a.md`.
//!
//! Written from REVIEW-S8a.md, CONTRACT.md (AC9 and the S8a review lines), SPEC 3.3, 3.4, 5a and
//! 10 (I4) and `schemas/zk-diff-harness/result-matrix.schema.json`, before reading the fix. Same
//! public API and the same "refused" rule as the locked `tests/matrix_v3.rs`: a document is
//! refused when `serde_json::from_str::<ResultMatrix>` fails, or when both `to_markdown` and
//! `to_json` return an error. One renderer failing alone is a half report and fails every test
//! here. Every refusal test first checks that the unmodified document renders, so a reader that
//! refuses everything cannot pass.
//!
//! - A1 (C10, C7): no string in a `/3` regression row (`artefact_id`, `artefact_sha256`,
//!   `source_rev`, `detail`) can change the structure of `report.md`: no extra line (LF, CRLF or a
//!   lone CR), no new heading, list, quote, rule or table row, no extra unescaped `|` (a new table
//!   cell), no `<!--` outside a code span (an HTML comment hiding the rest of the report), no
//!   word leaving a code span the field is shown in, and no other word on the line moving into or
//!   out of a code span. The check compares each payload's render with the render of a harmless
//!   baseline value in the same field, line by line, so it asserts structure and not one escaping
//!   scheme. Refusing the document is also accepted (the schema already limits the hash and rev to
//!   hex). When the payload renders, `report.json` keeps it unchanged and `report.md` still shows
//!   its marker words (a row is not silently altered, C7).
//! - A2 (C10, C9): a regression row with `expected` `none` is refused (schema: `accept` or
//!   `reject`; SPEC 3.3 regression table); a row missing any SPEC 3.4 field is refused, including
//!   the nullable `reject_kind`, `cpu_instructions` and `memory_bytes`; an explicit `null` there
//!   stays valid and is written back as `null`. A cell may still expect `none` (control).
//! - A3 (C7, C15): with `regressions: []`, the lines `report.md` adds compared with a render that
//!   has rows say that this file or matrix has no regression rows, and claim neither a run nor a
//!   result.
//! - A4 (C15, C10, I4): coverage of refusal branches that exist. A `/2` file carrying
//!   `prover_profile`, `regressions` or the `/3`-only verifier id `nethermind_pr38_vulnerable` (in
//!   `verifiers[]` or `cells[]`) is refused; an unknown `schema` is refused; a `/3` (and `/2`) file
//!   whose `notice` or `gate_status` differs from the `sik_zkd_core` constants is refused by both
//!   renderers.
//!
//! Choices made here where the spec gives no wording, reported to the Lead:
//! - A1: line kinds are told apart by their first characters (CommonMark block starts), and code
//!   spans are found with the CommonMark backtick-run rule, per table cell on table rows (GFM
//!   splits cells before inline parsing). This is a small model, not a full Markdown parser; the
//!   crate has no Markdown dev-dependency and adding one is out of this step's scope.
//! - A1: a `|` counts as escaped only after an odd number of backslashes (CommonMark escaping).
//!   cmark-gfm treats any `\|` as escaped, so escaping `|` without escaping `\` passes on GitHub
//!   but not on renderers that follow CommonMark; this test asks for the portable form.
//! - A1: a backtick in a value shown as plain text may format that value's own words as code;
//!   it may not change the code-span context of any other word on the line.
//! - A1: marker words must still appear in `report.md`; replacing a whole value with a fixed
//!   placeholder would fail this test.
//! - A3: the "no rows" line must contain "regression", a negation (`no`, `none`, `zero`, `0`,
//!   `not`), `row` or `rows`, and `file` or `matrix`; the added lines must not use the words
//!   `run`, `ran`, `runs`, `replayed`, `executed`, `found`, `nothing`, `pass`, `passed`, `clean`,
//!   `succeeded`, even in a negated sentence.
//! - A4: a `/2` file with `prover_profile: null` is not tested either way, because the locked test
//!   allows `to_json` to write `null` there for `/2`, and that output must stay readable.
//!
//! Values are synthetic. `artefact_sha256` is a placeholder, not the artefact's hash (AC8). No
//! forgery bytes are read or produced here (C18).

use serde_json::{Value, json};
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::{to_json, to_markdown};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const V2: &str = "zkd-result-matrix/2";
const V3: &str = "zkd-result-matrix/3";
const ARTEFACT_ID: &str = "pr38_libra_forged";
/// The pinned source rev of the artefact (SPEC 2.4); public.
const SOURCE_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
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
/// sha256 of the 2026-11-08 run's `matrix.json` (AC12; same value as the locked test).
const V2_MATRIX_SHA256: &str = "efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

/// A minimal valid `/3` matrix with both published regression rows (SPEC 3.3 expectations); the
/// same document as the locked test's `v3_doc`.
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
        "regressions": [row(VULNERABLE, "accept", "accept"), fixed],
    })
}

/// A minimal valid `/2` matrix: the `/3` document without its `/3` additions (SPEC 3.4).
fn v2_doc() -> Value {
    let mut d = v3_doc("oz");
    let o = d.as_object_mut().unwrap();
    o.remove("prover_profile");
    o.remove("regressions");
    o.insert("schema".into(), json!(V2));
    o.insert("toolchain".into(), json!("nargo 1.0.0-beta.11, bb 0.87.0"));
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

/// The historical 2026-11-08 `/2` `matrix.json`, found by its sha256 (as in the locked test).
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
        "precondition: the historical file is /2"
    );
    v
}

enum Outcome {
    /// Parse error, or both renderers returned an error.
    Refused,
    /// Both renderers succeeded: `report.md` text and the parsed `report.json`.
    Rendered(String, Value),
    /// Exactly one renderer succeeded.
    Half(String),
}

/// `zkd report`'s path: read with serde, then render Markdown and JSON.
fn outcome(doc: &Value) -> Outcome {
    let Ok(m) = serde_json::from_str::<ResultMatrix>(&doc.to_string()) else {
        return Outcome::Refused;
    };
    match (to_markdown(&m), to_json(&m)) {
        (Ok(md), Ok(js)) => {
            Outcome::Rendered(md, serde_json::from_str(&js).expect("to_json writes JSON"))
        }
        (Err(_), Err(_)) => Outcome::Refused,
        (md, js) => Outcome::Half(format!(
            "to_markdown ok: {}, to_json ok: {}",
            md.is_ok(),
            js.is_ok()
        )),
    }
}

fn assert_refused(doc: &Value, why: &str) {
    match outcome(doc) {
        Outcome::Refused => {}
        Outcome::Rendered(..) => panic!("{why}: not refused (both renderers succeeded)"),
        Outcome::Half(h) => panic!("{why}: half report, not refused ({h})"),
    }
}

fn assert_renders(doc: &Value, why: &str) -> (String, Value) {
    match outcome(doc) {
        Outcome::Rendered(md, js) => (md, js),
        Outcome::Refused => panic!("{why}: refused, but it is a valid matrix"),
        Outcome::Half(h) => panic!("{why}: half report ({h})"),
    }
}

/// Words of a line: runs of `[A-Za-z0-9_-]`, as in the locked test.
fn words(line: &str) -> Vec<&str> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// Markdown lines: CommonMark ends a line at LF, CRLF or a lone CR.
fn md_lines(md: &str) -> Vec<String> {
    md.replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(str::to_string)
        .collect()
}

/// Block kind of a line, from its first characters (CommonMark block starts, simplified).
fn kind(line: &str) -> &'static str {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() >= 4 || line.starts_with('\t') {
        return "indented";
    }
    let compact: String = t.chars().filter(|c| *c != ' ' && *c != '\t').collect();
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if t.is_empty() {
        "blank"
    } else if t.starts_with('#') {
        "heading"
    } else if t.starts_with('|') {
        "table"
    } else if t.starts_with('>') {
        "quote"
    } else if t.starts_with("```") || t.starts_with("~~~") {
        "fence"
    } else if compact.len() >= 3
        && ['-', '*', '_', '=']
            .iter()
            .any(|&c| compact.chars().all(|x| x == c))
    {
        "rule"
    } else if ["- ", "* ", "+ "].iter().any(|p| t.starts_with(p)) || t == "-" {
        "list"
    } else if digits > 0 && (t[digits..].starts_with(". ") || t[digits..].starts_with(") ")) {
        "olist"
    } else if t.starts_with('<') {
        "html"
    } else {
        "text"
    }
}

/// Whether the byte at `i` is preceded by an odd number of backslashes (escaped).
fn escaped(b: &[u8], i: usize) -> bool {
    b[..i].iter().rev().take_while(|&&c| c == b'\\').count() % 2 == 1
}

fn unescaped_pipes(line: &str) -> usize {
    let b = line.as_bytes();
    (0..b.len())
        .filter(|&i| b[i] == b'|' && !escaped(b, i))
        .count()
}

/// Marks bytes of `s` inside a CommonMark code span (a backtick run closed by the next run of the
/// same length; an unmatched run is literal; `\`` outside a span is literal).
fn mark_code(s: &[u8], mask: &mut [bool]) {
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'\\' && i + 1 < s.len() && s[i + 1].is_ascii_punctuation() {
            i += 2;
            continue;
        }
        if s[i] != b'`' {
            i += 1;
            continue;
        }
        let start = i;
        while i < s.len() && s[i] == b'`' {
            i += 1;
        }
        let n = i - start;
        let mut j = i;
        while j < s.len() {
            if s[j] == b'`' {
                let run = j;
                while j < s.len() && s[j] == b'`' {
                    j += 1;
                }
                if j - run == n {
                    mask[start..j].iter_mut().for_each(|m| *m = true);
                    i = j;
                    break;
                }
            } else {
                j += 1;
            }
        }
    }
}

/// Per byte of `line`: inside a code span or not. Table rows are split into cells first (GFM).
fn code_mask(line: &str) -> Vec<bool> {
    let b = line.as_bytes();
    let mut mask = vec![false; b.len()];
    if kind(line) == "table" {
        let mut start = 0;
        for i in 0..=b.len() {
            if i == b.len() || (b[i] == b'|' && !escaped(b, i)) {
                mark_code(&b[start..i], &mut mask[start..i]);
                start = i + 1;
            }
        }
    } else {
        mark_code(b, &mut mask);
    }
    mask
}

/// `(word, inside a code span)` for each occurrence in `line` of a word from `keep`.
fn word_contexts(line: &str, keep: &BTreeSet<&str>) -> Vec<(String, bool)> {
    let mask = code_mask(line);
    let b = line.as_bytes();
    let is_w = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'-';
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !is_w(b[i]) {
            i += 1;
            continue;
        }
        let s = i;
        while i < b.len() && is_w(b[i]) {
            i += 1;
        }
        let w = &line[s..i];
        if keep.contains(w) {
            out.push((w.to_string(), mask[s]));
        }
    }
    out
}

/// Structure of one line: block kind, unescaped `|` count, and the number of `<!--` outside code
/// spans (inside a code span that starts first, `<!--` is literal text in CommonMark).
fn signature(line: &str) -> (&'static str, usize, usize) {
    let mask = code_mask(line);
    let comments = line
        .match_indices("<!--")
        .filter(|(i, _)| !mask[*i])
        .count();
    (kind(line), unescaped_pipes(line), comments)
}

fn control_renders() {
    for p in ["oz", "nethermind"] {
        assert_renders(&v3_doc(p), &format!("control: valid /3 matrix ({p})"));
    }
}

const MARK_A: &str = "QXMKA";
const MARK_B: &str = "QXMKB";
/// Harmless baseline value for a field: both marker words, no Markdown syntax.
const BASELINE: &str = "QXMKA QXMKB";
/// Harmless payloads: marker words joined by Markdown syntax that would change the report's
/// structure if written raw. No forgery bytes, no secrets.
const PAYLOADS: [&str; 26] = [
    "QXMKA\nQXMKB",
    "QXMKA\r\nQXMKB",
    "QXMKA\rQXMKB",
    "QXMKA\n# QXMKB",
    "QXMKA\n\n## QXMKB",
    "# QXMKA QXMKB",
    "QXMKA\n| QXMKB | QXMKC |",
    "QXMKA\n|---|---|\nQXMKB",
    "QXMKA\n---\nQXMKB",
    "QXMKA\n===\nQXMKB",
    "- QXMKA QXMKB",
    "1. QXMKA QXMKB",
    "> QXMKA QXMKB",
    "QXMKA | QXMKB",
    "QXMKA\\| QXMKB",
    "QXMKA\\\\| QXMKB",
    "QXMKA QXMKB\\",
    "QXMKA <!-- QXMKB",
    "QXMKA <!-- QXMKB -->",
    "QXMKA\n<!-- QXMKB",
    "QXMKA`QXMKB",
    "QXMKA``QXMKB",
    "`QXMKA` QXMKB",
    "QXMKA ` | QXMKB",
    "QXMKA ``` QXMKB",
    "QXMKA\n```\nQXMKB",
];
const A1_FIELDS: [&str; 4] = ["artefact_id", "artefact_sha256", "source_rev", "detail"];

/// Review A1 (C10 strict parsing at every boundary; C7 regression rows not altered on the way to
/// `report.md`): no regression-row string can add a line, heading, list, quote, rule or table row,
/// split a table cell, open an HTML comment or move a word into or out of a code span.
#[test]
fn csk003_ac9_a1_regression_row_strings_cannot_change_report_md_structure() {
    control_renders();
    let mut failures = Vec::new();
    for r in 0..2 {
        for field in A1_FIELDS {
            let mut base_doc = v3_doc("oz");
            base_doc["regressions"][r][field] = json!(BASELINE);
            let base_md = match outcome(&base_doc) {
                Outcome::Rendered(md, _) => md,
                Outcome::Half(h) => panic!("regressions[{r}].{field} baseline: half report ({h})"),
                // A reader that refuses this field's harmless baseline must refuse every payload.
                Outcome::Refused => {
                    for p in PAYLOADS {
                        let mut d = v3_doc("oz");
                        d["regressions"][r][field] = json!(p);
                        assert_refused(&d, &format!("regressions[{r}].{field} = {p:?}"));
                    }
                    continue;
                }
            };
            let base_lines = md_lines(&base_md);
            for p in PAYLOADS {
                let why = format!("regressions[{r}].{field} = {p:?}");
                let mut d = v3_doc("oz");
                d["regressions"][r][field] = json!(p);
                let (md, js) = match outcome(&d) {
                    Outcome::Refused => continue,
                    Outcome::Half(h) => {
                        failures.push(format!("{why}: half report ({h})"));
                        continue;
                    }
                    Outcome::Rendered(md, js) => (md, js),
                };
                if js["regressions"][r][field] != json!(p) {
                    failures.push(format!("{why}: report.json changed the value"));
                }
                let lines = md_lines(&md);
                if lines.len() != base_lines.len() {
                    failures.push(format!(
                        "{why}: report.md has {} lines, baseline {} (a line break got through)",
                        lines.len(),
                        base_lines.len()
                    ));
                    continue;
                }
                if !words(&md).contains(&MARK_A) || !words(&md).contains(&MARK_B) {
                    failures.push(format!("{why}: report.md lost a marker word"));
                }
                for (i, (b, l)) in base_lines.iter().zip(&lines).enumerate() {
                    if signature(b) != signature(l) {
                        failures.push(format!(
                            "{why}: line {i} structure {:?} -> {:?}: {l:?}",
                            signature(b),
                            signature(l)
                        ));
                        continue;
                    }
                    let mut keep: BTreeSet<&str> = words(b).into_iter().collect();
                    if !keep.contains(MARK_A) {
                        continue;
                    }
                    // Words the payload itself adds (`-`, `1`, `---`) are not tracked: they may
                    // equal a word elsewhere on the row and would be counted twice.
                    for w in words(p) {
                        if w != MARK_A && w != MARK_B {
                            keep.remove(w);
                        }
                    }
                    // The field's own words may gain code formatting when the baseline shows them
                    // as plain text (a backtick in a plain cell formats only that cell); they must
                    // not leave a code span the baseline puts them in. Every other word keeps its
                    // context.
                    let base_ctx = word_contexts(b, &keep);
                    if !base_ctx.iter().any(|(w, code)| w == MARK_A && *code) {
                        keep.remove(MARK_A);
                        keep.remove(MARK_B);
                    }
                    if word_contexts(b, &keep) != word_contexts(l, &keep) {
                        failures.push(format!(
                            "{why}: line {i} moves a word into or out of a code span: {l:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} unsafe renders:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Review A2 and SPEC 3.3 regression table (C10, C9 schema enum): a regression row's `expected`
/// is `accept` or `reject`; `none` is refused in either row. A cell may still expect `none`.
#[test]
fn csk003_ac9_a2_regression_row_expected_none_is_refused() {
    control_renders();
    let mut cell_none = v3_doc("oz");
    cell_none["cells"][0]["expected"] = json!("none");
    assert_renders(&cell_none, "control: a cell expecting none");
    for r in 0..2 {
        let mut d = v3_doc("oz");
        d["regressions"][r]["expected"] = json!("none");
        assert_refused(&d, &format!("regressions[{r}].expected = none"));
    }
}

/// Review A2 and SPEC 3.4 (C10 no defaulted fields, C9 schema `required`): a regression row
/// missing any of its ten fields is refused, the nullable `reject_kind`, `cpu_instructions` and
/// `memory_bytes` included; an explicit `null` there renders and is written back as `null`.
#[test]
fn csk003_ac9_a2_regression_row_missing_a_field_is_refused_explicit_null_is_not() {
    control_renders();
    let mut failures = Vec::new();
    for r in 0..2 {
        for f in ROW_FIELDS {
            let mut d = v3_doc("oz");
            d["regressions"][r].as_object_mut().unwrap().remove(f);
            let why = format!("regressions[{r}] without `{f}`");
            match outcome(&d) {
                Outcome::Refused => {}
                Outcome::Rendered(..) => failures.push(format!("{why}: not refused")),
                Outcome::Half(h) => failures.push(format!("{why}: half report ({h})")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let nullable = ["cpu_instructions", "memory_bytes"];
    let mut cases: Vec<(usize, Vec<&str>)> = Vec::new();
    for r in 0..2 {
        for f in nullable {
            cases.push((r, vec![f]));
        }
        cases.push((r, nullable.to_vec()));
    }
    // Row 0 (accept) has no reject kind; null it explicitly with the costs too.
    cases.push((0, vec!["reject_kind"]));
    cases.push((0, vec!["reject_kind", "cpu_instructions", "memory_bytes"]));
    for (r, fs) in cases {
        let mut d = v3_doc("oz");
        for f in &fs {
            d["regressions"][r][*f] = Value::Null;
        }
        let why = format!("regressions[{r}] with explicit null {fs:?}");
        let (_, js) = assert_renders(&d, &why);
        for f in &fs {
            let obj = js["regressions"][r].as_object().expect("row object");
            assert_eq!(
                obj.get(*f),
                Some(&Value::Null),
                "{why}: report.json must write `{f}: null`"
            );
        }
    }
}

/// Review A3 (C7, C15): an empty `regressions` list is reported as "no rows in this file", not as
/// a run of the regression family and not as a clean result.
#[test]
fn csk003_ac9_a3_empty_regressions_says_no_rows_without_claiming_a_run() {
    const CLAIMS: [&str; 11] = [
        "run",
        "ran",
        "runs",
        "replayed",
        "executed",
        "found",
        "nothing",
        "pass",
        "passed",
        "clean",
        "succeeded",
    ];
    for p in ["oz", "nethermind"] {
        let (full_md, _) = assert_renders(&v3_doc(p), &format!("control ({p})"));
        let mut empty = v3_doc(p);
        empty["regressions"] = json!([]);
        let (md, js) = assert_renders(&empty, &format!("empty regressions ({p})"));
        assert_eq!(js["regressions"], json!([]), "report.json keeps []");
        assert!(
            !md.contains(ARTEFACT_ID),
            "empty list: report.md invents a row"
        );

        let full: BTreeSet<&str> = full_md.lines().collect();
        let added: Vec<&str> = md.lines().filter(|l| !full.contains(l)).collect();
        let says_no_rows = added.iter().any(|l| {
            let lower = l.to_ascii_lowercase();
            let w: BTreeSet<&str> = words(&lower).into_iter().collect();
            lower.contains("regression")
                && ["no", "none", "zero", "0", "not"]
                    .iter()
                    .any(|x| w.contains(x))
                && (w.contains("row") || w.contains("rows"))
                && (w.contains("file") || w.contains("matrix"))
        });
        assert!(
            says_no_rows,
            "({p}) report.md must say this file has no regression rows; lines added for []: {added:?}"
        );
        for l in &added {
            let lower = l.to_ascii_lowercase();
            for c in CLAIMS {
                assert!(
                    !words(&lower).contains(&c),
                    "({p}) empty-regressions text uses {c:?} (reads as a run or a result): {l:?}"
                );
            }
        }
    }
}

/// Review A4 and SPEC 3.4 (C15 versioned formats, C10): a `/2` file carrying a `/3`-only value
/// (`prover_profile`, `regressions`, or the verifier id `nethermind_pr38_vulnerable` in
/// `verifiers[]` or `cells[]`) is refused, for a synthetic `/2` file and the historical one.
#[test]
fn csk003_ac9_a4_v2_file_with_v3_only_values_is_refused() {
    let bases = [
        ("synthetic /2", v2_doc()),
        ("historical /2", historical_v2()),
    ];
    for (name, base) in &bases {
        assert_renders(base, &format!("control: {name} renders"));
        let mut variants: Vec<(String, Value)> = Vec::new();
        for p in ["oz", "nethermind"] {
            let mut d = base.clone();
            d["prover_profile"] = json!(p);
            variants.push((format!("prover_profile {p}"), d));
        }
        for (what, rows) in [
            ("regressions []", json!([])),
            (
                "regressions [fixed pin row]",
                json!([row("nethermind_pr38", "reject", "reject")]),
            ),
            (
                "regressions [vulnerable row]",
                json!([row(VULNERABLE, "accept", "accept")]),
            ),
        ] {
            let mut d = base.clone();
            d["regressions"] = rows;
            variants.push((what.to_string(), d));
        }
        let mut d = base.clone();
        d["verifiers"][0]["verifier"] = json!(VULNERABLE);
        variants.push(("verifiers[0].verifier vulnerable".into(), d));
        let mut d = base.clone();
        let mut rec = base["verifiers"][0].clone();
        rec["verifier"] = json!(VULNERABLE);
        d["verifiers"].as_array_mut().unwrap().push(rec);
        variants.push(("extra vulnerable verifier record".into(), d));
        let mut d = base.clone();
        d["cells"][0]["verifier"] = json!(VULNERABLE);
        variants.push(("cells[0].verifier vulnerable".into(), d));
        let mut d = base.clone();
        let last = d["cells"].as_array().unwrap().len() - 1;
        d["cells"][last]["verifier"] = json!(VULNERABLE);
        variants.push(("last cell's verifier vulnerable".into(), d));
        for (what, d) in variants {
            assert_refused(&d, &format!("{name} with {what}"));
        }
    }
}

/// Review A4 (C15 versioned formats, C10): an unknown or malformed `schema` is refused, on a `/3`
/// and a `/2` document, including version numbers 0, 1, 4, max-1 and max, near misses and
/// non-string values; a missing `schema` is refused.
#[test]
fn csk003_ac9_a4_unknown_schema_is_refused() {
    let mut bad: Vec<Value> = Vec::new();
    for n in [0u64, 1, 4, 5, 10, 20, u64::MAX - 1, u64::MAX] {
        bad.push(json!(format!("zkd-result-matrix/{n}")));
    }
    for s in [
        "",
        "zkd-result-matrix",
        "zkd-result-matrix/",
        "/3",
        "3",
        "zkd-result-matrix/3 ",
        " zkd-result-matrix/3",
        "zkd-result-matrix/3\n",
        "zkd-result-matrix/03",
        "zkd-result-matrix/3.0",
        "zkd-result-matrix/+3",
        "ZKD-RESULT-MATRIX/3",
        "zkd-result-matrix/2 ",
        "zkd-result-matrix/02",
        "zkd-report/3",
        "zkd-result-matrix/3/2",
    ] {
        bad.push(json!(s));
    }
    bad.extend([
        Value::Null,
        json!(3),
        json!(2),
        json!(true),
        json!([V3]),
        json!({ V3: null }),
        json!({ V2: null }),
    ]);
    for (name, base) in [("/3", v3_doc("oz")), ("/2", v2_doc())] {
        assert_renders(&base, &format!("control: {name} renders"));
        for s in &bad {
            let mut d = base.clone();
            d["schema"] = s.clone();
            assert_refused(&d, &format!("{name} document with schema {s}"));
        }
        let mut d = base.clone();
        d.as_object_mut().unwrap().remove("schema");
        assert_refused(&d, &format!("{name} document without schema"));
    }
}

/// Review A4, SPEC 3.4 "MUST refuse a matrix whose `notice` or `gate_status` differs" and I4 (C15,
/// G-ZK wording): a `/3` (and a `/2`) document with a changed, missing, swapped or non-string
/// notice or gate status is refused by `to_markdown` and `to_json` alike.
#[test]
fn csk003_ac9_a4_changed_notice_or_gate_status_is_refused_by_both_renderers() {
    let near = |s: &str| -> Vec<Value> {
        vec![
            json!(""),
            json!(format!("{s} ")),
            json!(format!(" {s}")),
            json!(format!("{s}\n")),
            json!(&s[..s.len() - 1]),
            json!(&s[1..]),
            json!(format!("{s}.")),
            json!(s.to_ascii_uppercase()),
            json!(s.to_ascii_lowercase()),
            Value::Null,
            json!([s]),
            json!({ s: null }),
            json!(0),
        ]
    };
    let mut notices = near(EVIDENCE_NOTICE);
    notices.push(json!(EVIDENCE_NOTICE.replace("not an audit", "an audit")));
    notices.push(json!(EVIDENCE_NOTICE.replace("not a proof", "a proof")));
    notices.push(json!(G_ZK_STATUS));
    let mut gates = near(G_ZK_STATUS);
    gates.push(json!(G_ZK_STATUS.replace("CLOSED", "OPEN")));
    gates.push(json!("G-ZK: OPEN"));
    gates.push(json!(EVIDENCE_NOTICE));

    for (name, base) in [
        ("/3 oz", v3_doc("oz")),
        ("/3 nethermind", v3_doc("nethermind")),
        ("/2", v2_doc()),
    ] {
        assert_renders(&base, &format!("control: {name} renders"));
        for (key, values) in [("notice", &notices), ("gate_status", &gates)] {
            for v in values {
                let mut d = base.clone();
                d[key] = v.clone();
                assert_refused(&d, &format!("{name} with {key} {v}"));
            }
            let mut d = base.clone();
            d.as_object_mut().unwrap().remove(key);
            assert_refused(&d, &format!("{name} without {key}"));
        }
        let mut swapped = base.clone();
        swapped["notice"] = json!(G_ZK_STATUS);
        swapped["gate_status"] = json!(EVIDENCE_NOTICE);
        assert_refused(
            &swapped,
            &format!("{name} with notice and gate status swapped"),
        );
    }
}
