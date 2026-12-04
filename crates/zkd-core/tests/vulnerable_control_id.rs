// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC4, code part (step S3): the verifier id `nethermind_pr38_vulnerable`, the known-vulnerable
//! control pinned at `de1dfa75` (decision D5; SPEC section 2.3; SPEC section 3.4 verifier enum).
//!
//! Written from CONTRACT.md and SPEC.md before the implementation. The new id is reached only through
//! strings (`serde`, `VerifierId::from_key`, the pins JSON, the schema JSON), never through a Rust
//! variant name, so these tests compile against the tree before S3 and fail at run time for the
//! stated reason. `VerifierId` has no `Display`/`FromStr`; its existing text round-trip is
//! `key()`/`from_key()` plus serde, and that is what is tested, as for the existing ids.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C9 (spec tables are tested): the SPEC 2.3 verifier table, `pins/zk-diff-harness/verifiers.json`,
//!   the schema's verifier enum and the code's id set drift apart; a verifier is pinned but has no
//!   id, or has an id the schema rejects.
//! - C10 (strict parsing at every boundary): the pins parser or the id parser accepts an unknown or
//!   near-miss id, so a typo silently pins or selects nothing.
//! - C7 (the regression must be real) and D5: the vulnerable control is pinned at the wrong commit
//!   (for example the fixed head or the `feat/zk-fragile` head), claims the wrong flavours, is
//!   treated as the non-ZK control, or shares an adapter binary with the fixed pin, so the
//!   regression family would silently run something that is not `de1dfa75`.

use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::pins::{self, VerifierPins};
use sik_zkd_core::verifier::VerifierId;
use std::collections::BTreeSet;

const NEW_ID: &str = "nethermind_pr38_vulnerable";
/// D5 and SPEC 2.3: the commit the 2026-11-08 run measured.
const VULNERABLE_REV: &str = "de1dfa75cd6f86409eabb633ea741d0795e7b487";
/// CONTRACT AC4 role text for the pins entry.
const VULNERABLE_ROLE: &str = "known-vulnerable control; forgery regression family only";
/// UPSTREAM-FACTS: `feat/zk-fragile` head; SPEC 2.3 says the control is NOT this commit.
const ZK_FRAGILE_HEAD: &str = "2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334";
/// The three ids that exist before CSK-003 (their pins are not asserted here; S6 re-pins one).
const EXISTING_IDS: [&str; 3] = ["nethermind_main", "nethermind_pr38", "perch_zk"];

const SPEC: &str = include_str!("../../../docs/zk-diff-harness/SPEC.md");
const VERIFIERS_JSON: &str = include_str!("../../../pins/zk-diff-harness/verifiers.json");
const SCHEMA: &str = include_str!("../../../schemas/zk-diff-harness/result-matrix.schema.json");

/// Parse an id the way the result matrix and adapters do (serde, snake_case string).
fn serde_id(key: &str) -> Result<VerifierId, String> {
    serde_json::from_str::<VerifierId>(&format!("\"{key}\"")).map_err(|e| e.to_string())
}

/// The id column of the SPEC section 2.3 verifier table, in order.
fn spec_verifier_ids() -> Vec<String> {
    let start = SPEC
        .find("### 2.3 Verifiers")
        .expect("SPEC.md has section 2.3 Verifiers");
    let section = &SPEC[start..];
    let end = section[3..].find("\n### ").map_or(section.len(), |i| i + 3);
    let mut ids = Vec::new();
    for line in section[..end].lines() {
        let line = line.trim();
        // Data rows start with "| `id` |"; the header and separator rows do not.
        if let Some(rest) = line.strip_prefix("| `") {
            let id = rest.split('`').next().unwrap_or_default();
            ids.push(id.to_string());
        }
    }
    assert!(!ids.is_empty(), "no rows parsed from SPEC section 2.3");
    ids
}

fn sorted(v: impl IntoIterator<Item = String>) -> Vec<String> {
    let s: BTreeSet<String> = v.into_iter().collect();
    s.into_iter().collect()
}

/// AC4: "a unit test asserts the id round-trips". Serde in both directions, `from_key`/`key`, and
/// near-miss spellings rejected (C10).
#[test]
fn csk003_ac4_vulnerable_id_round_trips_through_serde_and_key() {
    let v = serde_id(NEW_ID).unwrap_or_else(|e| {
        panic!("serde must accept the verifier id {NEW_ID:?} (SPEC 2.3, AC4): {e}")
    });
    assert_eq!(v.key(), NEW_ID, "key() must be the stable snake_case id");
    assert_eq!(
        serde_json::to_string(&v).unwrap(),
        format!("\"{NEW_ID}\""),
        "serde must write the same id it reads"
    );
    assert_eq!(
        VerifierId::from_key(NEW_ID),
        Some(v),
        "from_key must resolve {NEW_ID:?} (used by `zkd run --verifiers`)"
    );
    // The existing ids still round-trip and stay distinct from the new one.
    for k in EXISTING_IDS {
        let e = serde_id(k).unwrap();
        assert_eq!(e.key(), k);
        assert_eq!(VerifierId::from_key(k), Some(e));
        assert_ne!(e, v, "{k} must not alias {NEW_ID}");
    }
    // C10: near misses are not this id (nor any other).
    for bad in [
        "",
        "nethermind_pr38_vulnerable ",
        " nethermind_pr38_vulnerable",
        "Nethermind_pr38_vulnerable",
        "NETHERMIND_PR38_VULNERABLE",
        "nethermind-pr38-vulnerable",
        "nethermind_pr38_vulnerabl",
        "nethermind_pr38_vulnerable_",
        "nethermind_pr38_vulnerable\0",
        "nethermindPr38Vulnerable",
        "NethermindPr38Vulnerable",
    ] {
        assert_eq!(VerifierId::from_key(bad), None, "from_key({bad:?})");
        assert!(serde_id(bad).is_err(), "serde accepted {bad:?}");
    }
}

