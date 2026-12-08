// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2a, review fix round, item E1 of `work/CSK-003/REVIEW-S8b2a.md` (user
//! 2026-12-07): the "artefact" half of the SPEC 3.4 fourth row check. `expected` must equal the
//! SPEC 3.3 regression expectation for the row's verifier **and its artefact**; a (verifier,
//! artefact) pair with no SPEC 3.3 row is refused (CONTRACT "S8b-2 design decision": a pair with
//! no table row is refused; SPEC 3.3 "Regression expectations", SPEC 3.4 "Regression-row checks in
//! `zkd report`").
//!
//! Setting: synthetic pins with two fully pinned artefacts. Both are in `forgeries` with their own
//! rev, both have a `combined` value, and both publish `nethermind_pr38_vulnerable` and
//! `nethermind_pr38`. A row naming the second (synthetic) artefact with its own rev and combined
//! value therefore passes the first three checks (`artefact_id`/`source_rev`, `artefact_sha256`,
//! `verifier`); only the SPEC 3.3 lookup can refuse it, because SPEC 3.3 has rows for
//! `pr38_libra_forged` only. The refusal must name `expected` and none of the other four fields,
//! which shows that the first three checks passed.
//!
//! Bug class guarded (ENGINEERING section 6): C9 / review A6 (expectations from SPEC 3.3), with
//! C7 (published forgeries kept as named regressions): the expectation is looked up for a fixed
//! artefact id (for example `expected_for_regression(r.verifier, "pr38_libra_forged")`) or for
//! the verifier alone, so a regression row for an artefact that SPEC 3.3 says nothing about reads
//! as "as expected" in `report.md`.
//!
//! # Synthetic pins (AC8)
//! Every rev, combined value and per-file SHA-256 in this file is made up. No real per-file or
//! combined artefact hash appears here, and none is read. No forgery bytes are read or produced
//! (C18); no network; no `zkd run`.

use serde_json::{Value, json};
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::pins::ForgeryPins;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::check_regressions;

/// The one artefact id with SPEC 3.3 rows.
const ARTEFACT_ID: &str = "pr38_libra_forged";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
const FIXED: &str = "nethermind_pr38";
/// Synthetic pins of the first artefact (made-up 40 and 64 lower-case hex).
const SYN_REV: &str = "0123456789abcdef0123456789abcdef01234567";
const SYN_COMBINED: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
const SYN_FILE_SHA: [&str; 3] = [
    "1111111111111111111111111111111111111111111111111111111111111111",
    "2222222222222222222222222222222222222222222222222222222222222222",
    "3333333333333333333333333333333333333333333333333333333333333333",
];
/// The second, synthetic artefact: no SPEC 3.3 row exists for it.
const SECOND_ID: &str = "synthetic_second_artefact";
const SECOND_REV: &str = "89abcdef0123456789abcdef0123456789abcdef";
const SECOND_COMBINED: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const SECOND_FILE_SHA: [&str; 3] = [
    "4444444444444444444444444444444444444444444444444444444444444444",
    "5555555555555555555555555555555555555555555555555555555555555555",
    "6666666666666666666666666666666666666666666666666666666666666666",
];
/// Synthetic `demonstrated_against` (40 lower-case hex).
const SYN_DEMO: &str = "76543210fedcba9876543210fedcba9876543210";
/// The five field names a refusal may name (SPEC 3.4).
const FIELDS: [&str; 5] = [
    "artefact_id",
    "source_rev",
    "artefact_sha256",
    "verifier",
    "expected",
];
/// Both pinned artefacts are in `combined`.
const COMBINED: [(&str, &str); 2] = [(ARTEFACT_ID, SYN_COMBINED), (SECOND_ID, SECOND_COMBINED)];

/// One synthetic artefact in the `forgeries.json` shape (SPEC 2.4), publishing both PR #38 ids.
fn artefact(id: &str, rev: &str, file_sha: [&str; 3], dir: &str) -> Value {
    json!({
        "id": id,
        "repo": "https://github.com/example/synthetic",
        "rev": rev,
        "demonstrated_against": SYN_DEMO,
        "publish_verdicts_for": [VULNERABLE, FIXED],
        "files": [
            {"role": "proof", "path": format!("{dir}/proof"), "sha256": file_sha[0]},
            {"role": "public_inputs", "path": format!("{dir}/public_inputs"), "sha256": file_sha[1]},
            {"role": "vk", "path": format!("{dir}/vk"), "sha256": file_sha[2]},
        ],
    })
}

/// Two fully pinned artefacts, in the given order.
fn two_pins(second_first: bool) -> ForgeryPins {
    let first = artefact(ARTEFACT_ID, SYN_REV, SYN_FILE_SHA, "synthetic/forged");
    let second = artefact(SECOND_ID, SECOND_REV, SECOND_FILE_SHA, "synthetic/second");
    let artefacts = if second_first {
        vec![second, first]
    } else {
        vec![first, second]
    };
    serde_json::from_value(json!({
        "schema": "zkd-pins-forgeries/1",
        "checked_on": "2026-12-07",
        "artefacts": artefacts,
    }))
    .expect("precondition: synthetic pins parse as ForgeryPins")
}

