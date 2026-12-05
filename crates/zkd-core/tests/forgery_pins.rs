// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC7, first half (step S7), pins side: `pins/zk-diff-harness/forgeries.json` pins the
//! published PR #38 forgery artefact (D2: only repo, rev, paths and SHA-256 are committed; the bytes
//! are fetched on demand into `.cache/zk-diff-harness/forgeries/`, never committed).
//!
//! The pins file is read at run time (not `include_str!`), so before S7 these tests compile and fail
//! on "file not found" rather than on a compile error.
//!
//! # Shape the Implementer writes (decided here; SPEC 2.4 fixes the values, not the JSON shape)
//! ```json
//! {
//!   "schema": "zkd-pins-forgeries/1",
//!   "checked_on": "YYYY-MM-DD",
//!   "note": "free text (optional)",
//!   "artefacts": [
//!     {
//!       "id": "pr38_libra_forged",
//!       "repo": "https://github.com/<owner>/<name>",
//!       "rev": "<40 lowercase hex>",
//!       "demonstrated_against": "<40 lowercase hex>",
//!       "publish_verdicts_for": ["nethermind_pr38_vulnerable", "nethermind_pr38"],
//!       "note": "free text (optional)",
//!       "files": [
//!         { "role": "proof",         "path": "forgery/forged/proof",         "sha256": "<64 lowercase hex>" },
//!         { "role": "public_inputs", "path": "forgery/forged/public_inputs", "sha256": "..." },
//!         { "role": "vk",            "path": "forgery/forged/vk",            "sha256": "..." }
//!       ]
//!     }
//!   ]
//! }
//! ```
//! Keys other than the ones above are rejected (strict parsing, C10). `path` is relative to the
//! repository root at `rev`. `role` is exactly one each of `proof`, `public_inputs`, `vk`.
//!
//! # Independent sources
//! - SPEC section 2.4 (Spec owner, S1), parsed with the strict table reader in `support/`.
//! - The S0 record `work/CSK-003/UPSTREAM-FACTS.md` (Lead, 2026-12-01, `gh api`), copied by hand
//!   into the constants below. The pins file must agree with both.
//!
//! # Settled outside this file
//! `csk003_ac7_demonstrated_against_is_settled_in_spec_and_pins` fails until the Spec owner replaces
//! "PROVISIONAL (CSK-003, before S7)" in SPEC 2.4 with the full commit SHA upstream demonstrated the
//! forgery against. The Implementer must not invent that value; it is not in UPSTREAM-FACTS.md.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C18 / I7 (artefact used only after its pinned SHA-256 matches): a wrong, truncated, upper-case
//!   or swapped SHA-256 in the pins, so the verify-before-use check trusts the wrong bytes.
//! - C18 (no forging code): a pinned path that points at upstream's forging script, patch, source
//!   archive or the `forged_v2` attempt.
//! - C18 / G-OUTREACH (publication rule): `publish_verdicts_for` naming any verifier other than the
//!   two PR #38 pins, which would publish a private-first verdict (for example Perch's).
//! - C9 (spec tables are tested): pins and SPEC 2.4 drift apart.
//! - C10 (strict parsing): unknown keys, duplicate roles or paths, absolute or `..` paths.

#[path = "support/spec_tables.rs"]
mod spec_tables;

use sik_zkd_core::verifier::VerifierId;
use spec_tables::{code, section, table_after};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const PINS_REL: &str = "pins/zk-diff-harness/forgeries.json";
const SCHEMA: &str = "zkd-pins-forgeries/1";
const ARTEFACT_ID: &str = "pr38_libra_forged";
/// AC7: `publish_verdicts_for: ["nethermind_pr38_vulnerable", "nethermind_pr38"]`.
const PUBLISH: [&str; 2] = ["nethermind_pr38_vulnerable", "nethermind_pr38"];