/// SPEC 2.3: the vulnerable control claims both flavours, and its expectation rows (SPEC 3.3) are
/// `accept` for ZK proofs, so it must not be the non-ZK control. Its adapter binary is its own
/// (contract: `adapters/nethermind-pr38-vulnerable/`), never the fixed pin's.
#[test]
fn csk003_ac4_vulnerable_id_claims_both_flavours_and_has_its_own_adapter() {
    let v = serde_id(NEW_ID).unwrap_or_else(|e| panic!("serde must accept {NEW_ID:?}: {e}"));
    assert_eq!(
        v.claimed_flavours(),
        &ProofFlavour::ALL,
        "SPEC 2.3: flavours 'both' (by proof length, or verify_with_flavor)"
    );
    assert!(
        !v.is_control(),
        "the known-vulnerable control is not the non-ZK control; SPEC 3.3 expects it to accept ZK"
    );
    assert_eq!(v.adapter_binary(), "zkd-adapter-nethermind-pr38-vulnerable");
    let pr38 = serde_id("nethermind_pr38").unwrap();
    assert_ne!(
        v.adapter_binary(),
        pr38.adapter_binary(),
        "the vulnerable control must not run the fixed pin's adapter"
    );
}

/// C9: SPEC 2.3 ids == pins `active` ids == schema verifier enum, and every one of them is a
/// `VerifierId` that round-trips. This is the "test that lists every id" for exhaustiveness: a
/// verifier added in one place and not the others fails here.
#[test]
fn csk003_ac4_spec_pins_schema_and_code_list_the_same_verifier_ids() {
    let spec = spec_verifier_ids();
    assert!(
        spec.iter().any(|s| s == NEW_ID),
        "SPEC 2.3 lists {NEW_ID} (landed in S1): {spec:?}"
    );
    assert_eq!(spec.len(), 4, "SPEC 2.3 lists four verifiers: {spec:?}");

    let pins_json: serde_json::Value = serde_json::from_str(VERIFIERS_JSON).unwrap();
    let pinned: Vec<String> = pins_json["active"]
        .as_array()
        .expect("active[]")
        .iter()
        .map(|p| p["id"].as_str().expect("id").to_string())
        .collect();
    assert_eq!(
        sorted(pinned.clone()),
        sorted(spec.clone()),
        "pins/zk-diff-harness/verifiers.json active ids must equal SPEC 2.3 (four active verifiers)"
    );
    assert_eq!(
        pinned.len(),
        sorted(pinned.clone()).len(),
        "duplicate pin ids"
    );

    let schema: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    let enum_ids: Vec<String> = schema["$defs"]["verifier_id"]["enum"]
        .as_array()
        .expect("$defs.verifier_id.enum")
        .iter()
        .map(|v| v.as_str().expect("string").to_string())
        .collect();
    assert_eq!(
        sorted(enum_ids),
        sorted(spec.clone()),
        "schema $defs.verifier_id.enum must equal SPEC 2.3 (SPEC 3.4: enum gains {NEW_ID})"
    );

    let mut binaries = BTreeSet::new();
    for id in &spec {
        let v = serde_id(id).unwrap_or_else(|e| panic!("serde must accept SPEC id {id:?}: {e}"));
        assert_eq!(v.key(), id);
        assert_eq!(VerifierId::from_key(id), Some(v), "from_key({id:?})");
        assert!(
            binaries.insert(v.adapter_binary()),
            "adapter binary {} is shared",
            v.adapter_binary()
        );
    }
    // Every id the code calls a full-matrix verifier is in the spec table.
    for v in VerifierId::ALL {
        assert!(
            spec.iter().any(|s| s == v.key()),
            "{} is in VerifierId::ALL but not in SPEC 2.3",
            v.key()
        );
    }
}

