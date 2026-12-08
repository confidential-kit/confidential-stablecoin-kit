// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2b, render side: `to_markdown` lists a regression row whose `verdict` differs
//! from its `expected` under Violations, and prints "None recorded." there only when no cell and no
//! row is a violation (CONTRACT "S8b-2 design decision", "Checks", part S8b-2b; review items A6,
//! report half, from `REVIEW-S8a.md` and C1 from `REVIEW-claims.md`; SPEC 3.3 "A regression row ...
//! is a violation in the same sense as a cell" and SPEC 3.4 "From CSK-003 step S8b-2b").
//!
//! Written from CONTRACT.md and SPEC.md before the implementation. The tests use only API that
//! exists at HEAD `63e8cc3` (`ResultMatrix` read with `serde_json` as `zkd report` does, and
//! `to_markdown`), so they compile before S8b-2b and fail at run time. They do not call the
//! optional `RegressionRow::is_violation()`: the contract leaves that helper to the Implementer.
//!
//! What the tests expect of `report.md` (format choices are noted where the contract leaves them
//! open):
//! - The Violations section is the lines after the one line that reads exactly `## Violations` (the
//!   heading at HEAD) up to the next line starting with `## `, or the end.
//! - A violating row is listed there as one line holding the artefact id and the verifier id as
//!   words, and the observed verdict (contract: "a line with the artefact id, the verifier and the
//!   observed verdict"). Words are runs of `[A-Za-z0-9_-]` after `\` and `` ` `` are removed, so
//!   `nethermind_pr38` and `nethermind_pr38_vulnerable` are different words, and Markdown escaping
//!   or a code span around an id does not matter. The observed verdict is matched without case as
//!   either its JSON name or the glyph the report already uses for it (`accept`, `reject`,
//!   `crash`/`CRASH`, `unsupported`/`n/a`). Columns, order, table or list shape are not fixed.
//! - A row whose `verdict` equals its `expected` has no line there naming its artefact id and its
//!   verifier.
//! - "None recorded." (the wording at HEAD) is a line of the Violations section exactly when no
//!   cell and no row is a violation; otherwise the string "None recorded" appears nowhere in
//!   `report.md`.
//! - A line break in a violating row's `detail` adds no line to `report.md`.
//! - `/2` documents (no `regressions`) render as before: the historical 2026-11-08 `matrix.json`
//!   renders to exactly the bytes `to_markdown` gives at HEAD `63e8cc3`, pinned below by SHA-256
//!   (measured by the Test author with `zkd report` at that HEAD). That is not the committed
//!   2026-11-08 `report.md`: S8a added the prover-profile and regression-family lines for `/2`, so
//!   today's rendering already differs from the file written in 2026-11.
//!
//! The domain is small and finite, so it is enumerated, not sampled: a row's `expected` is
//! `accept` or `reject` (the matrix parser refuses `none` for a row, SPEC 3.3), its `verdict` is
//! each of the four, at row index 0 and 1, each published verifier in each position, with the
//! cells clean or holding a violation.
//!
//! All data is synthetic. `artefact_sha256` is the placeholder `"5a"` x 32 and `source_rev` the
//! public pinned rev, as in the locked `matrix_v3.rs`; no real artefact hash is written here
//! (AC8). `to_markdown` does no pin check (SPEC 3.4), so none is needed. No forgery bytes are read
//! or produced (C18); no network; no `zkd run`.
//!
//! Bug classes guarded (ENGINEERING section 6; review items A6 and C1 are review numbers, not
//! crypto rules):
//! - C7 (published forgeries kept as named regressions) / review A6: a regression row that did not
//!   get its expected verdict, above all an `accept` of the forgery by the fixed pin or a `reject`
//!   by the vulnerable control (the regression test is not real), is shown only in the regression
//!   table and never reported as a violation; or only one row position or one verifier is checked.
//! - Review C1 (misleading clean summary): "Violations: None recorded." printed while a row
//!   violates, because the rule looks at cells only.
//! - C10 (output boundary): a `detail` line break splits a violation line, so a reader of
//!   `report.md` sees a broken or extra line.
//! - C15 (versioned result formats): the `/2` rendering changed by the `/3` row rule.

