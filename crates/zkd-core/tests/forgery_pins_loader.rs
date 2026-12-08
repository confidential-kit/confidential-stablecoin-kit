// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8b-2a, pins side, `sik-zkd-core` part: the Rust loader for
//! `pins/zk-diff-harness/forgeries.json`, the constant `PINNED_COMBINED_SHA256` and
//! `expected_for_regression` (CONTRACT "S8b-2 design decision", "Checks", part S8b-2a, first
//! group; SPEC 2.4 "Pinned combined value", SPEC 3.3 "Regression expectations").
//!
//! Written from CONTRACT.md and SPEC.md before the implementation. Until S8b-2a lands this file
//! fails to compile, and only because these items do not exist yet:
//!
//! ```text
//! // crates/zkd-core/src/pins.rs
//! #[derive(Debug, Clone, Deserialize)] #[serde(deny_unknown_fields)]
//! pub struct ForgeryPins {
//!     pub schema: String, pub checked_on: String, pub note: Option<String>,
//!     pub artefacts: Vec<ForgeryArtefact>,
//! }
//! #[derive(Debug, Clone, Deserialize)] #[serde(deny_unknown_fields)]
//! pub struct ForgeryArtefact {
//!     pub id: String, pub repo: String, pub rev: String, pub demonstrated_against: String,
//!     pub publish_verdicts_for: Vec<VerifierId>,   // known ids, from JSON strings only
//!     pub note: Option<String>, pub files: Vec<ForgeryFile>,
//! }
//! #[derive(Debug, Clone, Deserialize)] #[serde(deny_unknown_fields)]
//! pub struct ForgeryFile { pub role: /* String or an enum */, pub path: String, pub sha256: String }
//! pub fn forgeries() -> Result<ForgeryPins>;          // the embedded file (include_str!)
//! pub const PINNED_COMBINED_SHA256: &[(&str, &str)];  // (artefact id, SPEC 2.4 value)
//!
//! // crates/zkd-core/src/profile.rs
//! pub fn expected_for_regression(verifier: VerifierId, artefact_id: &str) -> Option<Expectation>;
//! ```
//!
//! The tests do not touch `ForgeryFile::role`, so its type is the Implementer's choice. The C10
//! tests read through `serde_json::from_str::<ForgeryPins>` (the contract's
//! `#[serde(deny_unknown_fields)]` on each type), not through `forgeries()`, so they can feed it
//! modified copies of the committed file.
//!
//! # AC8 (where the artefact hashes may appear)
//! This file holds no artefact SHA-256, neither the combined value nor a per-file one. Every such
//! value is read at run time from `pins/zk-diff-harness/forgeries.json` or from
//! `docs/zk-diff-harness/SPEC.md`. No forgery bytes are read or produced (C18); no network.
//!
//! # Independent sources
//! - The committed `forgeries.json`, read raw with `serde_json` at run time (not with the loader).
//! - SPEC 2.4 `**Value.**` lines and the SPEC 3.3 "Regression expectations" table, read at run
//!   time from the SPEC file (C9: the spec text, not a copy of it, is the reference).
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C7 (published forgeries kept as named regressions): the loader drops, reorders or alters an
//!   artefact's id, rev or `publish_verdicts_for`, so regression rows are checked against the
//!   wrong artefact.
//! - C10 (strict parsing at every boundary): an unknown key at any level of `forgeries.json`, or
//!   an unknown, near-miss or non-string verifier id in `publish_verdicts_for`, is read silently.
//! - C9 (spec tables are tested): `PINNED_COMBINED_SHA256` drifts from the SPEC 2.4 value, or
//!   `expected_for_regression` drifts from the SPEC 3.3 regression table (a row added, dropped or
//!   flipped, or a default instead of `None` outside the table).
//! - C18 / G-OUTREACH (publication rule): `expected_for_regression` returning an expectation for
//!   a verifier the table does not name (for example `perch_zk`), which would let a private-first
//!   verdict pass the `zkd report` row checks.

#[path = "support/spec_tables.rs"]
mod spec_tables;

use serde_json::{Value, json};
use sik_zkd_core::matrix::Expectation;
use sik_zkd_core::pins::{self, ForgeryPins, PINNED_COMBINED_SHA256};
use sik_zkd_core::profile::expected_for_regression;
use sik_zkd_core::verifier::VerifierId;
use spec_tables::{code, table_after};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const PINS_REL: &str = "pins/zk-diff-harness/forgeries.json";
const SPEC_REL: &str = "docs/zk-diff-harness/SPEC.md";
/// SPEC 3.3 regression table header, in order.
const REGRESSION_COLUMNS: [&str; 4] = [
    "verifier",
    "artefact",
    "expected",
    "a different verdict means",
];

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The committed pins file as text, read at run time.
fn raw_text() -> String {
    std::fs::read_to_string(kit_root().join(PINS_REL))
        .unwrap_or_else(|e| panic!("read {PINS_REL}: {e}"))
}