/// SPEC 3.4 (verifier enum extended) and C9: every schema enum value is a serde `VerifierId` that
/// writes back the same string, so a matrix cell for the new verifier validates.
#[test]
fn csk003_ac4_schema_verifier_enum_contains_the_new_id_and_matches_serde() {
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    let enum_ids = schema["$defs"]["verifier_id"]["enum"]
        .as_array()
        .expect("$defs.verifier_id.enum");
    assert!(
        enum_ids.iter().any(|v| v == NEW_ID),
        "schemas/zk-diff-harness/result-matrix.schema.json verifier_id enum lacks {NEW_ID}: {enum_ids:?}"
    );
    for v in enum_ids {
        let s = v.as_str().unwrap();
        let id = serde_id(s)
            .unwrap_or_else(|e| panic!("schema enum value {s:?} is not a VerifierId: {e}"));
        assert_eq!(serde_json::to_value(id).unwrap(), *v);
    }
}

/// AC4 and D5: the pins entry for the vulnerable control, as written in the file.
#[test]
fn csk003_ac4_pins_file_has_the_vulnerable_control_at_de1dfa75() {
    let pins_json: serde_json::Value = serde_json::from_str(VERIFIERS_JSON).unwrap();
    let entry = pins_json["active"]
        .as_array()
        .expect("active[]")
        .iter()
        .find(|p| p["id"] == NEW_ID)
        .unwrap_or_else(|| {
            panic!("pins/zk-diff-harness/verifiers.json has no active entry {NEW_ID}")
        });
    assert_eq!(entry["rev"], VULNERABLE_REV, "D5: the control is de1dfa75");
    assert_ne!(
        entry["rev"], ZK_FRAGILE_HEAD,
        "D5: not the feat/zk-fragile head"
    );
    assert_eq!(entry["role"], VULNERABLE_ROLE, "AC4 role text");
    assert_eq!(
        entry["repo"], "https://github.com/indextree/rs-soroban-ultrahonk",
        "SPEC 2.3 repo"
    );
    assert_eq!(entry["crate_path"], "crates/ultrahonk-soroban-verifier");
    assert_eq!(entry["soroban_sdk_major"], 26, "AC4: soroban-sdk 26.1.1");
    assert_eq!(
        entry["flavours"],
        serde_json::json!(["ultra_keccak", "ultra_keccak_zk"]),
        "SPEC 2.3: both flavours"
    );
    // The typed loader reads every active entry, the new one included (AC4: four active verifiers).
    // `nethermind_pr38` is also at de1dfa75 until S6, so the count, not the rev, tells them apart;
    // the id field is not read so this test does not fix its Rust type.
    let typed = pins::verifiers().expect("embedded pins parse");
    assert_eq!(
        typed.active.len(),
        spec_verifier_ids().len(),
        "pins::verifiers() must expose one active entry per SPEC 2.3 verifier"
    );
    assert!(
        typed
            .active
            .iter()
            .any(|p| p.rev == VULNERABLE_REV && p.soroban_sdk_major == 26),
        "pins::verifiers() has no entry at de1dfa75 with soroban-sdk 26"
    );
}

fn verifier_pins_json(active_id: &str) -> String {
    format!(
        r#"{{
  "active": [
    {{
      "id": "{active_id}",
      "role": "{VULNERABLE_ROLE}",
      "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
      "rev": "{VULNERABLE_REV}",
      "crate_path": "crates/ultrahonk-soroban-verifier",
      "licence": "MIT",
      "soroban_sdk_major": 26,
      "flavours": ["ultra_keccak", "ultra_keccak_zk"],
      "audit": "None."
    }}
  ],
  "candidates": [
    {{
      "id": "boundless_bb4",
      "repo": "https://github.com/boundless-xyz/rs-soroban-ultrahonk",
      "rev": "f44b4080a3538c9e1a65faea49d204a23f313b63",
      "status": "deferred",
      "reason": "second matrix"
    }}
  ]
}}"#
    )
}

/// C10 at the pins boundary: the typed pins parser accepts an active entry for the new id with the
/// AC4 role at `de1dfa75`, and rejects an active entry whose id is not a known verifier.
/// Candidates are not verifiers under test, so an unknown candidate id stays accepted.
#[test]
fn csk003_ac4_pins_parser_accepts_the_vulnerable_entry_and_rejects_unknown_active_ids() {
    let ok: Result<VerifierPins, _> = serde_json::from_str(&verifier_pins_json(NEW_ID));
    let ok = ok.unwrap_or_else(|e| panic!("pins parser must accept the {NEW_ID} entry: {e}"));
    assert_eq!(ok.active.len(), 1);
    assert_eq!(ok.active[0].rev, VULNERABLE_REV);
    assert_eq!(
        ok.candidates.len(),
        1,
        "unknown candidate ids stay accepted"
    );

    for unknown in [
        "nethermind_pr39",
        "nethermind_pr38_fixed",
        "nethermind-pr38-vulnerable",
        "Nethermind_pr38_vulnerable",
        "",
    ] {
        let r: Result<VerifierPins, _> = serde_json::from_str(&verifier_pins_json(unknown));
        assert!(
            r.is_err(),
            "pins parser accepted an active verifier with unknown id {unknown:?}"
        );
    }
}