use serde_json::{Value, json};
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::to_markdown;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const ARTEFACT_ID: &str = "pr38_libra_forged";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
const FIXED: &str = "nethermind_pr38";
/// The pinned source rev of the artefact (SPEC 2.4); public, also in the locked `matrix_v3.rs`.
const SOURCE_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
const NONE_LINE: &str = "None recorded.";
const HEADING: &str = "## Violations";
const EXPECTED: [&str; 2] = ["accept", "reject"];
const VERDICTS: [&str; 4] = ["accept", "reject", "crash", "unsupported"];
/// sha256 of the 2026-11-08 run's `matrix.json` (AC12; also pinned in the locked `matrix_v3.rs`).
const V2_MATRIX_SHA256: &str = "efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127";
/// SHA-256 of `to_markdown` of the 2026-11-08 `/2` `matrix.json` at HEAD `63e8cc3` (16,439 bytes;
/// a hash of report text, not of any artefact). A later step that changes the `/2` rendering on
/// purpose changes this line with the user's approval (ENGINEERING section 5, `tests.lock`).
const V2_RENDER_SHA256_AT_63E8CC3: &str =
    "4ef6fd2eaa82cc982cbfc89deb835b0ef1479dbba9c954e89eb41c9ac1a5ee1d";
/// The cell used to make "a cell violation": its verifier appears in no row, so its line cannot be
/// mistaken for a row's.
const CELL_VERIFIER: &str = "perch_zk";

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
        "reject_kind": if verdict == "reject" { json!("invalid_input") } else { Value::Null },
        "detail": "",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// A positive `perch_zk` cell expecting `accept`; `violating` makes it observe `reject`.
fn cell(violating: bool) -> Value {
    json!({
        "verifier": CELL_VERIFIER,
        "circuit": "register",
        "proof_flavour": "ultra_keccak_zk",
        "case": "positive",
        "required_flavour": null,
        "input_sha256": "",
        "oracle_verdict": "accept",
        "expected": "accept",
        "verdict": if violating { "reject" } else { "accept" },
        "reject_kind": if violating { json!("invalid_input") } else { Value::Null },
        "detail": "",
        "cpu_instructions": 131_000_000u64,
        "memory_bytes": 5_300_000u64,
    })
}

fn header(schema: &str) -> Value {
    json!({
        "schema": schema,
        "generated_on": "2026-12-08",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": "nargo 1.0.0-beta.11, bb 0.87.0",
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "verifiers": [{
            "verifier": FIXED,
            "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
            "rev": SOURCE_REV,
            "licence": "MIT",
            "audit_status": "synthetic",
        }],
        "witness_hiding": [{
            "circuit": "register",
            "flavour": "ultra_keccak_zk",
            "proofs": 5,
            "distinct": 5,
            "mean_word_difference": 0.5,
            "matches_expectation": true,
        }],
    })
}

/// A `/3` matrix with one clean cell, plus one violating cell if `cell_violates`, and `rows`.
fn v3(cell_violates: bool, rows: Vec<Value>) -> Value {
    let mut d = header("zkd-result-matrix/3");
    d["prover_profile"] = json!("oz");
    let mut cells = vec![cell(false)];
    if cell_violates {
        cells.push(cell(true));
    }
    d["cells"] = json!(cells);
    d["regressions"] = json!(rows);
    d
}

/// A `/2` matrix (no `prover_profile`, no `regressions`) with the same cells as [`v3`].
fn v2(cell_violates: bool) -> Value {
    let mut d = header("zkd-result-matrix/2");
    let mut cells = vec![cell(false)];
    if cell_violates {
        cells.push(cell(true));
    }
    d["cells"] = json!(cells);
    d
}

/// `zkd report`'s path: read with serde, then render Markdown. Every document here is valid.
fn render(doc: &Value) -> String {
    let m: ResultMatrix = serde_json::from_str(&doc.to_string())
        .unwrap_or_else(|e| panic!("precondition: the document parses: {e}\n{doc:#}"));
    to_markdown(&m).unwrap_or_else(|e| panic!("precondition: the document renders: {e:?}"))
}

