// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2a, pins side, library part: `check_regressions` checks every `regressions[]`
//! row of a matrix against the pins it is given (CONTRACT "S8b-2 design decision", "Checks", part
//! S8b-2a, `crates/zkd-report/tests/`; SPEC 3.4 "Regression-row checks in `zkd report`", SPEC 2.4
//! "Pinned combined value", SPEC 3.3 "Regression expectations", SPEC 5a).
//!
//! Written from CONTRACT.md and SPEC.md before the implementation. Until S8b-2a lands this file
//! fails to compile, and only because these items do not exist yet:
//!
//! ```text
//! // crates/zkd-report/src/lib.rs
//! pub fn check_regressions(
//!     m: &ResultMatrix, forgeries: &ForgeryPins, combined: &[(&str, &str)],
//! ) -> Result<()>;                 // Err's Display names the failing row's field
//! // crates/zkd-core/src/pins.rs: ForgeryPins (serde Deserialize, deny_unknown_fields), as in
//! // crates/zkd-core/tests/forgery_pins_loader.rs
//! ```
//!
//! What the tests expect (SPEC 3.4): for every row, (1) `artefact_id` is the `id` of an artefact
//! in `forgeries` and `source_rev` is that artefact's `rev`; (2) `artefact_sha256` equals the
//! `combined` value for that `artefact_id`, and an id with no `combined` entry is refused;
//! (3) `verifier` is in that artefact's `publish_verdicts_for`; (4) `expected` equals
//! `expected_for_regression(verifier, artefact_id)` (SPEC 3.3), and a pair with no table row is
//! refused. `verdict`, `reject_kind`, `detail` and the costs are not checked here (a verdict that
//! differs from `expected` is a violation that `report.md` lists, S8b-2b; it is not a refusal).
//! Comparisons are exact: no case folding, no prefix match, no "in any artefact" lookup.
//!
//! The error message must contain the failing field's name: `artefact_id`, `source_rev`,
//! `artefact_sha256` (also for an artefact with no combined value, which is the SPEC 2.4 hash
//! rule), `verifier` (publication rule) or `expected`.
//!
//! # Synthetic pins (AC8)
//! Every pins table here is synthetic: artefact id `pr38_libra_forged` (so the SPEC 3.3 table
//! applies), a made-up 40-hex `rev` and a made-up combined value. The control test asserts at run
//! time that both differ from the committed `rev` and the SPEC 2.4 value, so an implementation that
//! ignores its arguments and reads the embedded pins fails the control. No real artefact hash is
//! written in this file; the real values are read at run time only to prove that difference and
//! for the "embedded pins" test. No forgery bytes are read or produced (C18); no network.
//!
//! Bug classes guarded (ENGINEERING section 6; review items A6, A7 and C3 from the S8a reviews):
//! - C7 (published forgeries kept as named regressions): a row naming an artefact, source rev or
//!   artefact hash that is not the pinned one is rendered as if it were the pinned regression; or
//!   the check ignores its arguments and trusts the embedded pins; or it matches across artefacts.
//! - C18 / G-OUTREACH (publication rule, review A7 and C3): a row for a verifier outside the
//!   artefact's `publish_verdicts_for` (`perch_zk`, `nethermind_main`, or one only another
//!   artefact publishes) reaches `report.md`.
//! - C9 / review A6 (expectations from SPEC 3.3): a row whose `expected` was flipped, so a
//!   regression accept on the fixed pin would read as "as expected".
//! - C10 (strict comparison at the boundary): case-folded, prefix or near-miss ids and hashes.

use serde_json::{Value, json};
use sik_zkd_core::matrix::{Expectation, RegressionRow, ResultMatrix};
use sik_zkd_core::pins::ForgeryPins;
use sik_zkd_core::verifier::VerifierId;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::check_regressions;
use std::path::{Path, PathBuf};