fn raw() -> Value {
    serde_json::from_str(&raw_text()).unwrap_or_else(|e| panic!("{PINS_REL} is JSON: {e}"))
}

/// The SPEC text, read at run time (C9; no copy of a spec value in this file).
fn spec_text() -> String {
    std::fs::read_to_string(kit_root().join(SPEC_REL))
        .unwrap_or_else(|e| panic!("read {SPEC_REL}: {e}"))
}

/// The SPEC section whose heading line starts with `heading`, up to the next heading of any level.
fn section<'a>(spec: &'a str, heading: &str) -> &'a str {
    let at = spec
        .find(&format!("\n{heading}"))
        .unwrap_or_else(|| panic!("SPEC has no heading starting with {heading:?}"))
        + 1;
    let body = &spec[at..];
    let first_line_end = body.find('\n').unwrap_or(body.len());
    let end = body[first_line_end..]
        .find("\n#")
        .map_or(body.len(), |i| first_line_end + i);
    &body[..end]
}

fn is_lower_hex(x: &str, len: usize) -> bool {
    x.len() == len
        && x.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Every code span (`` `x` ``) of `line`, in order.
fn code_spans(line: &str) -> Vec<String> {
    let parts: Vec<&str> = line.split('`').collect();
    assert!(
        !parts.len().is_multiple_of(2),
        "unbalanced backticks in SPEC line {line:?}"
    );
    parts
        .iter()
        .skip(1)
        .step_by(2)
        .map(|s| s.to_string())
        .collect()
}

/// SPEC 2.4 "Pinned combined value": the `(artefact id, value)` pairs of every `**Value.**` line,
/// strictly: each such line holds `id`/`value` code-span pairs only, and each value is 64
/// lower-case hex.
fn spec_combined_values() -> BTreeSet<(String, String)> {
    let spec = spec_text();
    let s24 = section(&spec, "### 2.4 ");
    let mut out = BTreeSet::new();
    let mut lines = 0;
    for line in s24.lines().filter(|l| l.contains("**Value.**")) {
        lines += 1;
        let rest = &line[line.find("**Value.**").unwrap() + "**Value.**".len()..];
        let spans = code_spans(rest);
        assert!(
            !spans.is_empty() && spans.len().is_multiple_of(2),
            "SPEC 2.4 **Value.** line must hold `id`: `value` pairs: {line:?}"
        );
        for pair in spans.chunks(2) {
            let (id, value) = (pair[0].clone(), pair[1].clone());
            assert!(
                !id.is_empty() && !id.contains(char::is_whitespace),
                "SPEC 2.4 artefact id {id:?}"
            );
            assert!(
                is_lower_hex(&value, 64),
                "SPEC 2.4 combined value for {id} is not 64 lower-case hex"
            );
            assert!(
                out.insert((id.clone(), value)),
                "SPEC 2.4 repeats the value for {id}"
            );
        }
    }
    assert!(lines > 0, "SPEC 2.4 has no **Value.** line");
    out
}

/// SPEC 3.3 "Regression expectations": `(verifier, artefact) -> expected`, strictly.
fn spec_regression_table() -> BTreeMap<(VerifierId, String), Expectation> {
    let spec = spec_text();
    let s33 = section(&spec, "### 3.3 ");
    let (header, rows) = table_after(s33, "**Regression expectations**");
    assert_eq!(
        header, REGRESSION_COLUMNS,
        "SPEC 3.3 regression table columns"
    );
    assert!(!rows.is_empty(), "SPEC 3.3 regression table has no rows");
    let mut out = BTreeMap::new();
    for r in rows {
        let v = code(&r[0]);
        let verifier = VerifierId::from_key(&v)
            .unwrap_or_else(|| panic!("SPEC 3.3 regression table names unknown verifier {v:?}"));
        let artefact = code(&r[1]);
        let expected: Expectation = serde_json::from_value(Value::String(code(&r[2])))
            .unwrap_or_else(|e| panic!("SPEC 3.3 regression table `expected` {:?}: {e}", r[2]));
        assert!(
            out.insert((verifier, artefact.clone()), expected).is_none(),
            "SPEC 3.3 regression table repeats ({v}, {artefact})"
        );
    }
    out
}

fn parse(v: &Value) -> Result<ForgeryPins, String> {
    serde_json::from_str::<ForgeryPins>(&v.to_string()).map_err(|e| e.to_string())
}

fn first_artefact(v: &mut Value) -> &mut serde_json::Map<String, Value> {
    v["artefacts"][0]
        .as_object_mut()
        .expect("committed forgeries.json has artefacts[0]")
}

/// C7: `pins::forgeries()` loads the committed file, and every artefact's id, repo, rev,
/// demonstrated-against commit, `publish_verdicts_for` (in order) and file paths and SHA-256s
/// equal the raw JSON. Header fields too.
#[test]
fn csk003_s8b2a_forgeries_loader_matches_raw_json() {
    let loaded = pins::forgeries().expect("pins::forgeries() loads the committed file");
    let raw = raw();
    assert_eq!(loaded.schema.as_str(), raw["schema"].as_str().unwrap());
    assert_eq!(
        loaded.checked_on.as_str(),
        raw["checked_on"].as_str().unwrap()
    );
    let raw_arts = raw["artefacts"].as_array().expect("artefacts[]");
    assert_eq!(
        loaded.artefacts.len(),
        raw_arts.len(),
        "artefact count differs from the raw JSON"
    );
    assert!(
        !raw_arts.is_empty(),
        "precondition: at least one artefact pinned"
    );
    for (a, r) in loaded.artefacts.iter().zip(raw_arts) {
        let id = r["id"].as_str().unwrap();
        assert_eq!(a.id.as_str(), id, "artefact id (order kept)");
        assert_eq!(a.repo.as_str(), r["repo"].as_str().unwrap(), "{id}: repo");
        assert_eq!(a.rev.as_str(), r["rev"].as_str().unwrap(), "{id}: rev");
        assert_eq!(
            a.demonstrated_against.as_str(),
            r["demonstrated_against"].as_str().unwrap(),
            "{id}: demonstrated_against"
        );
        let got: Vec<&str> = a.publish_verdicts_for.iter().map(|v| v.key()).collect();
        let want: Vec<&str> = r["publish_verdicts_for"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        assert_eq!(got, want, "{id}: publish_verdicts_for");
        let got_files: BTreeSet<(&str, &str)> = a
            .files
            .iter()
            .map(|f| (f.path.as_str(), f.sha256.as_str()))
            .collect();
        let want_files: BTreeSet<(&str, &str)> = r["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["path"].as_str().unwrap(), f["sha256"].as_str().unwrap()))
            .collect();
        assert_eq!(a.files.len(), want_files.len(), "{id}: file count");
        assert!(
            got_files == want_files,
            "{id}: file paths or SHA-256s differ"
        );
    }
}

/// C10: an extra key at the top level, in an artefact and in a file entry is refused. Control:
/// the committed text parses, and so does it without either optional `note`.
#[test]
fn csk003_s8b2a_forgeries_loader_refuses_unknown_keys() {
    let base = raw();
    parse(&base).expect("control: the committed forgeries.json parses as ForgeryPins");
    let mut no_notes = base.clone();
    no_notes.as_object_mut().unwrap().remove("note");
    first_artefact(&mut no_notes).remove("note");
    parse(&no_notes).expect("control: `note` is optional at the top level and in an artefact");

    let mut failures = Vec::new();
    for key in ["extra", "combined_sha256", "Schema", "artefact"] {
        let mut top = base.clone();
        top.as_object_mut().unwrap().insert(key.into(), json!("x"));
        if parse(&top).is_ok() {
            failures.push(format!("top-level key {key:?} accepted"));
        }
        let mut art = base.clone();
        first_artefact(&mut art).insert(key.into(), json!("x"));
        if parse(&art).is_ok() {
            failures.push(format!("artefact key {key:?} accepted"));
        }
        for i in 0..base["artefacts"][0]["files"].as_array().unwrap().len() {
            let mut file = base.clone();
            file["artefacts"][0]["files"][i]
                .as_object_mut()
                .unwrap()
                .insert(key.into(), json!("x"));
            if parse(&file).is_ok() {
                failures.push(format!("file entry {i} key {key:?} accepted"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "unknown keys read silently (C10): {failures:#?}"
    );
}

/// C10: `publish_verdicts_for` takes known verifier ids from JSON strings only. Unknown ids,
/// near misses (case, whitespace, `-` for `_`, prefix), the empty string, serde's externally
/// tagged `{"id": null}` form, a number and `null` are refused, in either list position. Control:
/// every known id is accepted on its own.
#[test]
fn csk003_s8b2a_forgeries_loader_refuses_unknown_verifier_ids() {
    let base = raw();
    for v in VerifierId::KNOWN {
        let mut ok = base.clone();
        first_artefact(&mut ok).insert("publish_verdicts_for".into(), json!([v.key()]));
        parse(&ok).unwrap_or_else(|e| panic!("control: known id {} refused: {e}", v.key()));
    }
    let bad: Vec<Value> = vec![
        json!("perch"),
        json!("Nethermind_pr38"),
        json!("NETHERMIND_PR38"),
        json!("nethermind_pr38 "),
        json!(" nethermind_pr38"),
        json!("nethermind-pr38"),
        json!("nethermind_pr3"),
        json!("nethermind_pr38_vulnerable_x"),
        json!(""),
        json!({"nethermind_pr38": null}),
        json!(38),
        Value::Null,
    ];
    let mut failures = Vec::new();
    for b in &bad {
        for list in [json!([b, "nethermind_pr38"]), json!(["nethermind_pr38", b])] {
            let mut doc = base.clone();
            first_artefact(&mut doc).insert("publish_verdicts_for".into(), list.clone());
            if parse(&doc).is_ok() {
                failures.push(format!("publish_verdicts_for {list} accepted"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "unknown verifier ids read (C10): {failures:#?}"
    );
}

/// C9: `PINNED_COMBINED_SHA256` equals the SPEC 2.4 `**Value.**` lines as a set of
/// `(artefact id, value)` pairs, read at run time. The value is never written in this file (AC8).
/// Every pinned id is an artefact of `forgeries.json`, and the constant has no repeated id.
#[test]
fn csk003_s8b2a_pinned_combined_constant_equals_spec_2_4() {
    let spec = spec_combined_values();
    let code: BTreeSet<(String, String)> = PINNED_COMBINED_SHA256
        .iter()
        .map(|(id, v)| (id.to_string(), v.to_string()))
        .collect();
    assert_eq!(
        code.len(),
        PINNED_COMBINED_SHA256.len(),
        "PINNED_COMBINED_SHA256 repeats a pair"
    );
    let ids: BTreeSet<&str> = PINNED_COMBINED_SHA256.iter().map(|(id, _)| *id).collect();
    assert_eq!(
        ids.len(),
        PINNED_COMBINED_SHA256.len(),
        "PINNED_COMBINED_SHA256 repeats an artefact id"
    );
    // Compare without printing the values (the assert message names ids only).
    let spec_ids: BTreeSet<&str> = spec.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(
        ids, spec_ids,
        "artefact ids differ from SPEC 2.4 **Value.** lines"
    );
    for (id, v) in &code {
        assert!(
            is_lower_hex(v, 64),
            "PINNED_COMBINED_SHA256 value for {id} is not 64 lower-case hex"
        );
    }
    assert!(
        code == spec,
        "PINNED_COMBINED_SHA256 values differ from SPEC 2.4 (ids: {ids:?})"
    );
    let raw = raw();
    let pinned: BTreeSet<&str> = raw["artefacts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap())
        .collect();
    for id in &ids {
        assert!(
            pinned.contains(id),
            "{id} has a combined value but no forgeries.json entry"
        );
    }
}

/// C9, C18 / G-OUTREACH: `expected_for_regression` equals the SPEC 3.3 regression table, row for
/// row, over the whole domain: every known verifier id x every artefact id in the table plus
/// near misses (unknown, empty, upper case, trailing space, prefix, suffix). Off the table it is
/// `None`; in particular `perch_zk` and `nethermind_main` get `None` for every artefact.
#[test]
fn csk003_s8b2a_expected_for_regression_equals_spec_3_3() {
    let table = spec_regression_table();
    let mut artefacts: BTreeSet<String> = table.keys().map(|(_, a)| a.clone()).collect();
    for a in artefacts.clone() {
        artefacts.insert(a.to_uppercase());
        artefacts.insert(format!("{a} "));
        artefacts.insert(a[..a.len() - 1].to_string());
        artefacts.insert(format!("{a}_x"));
    }
    artefacts.insert(String::new());
    artefacts.insert("unknown_artefact".into());
    let mut failures = Vec::new();
    for v in VerifierId::KNOWN {
        for a in &artefacts {
            let want = table.get(&(v, a.clone())).copied();
            let got = expected_for_regression(v, a);
            if got != want {
                failures.push(format!(
                    "({}, {a:?}): got {got:?}, SPEC 3.3 {want:?}",
                    v.key()
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "expected_for_regression vs SPEC 3.3: {failures:#?}"
    );
    for v in [VerifierId::PerchZk, VerifierId::NethermindMain] {
        for a in &artefacts {
            assert_eq!(
                expected_for_regression(v, a),
                None,
                "{} is not in the regression table (private-first, SPEC 5a)",
                v.key()
            );
        }
    }
}