/// Lines of the Violations section: after the one `## Violations` line, up to the next `## `.
fn section(md: &str) -> Vec<&str> {
    let lines: Vec<&str> = md.lines().collect();
    let at: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == HEADING).collect();
    assert_eq!(
        at.len(),
        1,
        "report.md must have exactly one `{HEADING}` line:\n{md}"
    );
    lines[at[0] + 1..]
        .iter()
        .take_while(|l| !l.starts_with("## "))
        .copied()
        .collect()
}

/// Words of a line after `\` and `` ` `` are removed: runs of `[A-Za-z0-9_-]`.
fn words(line: &str) -> BTreeSet<String> {
    line.replace(['\\', '`'], "")
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// The ways the report may show an observed verdict: its JSON name or the existing glyph.
fn verdict_shown(line: &str, verdict: &str) -> bool {
    let l = line.replace(['\\', '`'], "").to_ascii_lowercase();
    let w = words(&l);
    match verdict {
        "accept" | "reject" => w.contains(verdict),
        "crash" => w.contains("crash"),
        "unsupported" => w.contains("unsupported") || l.contains("n/a"),
        other => panic!("unknown verdict {other}"),
    }
}

fn names_row(line: &str, verifier: &str) -> bool {
    let w = words(line);
    w.contains(ARTEFACT_ID) && w.contains(verifier)
}

fn row_listed(sec: &[&str], verifier: &str, verdict: &str) -> bool {
    sec.iter()
        .any(|l| names_row(l, verifier) && verdict_shown(l, verdict))
}

fn row_named(sec: &[&str], verifier: &str) -> bool {
    sec.iter().any(|l| names_row(l, verifier))
}

fn cell_listed(sec: &[&str]) -> bool {
    sec.iter().any(|l| {
        let w = words(l);
        w.contains(CELL_VERIFIER) && w.contains("register")
    })
}

/// "None recorded." is a line of the section, and the phrase appears nowhere else.
fn says_none(md: &str) -> bool {
    let sec = section(md);
    let in_section = sec.iter().filter(|l| l.trim() == NONE_LINE).count();
    let anywhere = md.matches("None recorded").count();
    assert!(
        anywhere == in_section && in_section <= 1,
        "\"None recorded\" must appear at most once, and only as the Violations line:\n{md}"
    );
    in_section == 1
}

fn is_violation(expected: &str, verdict: &str) -> bool {
    expected != verdict
}

/// Review C1 and A6: the fixed pin accepting the forgery (expected `reject`) is a row violation
/// with every cell clean. It is listed under Violations and "None recorded." is absent. Bug
/// classes: C7, review C1.
#[test]
fn s8b2b_fixed_pin_accept_alone_is_listed_and_none_recorded_is_absent() {
    let md = render(&v3(
        false,
        vec![
            row(VULNERABLE, "accept", "accept"),
            row(FIXED, "reject", "accept"),
        ],
    ));
    let sec = section(&md);
    assert!(
        row_listed(&sec, FIXED, "accept"),
        "the fixed pin's accept of the forgery is not listed under Violations:\n{md}"
    );
    assert!(
        !row_named(&sec, VULNERABLE),
        "a row that matched its expectation is listed under Violations:\n{md}"
    );
    assert!(
        !says_none(&md),
        "\"None recorded.\" printed while a regression row violates:\n{md}"
    );
}

/// Review A6 and SPEC 3.3 (D5): the vulnerable control rejecting the forgery (expected `accept`,
/// "the regression test is not real") is a row violation with every cell clean. Bug classes: C7,
/// review C1.
#[test]
fn s8b2b_vulnerable_control_reject_alone_is_listed_and_none_recorded_is_absent() {
    let md = render(&v3(
        false,
        vec![
            row(VULNERABLE, "accept", "reject"),
            row(FIXED, "reject", "reject"),
        ],
    ));
    let sec = section(&md);
    assert!(
        row_listed(&sec, VULNERABLE, "reject"),
        "the vulnerable control's reject is not listed under Violations:\n{md}"
    );
    assert!(
        !row_named(&sec, FIXED),
        "a row that matched its expectation is listed under Violations:\n{md}"
    );
    assert!(
        !says_none(&md),
        "\"None recorded.\" printed while a regression row violates:\n{md}"
    );
}

/// SPEC 3.3 "lists it under Violations with the cells": a row violation and a cell violation are
/// both listed. Bug classes: C7, review C1.
#[test]
fn s8b2b_row_and_cell_violations_are_both_listed() {
    let md = render(&v3(
        true,
        vec![
            row(VULNERABLE, "accept", "accept"),
            row(FIXED, "reject", "crash"),
        ],
    ));
    let sec = section(&md);
    assert!(
        row_listed(&sec, FIXED, "crash"),
        "row violation missing:\n{md}"
    );
    assert!(cell_listed(&sec), "cell violation missing:\n{md}");
    assert!(!row_named(&sec, VULNERABLE), "matching row listed:\n{md}");
    assert!(!says_none(&md), "\"None recorded.\" with violations:\n{md}");
}

/// Rows that match their expectation are not listed, and with clean cells the section says
/// "None recorded."; the same with `regressions: []`. Bug class: review C1 (a rule that never
/// prints "None recorded." for `/3`, or that lists every row, passes nothing here).
#[test]
fn s8b2b_matching_rows_and_clean_cells_print_none_recorded() {
    for (why, rows) in [
        (
            "both published rows as expected",
            vec![
                row(VULNERABLE, "accept", "accept"),
                row(FIXED, "reject", "reject"),
            ],
        ),
        (
            "fixed pin first",
            vec![
                row(FIXED, "reject", "reject"),
                row(VULNERABLE, "accept", "accept"),
            ],
        ),
        ("regressions: []", vec![]),
    ] {
        let md = render(&v3(false, rows));
        let sec = section(&md);
        assert!(says_none(&md), "{why}: no \"None recorded.\" line:\n{md}");
        assert!(
            !sec.iter().any(|l| words(l).contains(ARTEFACT_ID)),
            "{why}: a matching row is listed under Violations:\n{md}"
        );
    }
}

/// With only a cell violating (rows as expected), "None recorded." is absent and the cell is
/// listed. Passes at HEAD; it guards the S8b-2b change against dropping the cell rule. Bug class:
/// review C1.
#[test]
fn s8b2b_cell_violation_alone_hides_none_recorded() {
    let md = render(&v3(
        true,
        vec![
            row(VULNERABLE, "accept", "accept"),
            row(FIXED, "reject", "reject"),
        ],
    ));
    let sec = section(&md);
    assert!(cell_listed(&sec), "cell violation missing:\n{md}");
    assert!(
        !sec.iter().any(|l| words(l).contains(ARTEFACT_ID)),
        "matching row listed:\n{md}"
    );
    assert!(
        !says_none(&md),
        "\"None recorded.\" with a cell violation:\n{md}"
    );
}

/// The whole domain: each `expected` (`accept`, `reject`) against each `verdict` (`accept`,
/// `reject`, `crash`, `unsupported`) for the row at index 0 and the row at index 1, each published
/// verifier in each position, cells clean or violating (8 x 8 x 2 x 2 = 256 documents). A row is
/// listed with its observed verdict exactly when its verdict differs from its expected; "None
/// recorded." exactly when nothing violates. Bug classes: C7 (only index 0 checked, one verifier
/// checked, crash or unsupported not counted), review C1.
#[test]
fn s8b2b_every_verdict_against_every_expected_at_each_row_index() {
    let combos: Vec<(&str, &str)> = EXPECTED
        .iter()
        .flat_map(|&e| VERDICTS.iter().map(move |&v| (e, v)))
        .collect();
    assert_eq!(combos.len(), 8);
    let mut failures = Vec::new();
    for order in [[VULNERABLE, FIXED], [FIXED, VULNERABLE]] {
        for &(e0, v0) in &combos {
            for &(e1, v1) in &combos {
                for cell_violates in [false, true] {
                    let rows = vec![row(order[0], e0, v0), row(order[1], e1, v1)];
                    let md = render(&v3(cell_violates, rows));
                    let sec = section(&md);
                    let case = format!(
                        "[0] {} expected {e0} verdict {v0}; [1] {} expected {e1} verdict {v1}; \
                         cell violates: {cell_violates}",
                        order[0], order[1]
                    );
                    for (i, (verifier, e, v)) in [(order[0], e0, v0), (order[1], e1, v1)]
                        .into_iter()
                        .enumerate()
                    {
                        if is_violation(e, v) {
                            if !row_listed(&sec, verifier, v) {
                                failures.push(format!("{case}: row {i} not listed"));
                            }
                        } else if row_named(&sec, verifier) {
                            failures.push(format!("{case}: row {i} listed but matched"));
                        }
                    }
                    if cell_violates && !cell_listed(&sec) {
                        failures.push(format!("{case}: cell violation not listed"));
                    }
                    let want_none =
                        !cell_violates && !is_violation(e0, v0) && !is_violation(e1, v1);
                    if says_none(&md) != want_none {
                        failures.push(format!(
                            "{case}: \"None recorded.\" shown: {}, want {want_none}",
                            !want_none
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures over the 256 documents; first 12:\n{}",
        failures.len(),
        failures
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// A violating row's `detail` holding line breaks (LF, CRLF, CR) adds no line to `report.md`: the
/// rendering has as many lines as with each break replaced by a space, and every line holding the
/// detail's text also names the row. Bug class: C10 (output boundary), C7.
#[test]
fn s8b2b_violating_row_detail_line_break_adds_no_line() {
    let doc = |detail: &str| {
        let mut fixed = row(FIXED, "reject", "crash");
        fixed["detail"] = json!(detail);
        v3(false, vec![row(VULNERABLE, "accept", "accept"), fixed])
    };
    let broken = render(&doc("headmarker\nmidmarker\r\ntailmarker\rendmarker"));
    let flat = render(&doc("headmarker midmarker tailmarker endmarker"));
    let sec = section(&broken);
    assert!(
        row_listed(&sec, FIXED, "crash"),
        "precondition: the violating row is listed under Violations:\n{broken}"
    );
    assert_eq!(
        broken.lines().count(),
        flat.lines().count(),
        "a line break in `detail` added lines to report.md:\n{broken}"
    );
    for marker in ["midmarker", "tailmarker", "endmarker"] {
        for l in broken.lines().filter(|l| l.contains(marker)) {
            assert!(
                names_row(l, FIXED),
                "`detail` text {marker:?} on a line that does not name the row: {l:?}"
            );
        }
    }
}

/// `/2` documents have no rows, so the rule is the cell rule: clean cells print "None recorded.",
/// a violating cell is listed and hides it. Bug classes: C15, review C1.
#[test]
fn s8b2b_v2_documents_keep_the_cell_rule() {
    let md = render(&v2(false));
    assert!(
        says_none(&md),
        "/2 with clean cells: no \"None recorded.\":\n{md}"
    );
    let md = render(&v2(true));
    let sec = section(&md);
    assert!(cell_listed(&sec), "/2 cell violation missing:\n{md}");
    assert!(!says_none(&md), "/2 with a cell violation says none:\n{md}");
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run sha256sum (coreutils)");
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "sha256sum");
    String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

/// The historical 2026-11-08 `/2` run still renders to the bytes it renders to at HEAD `63e8cc3`
/// (pinned by hash). The run directory is found by the hash of its `matrix.json`, as the locked
/// `matrix_v3.rs` does. The run recorded no violation, so its Violations section says "None
/// recorded.". Bug classes: C15, review C1.
#[test]
fn s8b2b_historical_v2_rendering_is_unchanged() {
    let reports = kit_root().join("reports/zk-diff-harness");
    let dirs: Vec<PathBuf> = std::fs::read_dir(&reports)
        .expect("reports/zk-diff-harness")
        .map(|e| e.unwrap().path())
        .filter(|d| {
            let m = d.join("matrix.json");
            m.is_file() && sha256_file(&m) == V2_MATRIX_SHA256
        })
        .collect();
    assert_eq!(
        dirs.len(),
        1,
        "exactly one directory holds the /2 run: {dirs:?}"
    );
    let text = std::fs::read_to_string(dirs[0].join("matrix.json")).unwrap();
    let m: ResultMatrix = serde_json::from_str(&text).expect("the /2 file parses");
    let md = to_markdown(&m).expect("the /2 file renders");
    assert!(says_none(&md), "the /2 run recorded no violation:\n{md}");
    assert_eq!(
        sha256_hex(md.as_bytes()),
        V2_RENDER_SHA256_AT_63E8CC3,
        "the /2 rendering changed (length {} bytes; 16439 at 63e8cc3)",
        md.len()
    );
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