const ARTEFACT_ID: &str = "pr38_libra_forged";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
const FIXED: &str = "nethermind_pr38";
/// Synthetic pinned `rev` (40 lower-case hex; not the committed rev, checked at run time).
const SYN_REV: &str = "0123456789abcdef0123456789abcdef01234567";
/// Synthetic `demonstrated_against` (40 lower-case hex).
const SYN_DEMO: &str = "76543210fedcba9876543210fedcba9876543210";
/// Synthetic combined value (64 lower-case hex; not the SPEC 2.4 value, checked at run time).
const SYN_COMBINED: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
/// A second synthetic artefact, for cross-artefact confusion tests.
const OTHER_ID: &str = "synthetic_other_artefact";
const OTHER_REV: &str = "89abcdef0123456789abcdef0123456789abcdef";
const OTHER_COMBINED: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
/// Synthetic per-file SHA-256s of the synthetic artefact (role order: proof, public_inputs, vk).
const SYN_FILE_SHA: [&str; 3] = [
    "1111111111111111111111111111111111111111111111111111111111111111",
    "2222222222222222222222222222222222222222222222222222222222222222",
    "3333333333333333333333333333333333333333333333333333333333333333",
];
const OTHER_FILE_SHA: [&str; 3] = [
    "4444444444444444444444444444444444444444444444444444444444444444",
    "5555555555555555555555555555555555555555555555555555555555555555",
    "6666666666666666666666666666666666666666666666666666666666666666",
];
const FIELDS: [&str; 5] = [
    "artefact_id",
    "source_rev",
    "artefact_sha256",
    "verifier",
    "expected",
];

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One synthetic artefact entry in the `forgeries.json` shape (SPEC 2.4).
fn artefact(id: &str, rev: &str, publish: &[&str], file_sha: [&str; 3], dir: &str) -> Value {
    json!({
        "id": id,
        "repo": "https://github.com/example/synthetic",
        "rev": rev,
        "demonstrated_against": SYN_DEMO,
        "publish_verdicts_for": publish,
        "files": [
            {"role": "proof", "path": format!("{dir}/proof"), "sha256": file_sha[0]},
            {"role": "public_inputs", "path": format!("{dir}/public_inputs"), "sha256": file_sha[1]},
            {"role": "vk", "path": format!("{dir}/vk"), "sha256": file_sha[2]},
        ],
    })
}

fn pins_of(artefacts: Vec<Value>) -> ForgeryPins {
    let doc = json!({
        "schema": "zkd-pins-forgeries/1",
        "checked_on": "2026-12-07",
        "artefacts": artefacts,
    });
    serde_json::from_value(doc).expect("precondition: synthetic pins parse as ForgeryPins")
}

fn syn_artefact(publish: &[&str]) -> Value {
    artefact(
        ARTEFACT_ID,
        SYN_REV,
        publish,
        SYN_FILE_SHA,
        "synthetic/forged",
    )
}

fn other_artefact(publish: &[&str]) -> Value {
    artefact(
        OTHER_ID,
        OTHER_REV,
        publish,
        OTHER_FILE_SHA,
        "synthetic/other",
    )
}

/// The synthetic base pins: one artefact `pr38_libra_forged`, both PR #38 ids published.
fn syn_pins() -> ForgeryPins {
    pins_of(vec![syn_artefact(&[VULNERABLE, FIXED])])
}

const SYN_COMBINED_TABLE: [(&str, &str); 1] = [(ARTEFACT_ID, SYN_COMBINED)];

