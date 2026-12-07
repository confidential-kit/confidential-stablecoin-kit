// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-1, the first half of the carried line "S8b: ... the pins loader rejects
//! duplicate active ids" (CONTRACT.md, "Carried from reviews", 2026-12-02; re-approved 2026-12-07,
//! item 3).
//!
//! The loader is `sik_zkd_core::pins::verifiers()`, which reads the embedded
//! `pins/zk-diff-harness/verifiers.json` with `serde_json` into `VerifierPins`. The embedded file
//! cannot be swapped in a test, so these tests use the same seam as the locked AC4 test
//! (`tests/vulnerable_control_id.rs`): `serde_json::from_str::<VerifierPins>` on edited copies of
//! the committed file. The refusal must therefore live in `VerifierPins`'s deserialisation (as the
//! unknown-id refusal already does), so every reader of the pins file gets it.
//!
//! Written from CONTRACT.md and SPEC 2.3 (one row per verifier id) before any S8b-1 code. Compiles
//! at HEAD `f91116a`; fails at run time while duplicates are accepted.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C10 (strict parsing at every boundary): two active entries with one id are both accepted, so
//!   which rev, adapter and soroban-sdk major is "the" verifier depends on iteration order.
//! - C7 (the regression must be real): a second `nethermind_pr38_vulnerable` or `nethermind_pr38`
//!   entry at another rev could make the regression family run, and publish verdicts for, a
//!   commit other than the pinned one under the pinned id.

use serde_json::{Value, json};
use sik_zkd_core::pins::{self, VerifierPins};
use std::collections::BTreeSet;

const VERIFIERS_JSON: &str = include_str!("../../../pins/zk-diff-harness/verifiers.json");
/// The `feat/zk-fragile` head (SPEC 2.3 notes): a real commit that is NOT any pin, used as the
/// "other rev" of a conflicting duplicate.
const OTHER_REV: &str = "2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334";

fn committed() -> Value {
    serde_json::from_str(VERIFIERS_JSON).expect("committed pins file is JSON")
}

fn parses(doc: &Value) -> Result<VerifierPins, String> {
    serde_json::from_str::<VerifierPins>(&doc.to_string()).map_err(|e| e.to_string())
}

fn active_ids(doc: &Value) -> Vec<String> {
    doc["active"]
        .as_array()
        .expect("active[]")
        .iter()
        .map(|e| e["id"].as_str().expect("id").to_string())
        .collect()
}

/// Controls: the committed file loads through `pins::verifiers()` and through the test seam, with
/// distinct ids; so a loader that refuses everything cannot pass the refusal test.
#[test]
fn csk003_s8b1_pins_control_committed_file_loads_with_distinct_ids() {
    let typed = pins::verifiers().expect("pins::verifiers() loads the committed file");
    let ids: Vec<&str> = typed.active.iter().map(|p| p.id.as_str()).collect();
    let set: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(set.len(), ids.len(), "committed active ids repeat: {ids:?}");
    assert!(ids.len() >= 2, "need at least two active entries: {ids:?}");
    parses(&committed()).expect("seam: committed text parses as VerifierPins");
}

/// Carried line (C10, C7): every active id duplicated, in every position (adjacent, first and
/// last, a third copy), with identical content or a conflicting rev, is refused.
#[test]
fn csk003_s8b1_pins_loader_refuses_duplicate_active_ids() {
    let base = committed();
    let active = base["active"].as_array().expect("active[]").clone();
    let n = active.len();
    let mut failures = Vec::new();
    let mut tried = 0;
    for i in 0..n {
        let id = active[i]["id"].as_str().unwrap().to_string();
        let mut variants: Vec<(String, Vec<Value>)> = Vec::new();

        // Identical copy right after the original.
        let mut v = active.clone();
        v.insert(i + 1, active[i].clone());
        variants.push(("identical copy, adjacent".into(), v));

        // Identical copy at the far end (first <-> last).
        let mut v = active.clone();
        if i == 0 {
            v.push(active[i].clone());
        } else {
            v.insert(0, active[i].clone());
        }
        variants.push(("identical copy, far end".into(), v));

        // Conflicting copy: same id, another rev (the iteration-order hazard).
        let mut other = active[i].clone();
        other["rev"] = json!(OTHER_REV);
        let mut v = active.clone();
        v.push(other.clone());
        variants.push(("same id, other rev, appended".into(), v));
        let mut v = active.clone();
        v.insert(0, other);
        variants.push(("same id, other rev, prepended".into(), v));

        // Three copies.
        let mut v = active.clone();
        v.push(active[i].clone());
        v.push(active[i].clone());
        variants.push(("three copies".into(), v));

        // Another entry renamed to this id (content of a different verifier under this id).
        let j = (i + 1) % n;
        let mut renamed = active[j].clone();
        renamed["id"] = json!(id);
        let mut v = active.clone();
        v[j] = renamed;
        variants.push((format!("entry {j} renamed to {id}"), v));

        for (what, list) in variants {
            let mut doc = base.clone();
            doc["active"] = Value::Array(list);
            let ids = active_ids(&doc);
            assert!(
                ids.iter().filter(|x| **x == id).count() >= 2,
                "test setup: {what} must repeat {id}"
            );
            tried += 1;
            if let Ok(p) = parses(&doc) {
                failures.push(format!(
                    "{id}: {what}: accepted ({} active entries)",
                    p.active.len()
                ));
            }
        }
    }
    assert!(tried >= 6 * 2, "too few cases tried: {tried}");
    assert!(
        failures.is_empty(),
        "{} of {tried} duplicate-id pins files accepted:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Same rule on a minimal two-entry file (no other content to trip on), so a refusal that comes
/// from something else in the committed file cannot pass it: two distinct ids parse, the same id
/// twice does not.
#[test]
fn csk003_s8b1_pins_loader_minimal_two_entry_file() {
    let base = committed();
    let a = base["active"][0].clone();
    let b = base["active"][1].clone();
    let doc = |list: Vec<Value>| json!({"active": list, "candidates": []});
    parses(&doc(vec![a.clone(), b.clone()])).expect("control: two distinct active ids parse");
    parses(&doc(vec![a.clone()])).expect("control: one active entry parses");
    let mut failures = Vec::new();
    for (what, list) in [
        ("a, a", vec![a.clone(), a.clone()]),
        ("b, b", vec![b.clone(), b.clone()]),
        ("a, b, a", vec![a.clone(), b.clone(), a.clone()]),
    ] {
        if parses(&doc(list)).is_ok() {
            failures.push(format!("{what}: accepted"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
