// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2b, review fix round: `REVIEW-S8b2b.md` G2 (test gap) and G1 (a violating
//! cell's `detail` and case name in the `## Violations` section). CONTRACT.md, S8b-2b row of the
//! Steps table (amended 2026-12-08) and the "Checks" item "Added 2026-12-08 ... Written and locked
//! before the G1 code change"; approved by the user 2026-12-08.
//!
//! Written from CONTRACT.md, REVIEW-S8b2b.md, SPEC 3.3 and 3.4 and the locked
//! `tests/matrix_v3_refusals.rs` (A1), before the G1 code change and without reading the
//! implementation. A locked file cannot import another, so the A1 payloads and the A1 line model
//! (`md_lines`, `kind`, `escaped`, `unescaped_pipes`, `mark_code`, `code_mask`, `signature`,
//! `words`) are copied here unchanged from `matrix_v3_refusals.rs`.
//!
//! The document: a `/3` matrix with one clean positive cell, one violating negative cell (expected
//! `reject`, observed `crash`, so the cell is not compared with `bb` and its case name stays out of
//! the disagreement table, which is S10's) and two regression rows, one matching its expectation
//! and one violating it (expected `reject`, observed `crash`). Both tables of the `## Violations`
//! section are present. One field at a time is set to each payload: the violating row's
//! `artefact_id` and `detail`, and the violating cell's `detail` and negative case name; each with
//! the violating row at index 0 and at index 1.
//!
//! For each payload, compared with the same document holding the harmless two-marker baseline in
//! that field:
//! - `report.md` has the same number of lines, where a line ends at LF, CRLF or a lone CR
//!   (`str::lines()` alone does not split on a lone CR, review G2);
//! - every line keeps its structure: block kind, count of unescaped `|` (the table's cell count)
//!   and count of `<!--` outside code spans (A1's `signature`);
//! - both marker words are still in `report.md` (the value is not dropped or replaced, C7);
//! - exactly one line is `## Violations`, and the next `## ` line after it is the baseline's;
//! - no line of `report.md`, trimmed, equals `None recorded.` (review C1: the document has
//!   violations, so a "None recorded." line is always a fake);
//! - every line holding a marker word is a table line of the `## Violations` section or of the
//!   regression family table.
//!
//! A payload the matrix parser refuses, or that both renderers refuse, counts as passing, as in
//! A1, provided the baseline renders; each test prints the refused payloads on stderr so the red
//! and green logs record them. One renderer failing alone is a half report and fails. Before the
//! payloads run, each test checks that its baseline renders, shows the field's marker words on a
//! table line of the `## Violations` section, and itself passes the checks above, so a renderer
//! that drops the field, or that refuses everything, cannot pass.
//!
//! Limits (CONTRACT "What these checks cannot catch", G2 line): this models Markdown, it does not
//! render it; the payload list is fixed.
//!
//! Bug classes guarded (ENGINEERING section 6; C1 and G1/G2 are review ids, not crypto rules):
//! - C10 (strict handling at every boundary, here the `report.md` output boundary): a field
//!   written with only `|` escaped, only line breaks joined, or not escaped at all adds a line, a
//!   heading, a table row or cell, or an HTML comment to the report.
//! - C7 (published forgeries kept as named regressions): a violating row or cell is altered,
//!   hidden or moved under another heading on its way to `report.md`.
//! - Review C1 (misleading clean summary): a field prints a fake "None recorded." line under
//!   Violations, the G1 shape.
//!
//! All data is synthetic. `artefact_sha256` is the placeholder `"5a"` x 32 and `source_rev` the
//! public pinned rev, as in the locked tests; no artefact hash is written here (AC8). No forgery
//! bytes are read or produced (C18); no network; no `zkd run`.

use serde_json::{Value, json};
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::{to_json, to_markdown};