/// A regression row that passes against the synthetic pins: SPEC 3.3 expectation for `verifier`.
fn row(verifier: &str) -> Value {
    let expected = if verifier == VULNERABLE {
        "accept"
    } else {
        "reject"
    };
    json!({
        "verifier": verifier,
        "artefact_id": ARTEFACT_ID,
        "artefact_sha256": SYN_COMBINED,
        "source_rev": SYN_REV,
        "expected": expected,
        "verdict": expected,
        "reject_kind": null,
        "detail": "synthetic",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// A valid `/3` matrix holding `rows` (same shape as the locked `matrix_v3*.rs` documents).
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
            "repo": "https://github.com/example/synthetic",
            "rev": SYN_REV,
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

fn matrix(doc: &Value) -> ResultMatrix {
    serde_json::from_str(&doc.to_string())
        .unwrap_or_else(|e| panic!("precondition: test matrix parses ({e}): {doc}"))
}

/// The two published rows in a given order: `vulnerable_first` puts the vulnerable control's row
/// at index 0.
fn both_rows(vulnerable_first: bool) -> Vec<Value> {
    if vulnerable_first {
        vec![row(VULNERABLE), row(FIXED)]
    } else {
        vec![row(FIXED), row(VULNERABLE)]
    }
}

/// Which published row a mutation applies to.
#[derive(Clone, Copy, Debug)]
enum Target {
    Vulnerable,
    Fixed,
}

/// For each target row and each order (so the changed row is once at index 0 and once at
/// index 1), applies `mutate` to that row only and returns the documents.
fn mutated(target: Target, mutate: &dyn Fn(&mut Value)) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for vulnerable_first in [true, false] {
        let mut rows = both_rows(vulnerable_first);
        let idx = match (target, vulnerable_first) {
            (Target::Vulnerable, true) | (Target::Fixed, false) => 0,
            (Target::Vulnerable, false) | (Target::Fixed, true) => 1,
        };
        mutate(&mut rows[idx]);
        out.push((format!("{target:?} row at index {idx}"), v3_doc(rows)));
    }
    out
}

/// Like [`mutated`], but the change is made on the parsed row, as a library caller of
/// `check_regressions` can. Used for values the matrix parser already refuses in a file (S8b-1:
/// `expected` `none` in a regression row, upper-case or short hex), which `check_regressions` must
/// still refuse when a program builds the row itself.
fn parsed_mutated(
    target: Target,
    mutate: &dyn Fn(&mut RegressionRow),
) -> Vec<(String, ResultMatrix)> {
    mutated(target, &|_| {})
        .into_iter()
        .map(|(where_, doc)| {
            let mut m = matrix(&doc);
            let want = match target {
                Target::Vulnerable => VerifierId::NethermindPr38Vulnerable,
                Target::Fixed => VerifierId::NethermindPr38,
            };
            let rows = m.regressions.as_mut().expect("/3 rows");
            let i = rows
                .iter()
                .position(|r| r.verifier == want)
                .expect("target row");
            mutate(&mut rows[i]);
            (format!("{where_} (set on the parsed row)"), m)
        })
        .collect()
}

/// Checks that `check_regressions` refuses `m` and that the error names one of `fields`, the
/// fields whose check fails in that case (one field when the case isolates a single check; two
/// when two checks fail and the order of the checks is the Implementer's). Returns a failure
/// description instead of panicking, so one run lists every miss.
fn expect_refused(
    m: &ResultMatrix,
    pins: &ForgeryPins,
    combined: &[(&str, &str)],
    fields: &[&str],
    why: &str,
) -> Option<String> {
    assert!(fields.iter().all(|f| FIELDS.contains(f)));
    match check_regressions(m, pins, combined) {
        Ok(()) => Some(format!("{why}: accepted")),
        Err(e) => {
            let msg = e.to_string();
            (!fields.iter().any(|f| msg.contains(f)))
                .then(|| format!("{why}: refused, but the error names none of {fields:?}: {msg}"))
        }
    }
}

fn report(failures: Vec<String>, what: &str) {
    assert!(
        failures.is_empty(),
        "{what}: {} miss(es): {failures:#?}",
        failures.len()
    );
}

/// The committed `rev` of `pr38_libra_forged`, read at run time.
fn real_rev() -> String {
    let p = kit_root().join("pins/zk-diff-harness/forgeries.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(p).expect("read forgeries.json"))
        .expect("forgeries.json is JSON");
    v["artefacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == json!(ARTEFACT_ID))
        .expect("pr38_libra_forged pinned")["rev"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The SPEC 2.4 combined value of `pr38_libra_forged`, read at run time (never written here).
fn real_combined() -> String {
    let spec = std::fs::read_to_string(kit_root().join("docs/zk-diff-harness/SPEC.md"))
        .expect("read SPEC.md");
    let marker = format!("**Value.** `{ARTEFACT_ID}`: `");
    let line = spec
        .lines()
        .find(|l| l.contains(&marker))
        .unwrap_or_else(|| panic!("SPEC 2.4 has no line with {marker:?}"));
    let rest = &line[line.find(&marker).unwrap() + marker.len()..];
    rest[..rest.find('`').expect("closing backtick")].to_string()
}

/// Replaces the hex digit at `i` with a different one (stays lower-case hex, same length).
fn flip_hex(s: &str, i: usize) -> String {
    let mut b = s.as_bytes().to_vec();
    b[i] = if b[i] == b'0' { b'1' } else { b'0' };
    String::from_utf8(b).unwrap()
}

/// Control (C7): with synthetic pins, both published rows pass in either order and with every
/// verdict value (the check does not judge verdicts). The synthetic rev and combined value differ
/// from the committed ones, so code that reads the embedded pins instead of its arguments fails
/// here.
#[test]
fn csk003_s8b2a_control_synthetic_pins_pass() {
    assert_ne!(
        real_rev(),
        SYN_REV,
        "synthetic rev must differ from the committed rev"
    );
    assert!(
        real_combined() != SYN_COMBINED,
        "synthetic combined value must differ from SPEC 2.4"
    );
    let pins = syn_pins();
    for vulnerable_first in [true, false] {
        let m = matrix(&v3_doc(both_rows(vulnerable_first)));
        check_regressions(&m, &pins, &SYN_COMBINED_TABLE).unwrap_or_else(|e| {
            panic!("control (vulnerable first: {vulnerable_first}) refused: {e}")
        });
    }
    for verdict in ["accept", "reject", "crash", "unsupported"] {
        let mut rows = both_rows(true);
        for r in &mut rows {
            r["verdict"] = json!(verdict);
        }
        let m = matrix(&v3_doc(rows));
        check_regressions(&m, &pins, &SYN_COMBINED_TABLE).unwrap_or_else(|e| {
            panic!("control with verdict {verdict} on both rows refused (verdicts are not a pin check): {e}")
        });
    }
    // Extra pins entries do not disturb the lookup.
    let two = pins_of(vec![
        other_artefact(&[VULNERABLE]),
        syn_artefact(&[VULNERABLE, FIXED]),
    ]);
    let combined = [(OTHER_ID, OTHER_COMBINED), (ARTEFACT_ID, SYN_COMBINED)];
    let m = matrix(&v3_doc(both_rows(true)));
    check_regressions(&m, &two, &combined)
        .unwrap_or_else(|e| panic!("control with a second pinned artefact refused: {e}"));
}

/// Control (SPEC 3.4): a `/2` matrix (no rows) and a `/3` matrix with `regressions: []` pass,
/// even with an empty combined table.
#[test]
fn csk003_s8b2a_v2_and_empty_regressions_pass() {
    let pins = syn_pins();
    let v2 = ResultMatrix::new("2026-11-08", "t", "ddc327e");
    check_regressions(&v2, &pins, &SYN_COMBINED_TABLE)
        .unwrap_or_else(|e| panic!("a /2 matrix has no rows and must pass: {e}"));
    check_regressions(&v2, &pins, &[])
        .unwrap_or_else(|e| panic!("a /2 matrix must pass with an empty combined table: {e}"));
    let empty = matrix(&v3_doc(vec![]));
    check_regressions(&empty, &pins, &SYN_COMBINED_TABLE)
        .unwrap_or_else(|e| panic!("regressions: [] must pass: {e}"));
    check_regressions(&empty, &pins, &[])
        .unwrap_or_else(|e| panic!("regressions: [] must pass with an empty combined table: {e}"));
}

/// C7: rows carrying the committed rev and the SPEC 2.4 combined value (read at run time) are
/// refused against synthetic pins. Code that checks against the embedded pins passes them.
#[test]
fn csk003_s8b2a_checks_its_arguments_not_the_embedded_pins() {
    let pins = syn_pins();
    let (rev, combined) = (real_rev(), real_combined());
    let mut failures = Vec::new();
    for target in [Target::Vulnerable, Target::Fixed] {
        for (field, value) in [("source_rev", &rev), ("artefact_sha256", &combined)] {
            for (where_, doc) in mutated(target, &|r| r[field] = json!(value)) {
                let m = matrix(&doc);
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &SYN_COMBINED_TABLE,
                    &[field],
                    &format!("{where_}: committed {field}"),
                ));
            }
        }
    }
    report(failures, "embedded pins used instead of the arguments");
}

/// C7, C10: `artefact_id` not pinned (near misses of the pinned id; and the pinned id itself when
/// `forgeries` lacks it although `combined` has it, which isolates the id lookup from the
/// combined-value and SPEC 3.3 checks).
#[test]
fn csk003_s8b2a_artefact_id_not_pinned_refused() {
    let pins = syn_pins();
    let mut failures = Vec::new();
    for target in [Target::Vulnerable, Target::Fixed] {
        for id in [
            "pr38_libra_forged_v2",
            "PR38_LIBRA_FORGED",
            "pr38_libra_forge",
            OTHER_ID,
        ] {
            for (where_, doc) in mutated(target, &|r| r["artefact_id"] = json!(id)) {
                let m = matrix(&doc);
                let combined = [(ARTEFACT_ID, SYN_COMBINED), (id, SYN_COMBINED)];
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &combined,
                    // No SPEC 3.3 row for the near-miss id either.
                    &["artefact_id", "expected"],
                    &format!("{where_}: artefact_id {id:?}"),
                ));
            }
        }
        // forgeries pins only another artefact (same rev and publish list); combined has ours.
        let only_other = pins_of(vec![artefact(
            OTHER_ID,
            SYN_REV,
            &[VULNERABLE, FIXED],
            OTHER_FILE_SHA,
            "synthetic/other",
        )]);
        let combined = [(ARTEFACT_ID, SYN_COMBINED), (OTHER_ID, SYN_COMBINED)];
        for (where_, doc) in mutated(target, &|_| {}) {
            let m = matrix(&doc);
            failures.extend(expect_refused(
                &m,
                &only_other,
                &combined,
                &["artefact_id"],
                &format!("{where_}: {ARTEFACT_ID} absent from forgeries"),
            ));
        }
    }
    report(failures, "artefact_id not pinned");
}

/// C7, C10: `source_rev` is not the pinned `rev` of that artefact: a one-digit change at the
/// first and last position, the artefact's `demonstrated_against`, another artefact's rev, upper
/// case, and 7- and 39-character prefixes (the last two set on the parsed row, as a library caller
/// can; the matrix parser already refuses them in a file).
#[test]
fn csk003_s8b2a_source_rev_not_pinned_rev_refused() {
    let pins = pins_of(vec![
        syn_artefact(&[VULNERABLE, FIXED]),
        other_artefact(&[VULNERABLE, FIXED]),
    ]);
    let combined = [(ARTEFACT_ID, SYN_COMBINED), (OTHER_ID, OTHER_COMBINED)];
    let mut failures = Vec::new();
    for target in [Target::Vulnerable, Target::Fixed] {
        for rev in [
            flip_hex(SYN_REV, 0),
            flip_hex(SYN_REV, 39),
            SYN_DEMO.to_string(),
            OTHER_REV.to_string(),
        ] {
            for (where_, doc) in mutated(target, &|r| r["source_rev"] = json!(rev)) {
                let m = matrix(&doc);
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &combined,
                    &["source_rev"],
                    &format!("{where_}: source_rev {rev}"),
                ));
            }
        }
        for rev in [
            SYN_REV.to_uppercase(),
            SYN_REV[..7].to_string(),
            SYN_REV[..39].to_string(),
        ] {
            for (where_, m) in parsed_mutated(target, &|r| r.source_rev = rev.clone()) {
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &combined,
                    &["source_rev"],
                    &format!("{where_}: source_rev {rev:?}"),
                ));
            }
        }
    }
    report(failures, "source_rev not the pinned rev");
}