/// S0 record (UPSTREAM-FACTS.md, "Forgery artefact: published as committed files").
const S0_REPO: &str = "https://github.com/indextree/rs-soroban-ultrahonk";
const S0_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
const S0_FILES: [(&str, &str, &str); 3] = [
    (
        "proof",
        "forgery/forged/proof",
        "23663f19d37c1249eaa88f47d68eba47a4b63d63023dcc01108aa85295e396c5",
    ),
    (
        "public_inputs",
        "forgery/forged/public_inputs",
        "9267d3dbed802941483f1afa2a6bc68de5f653128aca9bf1461c5d0a3ad36ed2",
    ),
    (
        "vk",
        "forgery/forged/vk",
        "d3acde72ad737231493bb6c2d6aab351184a9a16f8d88c799b02edf4b1927fc1",
    ),
];

/// Upstream material that must never be pinned, fetched or run (C18, A2; SPEC 2.4 last bullet).
const NEVER_PIN: [&str; 5] = [
    "forge.sh",
    "bb-libra-forgery.patch",
    "bb-libra-boundary.patch",
    "bb.zip",
    "forged_v2",
];

/// SPEC 2.4 table header, in order.
const SPEC_COLUMNS: [&str; 6] = [
    "id",
    "source repo @ rev",
    "file path",
    "SHA-256",
    "demonstrated against",
    "`publish_verdicts_for`",
];

const TOP_KEYS: [&str; 4] = ["schema", "checked_on", "note", "artefacts"];
const ARTEFACT_KEYS: [&str; 7] = [
    "id",
    "repo",
    "rev",
    "demonstrated_against",
    "publish_verdicts_for",
    "note",
    "files",
];
const FILE_KEYS: [&str; 3] = ["role", "path", "sha256"];

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn pins() -> serde_json::Value {
    let p = kit_root().join(PINS_REL);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{PINS_REL} must exist (AC7, D2): {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{PINS_REL} must be valid JSON: {e}"))
}

fn artefacts(v: &serde_json::Value) -> &Vec<serde_json::Value> {
    v["artefacts"]
        .as_array()
        .unwrap_or_else(|| panic!("{PINS_REL} must have an `artefacts` array"))
}

fn s<'a>(v: &'a serde_json::Value, key: &str) -> &'a str {
    v[key]
        .as_str()
        .unwrap_or_else(|| panic!("`{key}` must be a string in {v}"))
}

fn is_lower_hex(x: &str, len: usize) -> bool {
    x.len() == len
        && x.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn only_keys(v: &serde_json::Value, allowed: &[&str], required: &[&str], what: &str) {
    let obj = v
        .as_object()
        .unwrap_or_else(|| panic!("{what} must be a JSON object"));
    for k in obj.keys() {
        assert!(
            allowed.contains(&k.as_str()),
            "{what}: unknown key `{k}` (allowed {allowed:?})"
        );
    }
    for k in required {
        assert!(obj.contains_key(*k), "{what}: missing key `{k}`");
    }
}

fn publish_list(a: &serde_json::Value) -> Vec<String> {
    a["publish_verdicts_for"]
        .as_array()
        .expect("`publish_verdicts_for` must be an array")
        .iter()
        .map(|x| {
            x.as_str()
                .expect("publish_verdicts_for entries are strings")
                .to_string()
        })
        .collect()
}

/// One SPEC 2.4 row: (id, `owner/name`, rev, path, sha256, demonstrated-against cell verbatim, publish).
type SpecRow = (String, String, String, String, String, String, Vec<String>);

fn spec_rows() -> Vec<SpecRow> {
    let (header, rows) = table_after(section("### 2.4 "), "");
    assert_eq!(header, SPEC_COLUMNS, "SPEC 2.4 columns");
    assert!(!rows.is_empty(), "SPEC 2.4 has no rows");
    rows.iter()
        .map(|r| {
            let (repo, rev) = r[1]
                .split_once(" @ ")
                .unwrap_or_else(|| panic!("SPEC 2.4 `source repo @ rev` cell: {:?}", r[1]));
            let publish = r[5].split(", ").map(code).collect();
            (
                code(&r[0]),
                code(repo),
                code(rev),
                code(&r[2]),
                code(&r[3]),
                r[4].clone(),
                publish,
            )
        })
        .collect()
}

/// AC7, C10: the file exists, parses, and has exactly the documented shape.
#[test]
fn csk003_ac7_pins_file_has_the_documented_shape() {
    let v = pins();
    only_keys(
        &v,
        &TOP_KEYS,
        &["schema", "checked_on", "artefacts"],
        "top level",
    );
    assert_eq!(s(&v, "schema"), SCHEMA);
    let d = s(&v, "checked_on");
    assert!(
        d.len() == 10
            && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }),
        "checked_on must be YYYY-MM-DD, got {d:?}"
    );
    let arts = artefacts(&v);
    assert!(!arts.is_empty(), "artefacts[] is empty");
    let mut ids = BTreeSet::new();
    for a in arts {
        only_keys(
            a,
            &ARTEFACT_KEYS,
            &[
                "id",
                "repo",
                "rev",
                "demonstrated_against",
                "publish_verdicts_for",
                "files",
            ],
            "artefact",
        );
        assert!(ids.insert(s(a, "id").to_string()), "duplicate artefact id");
        let files = a["files"].as_array().expect("`files` must be an array");
        let mut roles = Vec::new();
        for f in files {
            only_keys(f, &FILE_KEYS, &FILE_KEYS, "file entry");
            roles.push(s(f, "role").to_string());
        }
        roles.sort();
        assert_eq!(
            roles,
            ["proof", "public_inputs", "vk"],
            "each artefact has exactly one proof, one public_inputs and one vk"
        );
    }
}