const ARTEFACT_ID: &str = "pr38_libra_forged";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
const FIXED: &str = "nethermind_pr38";
/// The pinned source rev of the artefact (SPEC 2.4); public, also in the locked tests.
const SOURCE_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
const VIOLATIONS: &str = "## Violations";
/// The heading of the regression family table starts with this (SPEC 3.4, section 5a).
const FAMILY_PREFIX: &str = "## Regression family";
const NONE_LINE: &str = "None recorded.";

const MARK_A: &str = "QXMKA";
const MARK_B: &str = "QXMKB";
/// Harmless baseline value for a field: both marker words, no Markdown syntax (A1).
const BASELINE: &str = "QXMKA QXMKB";
/// The A1 payloads, copied unchanged from the locked `matrix_v3_refusals.rs` (`PAYLOADS`).
const A1_PAYLOADS: [&str; 26] = [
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
/// G1's own shape (REVIEW-S8b2b.md): a marker word, a break, `None recorded.`, a blank line, a
/// `## ` heading holding the other marker word; once with LF and once with lone CR breaks.
const G1_PAYLOADS: [&str; 2] = [
    "QXMKA\nNone recorded.\n\n## QXMKB",
    "QXMKA\rNone recorded.\r\r## QXMKB",
];

fn payloads() -> Vec<&'static str> {
    A1_PAYLOADS
        .iter()
        .chain(G1_PAYLOADS.iter())
        .copied()
        .collect()
}

/// The field a test varies.
#[derive(Clone, Copy, Debug)]
enum Field {
    /// The violating regression row's `artefact_id`.
    RowArtefactId,
    /// The violating regression row's `detail`.
    RowDetail,
    /// The violating cell's `detail`.
    CellDetail,
    /// The violating cell's negative case name (`{"negative": <name>}`).
    CellCaseName,
}