/// C7, C10: `artefact_sha256` is not the combined value: one-digit changes at the first and last
/// position, the placeholder `"5a"` x 32 of the locked render tests, a per-file SHA-256 of the same
/// artefact (file hash taken for the combined hash), another artefact's combined value, upper case
/// and a 63-character prefix (the last two set on the parsed row).
#[test]
fn csk003_s8b2a_artefact_sha256_not_combined_value_refused() {
    let pins = pins_of(vec![
        syn_artefact(&[VULNERABLE, FIXED]),
        other_artefact(&[VULNERABLE, FIXED]),
    ]);
    let combined = [(ARTEFACT_ID, SYN_COMBINED), (OTHER_ID, OTHER_COMBINED)];
    let mut failures = Vec::new();
    let mut bad: Vec<String> = vec![
        flip_hex(SYN_COMBINED, 0),
        flip_hex(SYN_COMBINED, 63),
        "5a".repeat(32),
        OTHER_COMBINED.to_string(),
    ];
    bad.extend(SYN_FILE_SHA.iter().map(|s| s.to_string()));
    for target in [Target::Vulnerable, Target::Fixed] {
        for h in &bad {
            for (where_, doc) in mutated(target, &|r| r["artefact_sha256"] = json!(h)) {
                let m = matrix(&doc);
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &combined,
                    &["artefact_sha256"],
                    &format!("{where_}: artefact_sha256 {h}"),
                ));
            }
        }
        for h in [SYN_COMBINED.to_uppercase(), SYN_COMBINED[..63].to_string()] {
            for (where_, m) in parsed_mutated(target, &|r| r.artefact_sha256 = h.clone()) {
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &combined,
                    &["artefact_sha256"],
                    &format!("{where_}: artefact_sha256 {h:?}"),
                ));
            }
        }
    }
    report(failures, "artefact_sha256 not the combined value");
}