/// A regression row with the SPEC 3.3 expectation of `pr38_libra_forged` for `verifier`, naming
/// the artefact `id` with its synthetic `rev` and combined value.
fn row(verifier: &str, id: &str, rev: &str, combined: &str) -> Value {
    let expected = if verifier == VULNERABLE {
        "accept"
    } else {
        "reject"
    };
    json!({
        "verifier": verifier,
        "artefact_id": id,
        "artefact_sha256": combined,
        "source_rev": rev,
        "expected": expected,
        "verdict": expected,
        "reject_kind": null,
        "detail": "synthetic",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

fn first_row(verifier: &str) -> Value {
    row(verifier, ARTEFACT_ID, SYN_REV, SYN_COMBINED)
}

fn second_row(verifier: &str) -> Value {
    row(verifier, SECOND_ID, SECOND_REV, SECOND_COMBINED)
}

/// A valid `/3` matrix holding `rows` (same shape as the locked `regression_checks.rs`).
fn matrix(rows: Vec<Value>) -> ResultMatrix {
    let doc = json!({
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
    });
    serde_json::from_str(&doc.to_string())
        .unwrap_or_else(|e| panic!("precondition: test matrix parses ({e}): {doc}"))
}

/// The other published row for `verifier`'s partner, always valid against the first artefact.
fn partner(verifier: &str) -> &'static str {
    if verifier == VULNERABLE {
        FIXED
    } else {
        VULNERABLE
    }
}

/// The documents for one case: `changed` at index 0, at index 1 (after a valid row of the
/// partner verifier for `pr38_libra_forged`), and alone.
fn placements(verifier: &str, changed: &Value) -> Vec<(String, ResultMatrix)> {
    let valid = first_row(partner(verifier));
    vec![
        (
            "row at index 0".to_string(),
            matrix(vec![changed.clone(), valid.clone()]),
        ),
        (
            "row at index 1".to_string(),
            matrix(vec![valid, changed.clone()]),
        ),
        ("only row".to_string(), matrix(vec![changed.clone()])),
    ]
}

/// C9 / A6, C7: a row naming the second, fully pinned and published synthetic artefact, with its
/// own rev and combined value, `nethermind_pr38_vulnerable` / `accept` or `nethermind_pr38` /
/// `reject` (the SPEC 3.3 values for `pr38_libra_forged`), is refused, and the error names
/// `expected` and no other field. Both orders of the pins entries; row at index 0, 1 and alone.
#[test]
fn csk003_s8b2a_e1_second_artefact_without_spec_3_3_row_refused() {
    assert_ne!(SECOND_ID, ARTEFACT_ID);
    let mut failures = Vec::new();
    for second_first in [false, true] {
        let pins = two_pins(second_first);
        for verifier in [VULNERABLE, FIXED] {
            let changed = second_row(verifier);
            for (where_, m) in placements(verifier, &changed) {
                let what = format!(
                    "{verifier} / {} on {SECOND_ID}, {where_}, second artefact first in pins: \
                     {second_first}",
                    changed["expected"].as_str().unwrap()
                );
                match check_regressions(&m, &pins, &COMBINED) {
                    Ok(()) => failures.push(format!(
                        "{what}: accepted (no SPEC 3.3 row for this artefact)"
                    )),
                    Err(e) => {
                        let msg = e.to_string();
                        if !msg.contains("expected") {
                            failures.push(format!("{what}: error does not name expected: {msg}"));
                        }
                        let others: Vec<_> = FIELDS
                            .iter()
                            .filter(|f| **f != "expected" && msg.contains(**f))
                            .collect();
                        if !others.is_empty() {
                            failures.push(format!(
                                "{what}: error names {others:?}, but only the SPEC 3.3 check \
                                 fails here: {msg}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "second artefact with no SPEC 3.3 row: {} miss(es): {failures:#?}",
        failures.len()
    );
}

/// Control for the test above: the same pins, the same placements and the same verifier and
/// `expected`, but the row names `pr38_libra_forged` with the first artefact's synthetic pins.
/// It passes, so the refusal above comes from the artefact half of the SPEC 3.3 lookup, not from
/// the pins setup, the verifier or the `expected` value.
#[test]
fn csk003_s8b2a_e1_control_pr38_libra_forged_row_passes() {
    for second_first in [false, true] {
        let pins = two_pins(second_first);
        for verifier in [VULNERABLE, FIXED] {
            let changed = first_row(verifier);
            for (where_, m) in placements(verifier, &changed) {
                check_regressions(&m, &pins, &COMBINED).unwrap_or_else(|e| {
                    panic!(
                        "control {verifier} on {ARTEFACT_ID}, {where_}, second artefact first \
                         in pins: {second_first}: refused: {e}"
                    )
                });
            }
        }
    }
}