fn row(verifier: &str, expected: &str, verdict: &str) -> Value {
    json!({
        "verifier": verifier,
        "artefact_id": ARTEFACT_ID,
        "artefact_sha256": "5a".repeat(32),
        "source_rev": SOURCE_REV,
        "expected": expected,
        "verdict": verdict,
        "reject_kind": if verdict == "reject" { json!("invalid_input") } else { Value::Null },
        "detail": "synthetic row detail",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// The `/3` document. `violating_row_at` is the index (0 or 1) of the violating row; the other
/// index holds the vulnerable control's matching row. The cells are a clean positive cell (index
/// 0) and the violating negative cell (index 1).
fn doc(violating_row_at: usize) -> Value {
    let matching = row(VULNERABLE, "accept", "accept");
    let violating = row(FIXED, "reject", "crash");
    let rows = if violating_row_at == 0 {
        vec![violating, matching]
    } else {
        vec![matching, violating]
    };
    json!({
        "schema": "zkd-result-matrix/3",
        "generated_on": "2026-12-08",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": "nargo 1.0.0-beta.11, bb 0.87.0",
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": "oz",
        "verifiers": [{
            "verifier": FIXED,
            "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
            "rev": SOURCE_REV,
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
                "verdict": "crash",
                "reject_kind": null,
                "detail": "synthetic cell detail",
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
        "regressions": rows,
    })
}

/// `doc(violating_row_at)` with `field` set to `value`.
fn doc_with(field: Field, violating_row_at: usize, value: &str) -> Value {
    let mut d = doc(violating_row_at);
    match field {
        Field::RowArtefactId => d["regressions"][violating_row_at]["artefact_id"] = json!(value),
        Field::RowDetail => d["regressions"][violating_row_at]["detail"] = json!(value),
        Field::CellDetail => d["cells"][1]["detail"] = json!(value),
        Field::CellCaseName => d["cells"][1]["case"] = json!({ "negative": value }),
    }
    d
}

enum Outcome {
    /// Parse error, or both renderers returned an error.
    Refused,
    /// Both renderers succeeded: the `report.md` text.
    Rendered(String),
    /// Exactly one renderer succeeded.
    Half(String),
}

/// `zkd report`'s path: read with serde, then render Markdown and JSON (as A1).
fn outcome(doc: &Value) -> Outcome {
    let Ok(m) = serde_json::from_str::<ResultMatrix>(&doc.to_string()) else {
        return Outcome::Refused;
    };
    match (to_markdown(&m), to_json(&m)) {
        (Ok(md), Ok(_)) => Outcome::Rendered(md),
        (Err(_), Err(_)) => Outcome::Refused,
        (md, js) => Outcome::Half(format!(
            "to_markdown ok: {}, to_json ok: {}",
            md.is_ok(),
            js.is_ok()
        )),
    }
}

// ---- A1 line model, copied unchanged from the locked `matrix_v3_refusals.rs` ----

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

// ---- end of the copied A1 line model ----

fn has_marker(line: &str) -> bool {
    let w = words(line);
    w.contains(&MARK_A) || w.contains(&MARK_B)
}

fn is_h2(line: &str) -> bool {
    line.trim_start().starts_with("## ")
}

/// Indices of the `## Violations` lines (trimmed equality).
fn violations_headings(lines: &[String]) -> Vec<usize> {
    (0..lines.len())
        .filter(|&i| lines[i].trim() == VIOLATIONS)
        .collect()
}

/// The index range of the section after heading line `at`: up to the next `## ` line, or the end.
fn section_after(lines: &[String], at: usize) -> std::ops::Range<usize> {
    let end = (at + 1..lines.len())
        .find(|&i| is_h2(&lines[i]))
        .unwrap_or(lines.len());
    at + 1..end
}

/// The next `## ` line after the (single) `## Violations` line, if any.
fn heading_after_violations(lines: &[String]) -> Option<String> {
    let at = violations_headings(lines)[0];
    let r = section_after(lines, at);
    lines.get(r.end).cloned()
}

/// The checks of the contract that need no baseline. Returns the failures, empty if none.
fn standalone_failures(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let vh = violations_headings(lines);
    if vh.len() != 1 {
        out.push(format!(
            "{} lines read `{VIOLATIONS}` (want exactly 1)",
            vh.len()
        ));
        return out;
    }
    let viol = section_after(lines, vh[0]);
    let family: Vec<std::ops::Range<usize>> = (0..lines.len())
        .filter(|&i| lines[i].trim_start().starts_with(FAMILY_PREFIX))
        .map(|i| section_after(lines, i))
        .collect();
    for (i, l) in lines.iter().enumerate() {
        if l.trim() == NONE_LINE {
            out.push(format!(
                "line {i} reads {NONE_LINE:?} although the document has violations (review C1)"
            ));
        }
        if has_marker(l) {
            let in_table = kind(l) == "table";
            let in_place = viol.contains(&i) || family.iter().any(|r| r.contains(&i));
            if !(in_table && in_place) {
                out.push(format!(
                    "line {i} holds a marker word but is not a table line of `{VIOLATIONS}` or \
                     the regression family table (kind {}): {l:?}",
                    kind(l)
                ));
            }
        }
    }
    out
}

/// Checks the baseline, then each payload, for `field` with the violating row at index 0 and 1.
/// Panics with every failure found.
fn check_field(field: Field) {
    let mut failures = Vec::new();
    let mut refused = Vec::new();
    for at in 0..2 {
        let base_md = match outcome(&doc_with(field, at, BASELINE)) {
            Outcome::Rendered(md) => md,
            Outcome::Refused => panic!("{field:?} (violating row at {at}): baseline refused"),
            Outcome::Half(h) => {
                panic!("{field:?} (violating row at {at}): baseline half report ({h})")
            }
        };
        let base_lines = md_lines(&base_md);
        // Preconditions: the baseline passes the standalone checks and shows the field's markers
        // on a table line of the Violations section.
        let pre = standalone_failures(&base_lines);
        assert!(
            pre.is_empty(),
            "{field:?} (violating row at {at}): baseline fails: {pre:?}\n{base_md}"
        );
        let viol = section_after(&base_lines, violations_headings(&base_lines)[0]);
        assert!(
            viol.clone().any(|i| {
                let w = words(&base_lines[i]);
                kind(&base_lines[i]) == "table" && w.contains(&MARK_A) && w.contains(&MARK_B)
            }),
            "{field:?} (violating row at {at}): precondition: the baseline shows the field on a \
             table line of `{VIOLATIONS}`\n{base_md}"
        );
        let base_next = heading_after_violations(&base_lines);

        for p in payloads() {
            let why = format!("{field:?} (violating row at {at}) = {p:?}");
            let md = match outcome(&doc_with(field, at, p)) {
                Outcome::Refused => {
                    refused.push(why);
                    continue;
                }
                Outcome::Half(h) => {
                    failures.push(format!("{why}: half report ({h})"));
                    continue;
                }
                Outcome::Rendered(md) => md,
            };
            let lines = md_lines(&md);
            if lines.len() != base_lines.len() {
                failures.push(format!(
                    "{why}: report.md has {} lines, baseline {} (a line break got through; LF, \
                     CRLF and lone CR count)",
                    lines.len(),
                    base_lines.len()
                ));
            } else {
                for (i, (b, l)) in base_lines.iter().zip(&lines).enumerate() {
                    if signature(b) != signature(l) {
                        failures.push(format!(
                            "{why}: line {i} structure {:?} -> {:?}: {l:?}",
                            signature(b),
                            signature(l)
                        ));
                    }
                }
            }
            let w = words(&md);
            if !w.contains(&MARK_A) || !w.contains(&MARK_B) {
                failures.push(format!("{why}: report.md lost a marker word"));
            }
            for f in standalone_failures(&lines) {
                failures.push(format!("{why}: {f}"));
            }
            if violations_headings(&lines).len() == 1 {
                let next = heading_after_violations(&lines);
                if next != base_next {
                    failures.push(format!(
                        "{why}: the `## ` line after `{VIOLATIONS}` is {next:?}, baseline \
                         {base_next:?}"
                    ));
                }
            }
        }
    }
    eprintln!(
        "{field:?}: {} payload documents refused by the parser or both renderers (counted as \
         passing, as in A1): {refused:#?}",
        refused.len()
    );
    assert!(
        failures.is_empty(),
        "{field:?}: {} unsafe renders:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// G2: the violating regression row's `artefact_id` cannot change the structure of `report.md`
/// (the row table under Violations and the regression family table). Expected to pass before G1
/// and guard it: a raw `artefact_id` fails here. Bug classes: C10, C7, review C1.
#[test]
fn s8b2b_g2_violating_row_artefact_id_cannot_change_report_md_structure() {
    check_field(Field::RowArtefactId);
}

/// G2: the violating regression row's `detail` cannot change the structure of `report.md`,
/// lone CR included. Expected to pass before G1 and guard it: an escaper that only joins lines
/// fails here. Bug classes: C10, C7, review C1.
#[test]
fn s8b2b_g2_violating_row_detail_cannot_change_report_md_structure() {
    check_field(Field::RowDetail);
}

/// G1: the violating cell's `detail` in the `## Violations` section cannot add a line, a fake
/// "None recorded." or a heading. Fails before the G1 fix (only `|` escaped). Bug classes: C10,
/// C7, review C1.
#[test]
fn s8b2b_g1_violating_cell_detail_cannot_change_report_md_structure() {
    check_field(Field::CellDetail);
}

/// G1: the violating cell's negative case name in the `## Violations` section cannot change the
/// structure of `report.md`. Fails before the G1 fix (written as is). Bug classes: C10, C7,
/// review C1.
#[test]
fn s8b2b_g1_violating_cell_case_name_cannot_change_report_md_structure() {
    check_field(Field::CellCaseName);
}