/// AC7, I7, C10: every rev and digest is a full lower-case hex value and every path is a plain
/// relative path, unique across the file.
#[test]
fn csk003_ac7_pins_values_are_well_formed() {
    let v = pins();
    let mut paths = BTreeSet::new();
    let mut digests = BTreeSet::new();
    for a in artefacts(&v) {
        let repo = s(a, "repo");
        let rest = repo
            .strip_prefix("https://github.com/")
            .unwrap_or_else(|| panic!("repo must be an https://github.com/ URL: {repo}"));
        assert!(
            rest.split('/').count() == 2 && rest.split('/').all(|p| !p.is_empty()),
            "repo must be https://github.com/<owner>/<name>: {repo}"
        );
        assert!(
            is_lower_hex(s(a, "rev"), 40),
            "rev must be 40 lower-case hex"
        );
        for f in a["files"].as_array().unwrap() {
            let p = s(f, "path");
            assert!(
                !p.is_empty()
                    && !p.starts_with('/')
                    && !p.contains('\\')
                    && p.split('/').all(|c| !c.is_empty() && c != "." && c != ".."),
                "path must be relative without `.`/`..`/empty components: {p:?}"
            );
            assert!(paths.insert(p.to_string()), "duplicate path {p}");
            let h = s(f, "sha256");
            assert!(
                is_lower_hex(h, 64),
                "sha256 must be 64 lower-case hex: {h:?}"
            );
            assert!(digests.insert(h.to_string()), "duplicate sha256 {h}");
        }
    }
}

/// AC7, C18 / G-OUTREACH: `publish_verdicts_for` is exactly the two PR #38 ids, both known to the
/// code and both active in the verifier pins; never Perch, never the non-ZK control.
#[test]
fn csk003_ac7_publish_verdicts_for_is_exactly_the_two_pr38_ids() {
    let v = pins();
    let verifiers: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(kit_root().join("pins/zk-diff-harness/verifiers.json"))
            .expect("read verifiers.json"),
    )
    .expect("verifiers.json parses");
    let active: BTreeSet<&str> = verifiers["active"]
        .as_array()
        .expect("active[]")
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    for a in artefacts(&v) {
        let list = publish_list(a);
        assert_eq!(
            list.len(),
            PUBLISH.len(),
            "publish_verdicts_for has {} entries, expected exactly {PUBLISH:?}: {list:?}",
            list.len()
        );
        assert_eq!(
            list.iter().map(String::as_str).collect::<BTreeSet<_>>(),
            PUBLISH.into_iter().collect::<BTreeSet<_>>(),
            "publish_verdicts_for must be exactly the two PR #38 ids"
        );
        for id in &list {
            serde_json::from_value::<VerifierId>(serde_json::Value::String(id.clone()))
                .unwrap_or_else(|e| panic!("{id} is not a VerifierId: {e}"));
            assert!(active.contains(id.as_str()), "{id} is not an active pin");
        }
    }
}