/// C7 (SPEC 2.4 fail-closed rule, user 2026-12-07): the artefact is pinned in `forgeries` but has
/// no entry in `combined`: an empty table, a table for another artefact only, and a table whose id
/// differs only in case or by a trailing space. The rows are otherwise the passing base.
#[test]
fn csk003_s8b2a_artefact_absent_from_combined_refused() {
    let pins = syn_pins();
    let upper = ARTEFACT_ID.to_uppercase();
    let spaced = format!("{ARTEFACT_ID} ");
    let tables: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("empty combined table", vec![]),
        ("other artefact only", vec![(OTHER_ID, SYN_COMBINED)]),
        ("id in upper case", vec![(upper.as_str(), SYN_COMBINED)]),
        (
            "id with trailing space",
            vec![(spaced.as_str(), SYN_COMBINED)],
        ),
    ];
    let mut failures = Vec::new();
    for (what, table) in &tables {
        for target in [Target::Vulnerable, Target::Fixed] {
            for (where_, doc) in mutated(target, &|_| {}) {
                let m = matrix(&doc);
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    table,
                    &["artefact_sha256"],
                    &format!("{where_}: {what}"),
                ));
            }
        }
    }
    report(failures, "artefact with no pinned combined value");
}

/// C18 / G-OUTREACH (review A7, C3; SPEC 5a): a row for a verifier outside the artefact's
/// `publish_verdicts_for` is refused. First `perch_zk` and `nethermind_main` with every
/// `expected` value (set on the parsed row, so `none` is included); then the publication check alone: pins that publish only one PR #38 id
/// refuse the other id's row although SPEC 3.3 has a row for it, also when another pinned
/// artefact does publish that id (no lookup in the union of the lists).
#[test]
fn csk003_s8b2a_unpublished_verifier_refused() {
    let mut failures = Vec::new();
    let pins = syn_pins();
    for target in [Target::Vulnerable, Target::Fixed] {
        for v in [VerifierId::PerchZk, VerifierId::NethermindMain] {
            for e in [Expectation::Accept, Expectation::Reject, Expectation::None] {
                for (where_, m) in parsed_mutated(target, &|r| {
                    r.verifier = v;
                    r.expected = e;
                }) {
                    failures.extend(expect_refused(
                        &m,
                        &pins,
                        &SYN_COMBINED_TABLE,
                        // No SPEC 3.3 row for these verifiers either.
                        &["verifier", "expected"],
                        &format!("{where_}: verifier {}, expected {e:?}", v.key()),
                    ));
                }
            }
        }
    }
    let combined = [(ARTEFACT_ID, SYN_COMBINED), (OTHER_ID, OTHER_COMBINED)];
    for (published, refused, target) in [
        (VULNERABLE, FIXED, Target::Fixed),
        (FIXED, VULNERABLE, Target::Vulnerable),
    ] {
        let narrowed = [
            pins_of(vec![syn_artefact(&[published])]),
            pins_of(vec![
                syn_artefact(&[published]),
                other_artefact(&[VULNERABLE, FIXED]),
            ]),
            pins_of(vec![
                other_artefact(&[VULNERABLE, FIXED]),
                syn_artefact(&[published]),
            ]),
        ];
        for (k, p) in narrowed.iter().enumerate() {
            for (where_, doc) in mutated(target, &|_| {}) {
                let m = matrix(&doc);
                failures.extend(expect_refused(
                    &m,
                    p,
                    &combined,
                    &["verifier"],
                    &format!(
                        "{where_}: pins variant {k} publish only {published}, row for {refused}"
                    ),
                ));
            }
        }
    }
    report(failures, "verifier outside publish_verdicts_for");
}