/// AC7, C9: the pins file says what SPEC 2.4 says, row for row: id, repo, rev, path, SHA-256 and
/// `publish_verdicts_for` (in the SPEC's order). The demonstrated-against column has its own test.
#[test]
fn csk003_ac7_pins_match_spec_2_4_table() {
    let v = pins();
    let mut from_pins: Vec<(String, String, String, String, String, Vec<String>)> = Vec::new();
    for a in artefacts(&v) {
        let repo = s(a, "repo")
            .strip_prefix("https://github.com/")
            .unwrap_or_else(|| panic!("repo must be an https://github.com/ URL"))
            .to_string();
        for f in a["files"].as_array().unwrap() {
            from_pins.push((
                s(a, "id").to_string(),
                repo.clone(),
                s(a, "rev").to_string(),
                s(f, "path").to_string(),
                s(f, "sha256").to_string(),
                publish_list(a),
            ));
        }
    }
    let mut from_spec: Vec<_> = spec_rows()
        .into_iter()
        .map(|(id, repo, rev, path, sha, _, publish)| (id, repo, rev, path, sha, publish))
        .collect();
    from_pins.sort();
    from_spec.sort();
    assert_eq!(
        from_pins, from_spec,
        "pins/zk-diff-harness/forgeries.json and SPEC 2.4 disagree"
    );
}

/// AC7, I7: pins agree with the S0 record (independent of the SPEC text): the artefact id, repo,
/// rev, and the role, path and SHA-256 of each file.
#[test]
fn csk003_ac7_pins_match_the_s0_record() {
    let v = pins();
    let arts = artefacts(&v);
    let a = arts
        .iter()
        .find(|a| s(a, "id") == ARTEFACT_ID)
        .unwrap_or_else(|| panic!("no artefact `{ARTEFACT_ID}`"));
    assert_eq!(s(a, "repo"), S0_REPO);
    assert_eq!(s(a, "rev"), S0_REV);
    let mut got: Vec<(String, String, String)> = a["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                s(f, "role").to_string(),
                s(f, "path").to_string(),
                s(f, "sha256").to_string(),
            )
        })
        .collect();
    got.sort();
    let mut want: Vec<(String, String, String)> = S0_FILES
        .iter()
        .map(|(r, p, h)| (r.to_string(), p.to_string(), h.to_string()))
        .collect();
    want.sort();
    assert_eq!(got, want, "files differ from UPSTREAM-FACTS.md");
}

/// C18: nothing pinned is forging material; every pinned file is under `forgery/forged/`.
#[test]
fn csk003_ac7_pins_name_no_forging_material() {
    let v = pins();
    for a in artefacts(&v) {
        for f in a["files"].as_array().unwrap() {
            let p = s(f, "path");
            for bad in NEVER_PIN {
                assert!(!p.contains(bad), "pinned path {p} names {bad} (C18)");
            }
            assert!(
                p.starts_with("forgery/forged/"),
                "pinned path {p} is outside forgery/forged/"
            );
        }
    }
}

/// AC2, AC7: the demonstrated-against commit is a full SHA in SPEC 2.4 (not PROVISIONAL), the same
/// on every row, and the pins file carries exactly that value. Fails until the Spec owner settles
/// the column; the Implementer must not invent the value.
#[test]
fn csk003_ac7_demonstrated_against_is_settled_in_spec_and_pins() {
    let rows = spec_rows();
    let cells: BTreeSet<String> = rows.iter().map(|r| r.5.clone()).collect();
    assert_eq!(
        cells.len(),
        1,
        "SPEC 2.4 rows disagree on `demonstrated against`: {cells:?}"
    );
    let cell = cells.into_iter().next().unwrap();
    assert!(
        !cell.contains("PROVISIONAL"),
        "SPEC 2.4 `demonstrated against` is still {cell:?}: the Spec owner must settle it \
         (AC2: the commit the forgery was demonstrated against) before S7 can pass"
    );
    let spec_sha = code(&cell);
    assert!(
        is_lower_hex(&spec_sha, 40),
        "SPEC 2.4 `demonstrated against` must be a full 40-hex commit: {spec_sha:?}"
    );
    let v = pins();
    for a in artefacts(&v) {
        assert_eq!(s(a, "demonstrated_against"), spec_sha);
    }
}