/// C9 / review A6: `expected` flipped on either row (vulnerable `reject` or `none`; fixed
/// `accept` or `none`), each in both row positions, set on the parsed row (the matrix parser
/// already refuses `none` in a file).
#[test]
fn csk003_s8b2a_expected_not_spec_3_3_refused() {
    let pins = syn_pins();
    let mut failures = Vec::new();
    for (target, bad) in [
        (Target::Vulnerable, [Expectation::Reject, Expectation::None]),
        (Target::Fixed, [Expectation::Accept, Expectation::None]),
    ] {
        for e in bad {
            for (where_, m) in parsed_mutated(target, &|r| r.expected = e) {
                failures.extend(expect_refused(
                    &m,
                    &pins,
                    &SYN_COMBINED_TABLE,
                    &["expected"],
                    &format!("{where_}: expected {e:?}"),
                ));
            }
        }
    }
    report(failures, "expected differs from SPEC 3.3");
}

/// C9, C18: the whole (verifier, expected) domain on one row, both positions, every known verifier
/// id x `accept`/`reject`/`none` (set on the parsed row), with the synthetic pins publishing every known id (so only the
/// SPEC 3.3 rule decides): every pair other than (`nethermind_pr38_vulnerable`, `accept`) and
/// (`nethermind_pr38`, `reject`) is refused. A pair off the SPEC 3.3 table is refused too.
#[test]
fn csk003_s8b2a_every_verifier_expected_pair_off_spec_refused() {
    let all: Vec<&str> = VerifierId::KNOWN.iter().map(|v| v.key()).collect();
    let pins = pins_of(vec![syn_artefact(&all)]);
    let mut failures = Vec::new();
    for v in VerifierId::KNOWN {
        for e in [Expectation::Accept, Expectation::Reject, Expectation::None] {
            let allowed = matches!(
                (v, e),
                (VerifierId::NethermindPr38Vulnerable, Expectation::Accept)
                    | (VerifierId::NethermindPr38, Expectation::Reject)
            );
            if allowed {
                continue;
            }
            for target in [Target::Vulnerable, Target::Fixed] {
                for (where_, m) in parsed_mutated(target, &|r| {
                    r.verifier = v;
                    r.expected = e;
                }) {
                    if check_regressions(&m, &pins, &SYN_COMBINED_TABLE).is_ok() {
                        failures.push(format!("{where_}: ({}, {e:?}) accepted", v.key()));
                    }
                }
            }
        }
    }
    report(failures, "(verifier, expected) pairs off SPEC 3.3");
}
