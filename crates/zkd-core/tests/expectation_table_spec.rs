// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC5 (step S4), spec side: the SPEC 3.3 table
//! `expected_for_valid_proof(verifier, flavour, prover_profile)` parses, is total over the verifier
//! ids of SPEC 2.3, both proof flavours and the stock profiles of SPEC 2.2, and says what the
//! approved contract's AC5 says.
//!
//! This file checks the spec text (landed in S1), not S4 code. It uses only types that exist before
//! S4, so it compiles and is expected to PASS at red; it is the check that the table the code test
//! (`prover_profile.rs`) compares against is well formed. If it fails, the spec is wrong or
//! incomplete and goes back to the Spec owner; it is not something the Implementer fixes.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C9 (spec tables are tested): the table has a hole (a verifier, flavour or profile with no row),
//!   a duplicate row with a different answer, or a row naming an id the code does not have.
//! - C15 (versioned proof formats; the proof format is named in every result): rows not keyed by
//!   prover profile, or a profile in the table that the toolchain pins do not define.
//! - C7 (the regression must be real): the known-vulnerable control is expected to reject valid ZK
//!   proofs, which would make its ZK negative cells uninformative and hollow out the control.

#[path = "support/spec_tables.rs"]
mod spec_tables;

use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::Expectation;
use sik_zkd_core::verifier::VerifierId;
use spec_tables::{ExpectationRow, expectation_table, spec_profiles, spec_verifier_ids};
use std::collections::{BTreeMap, BTreeSet};

/// SPEC 3.4: `prover_profile` is `oz` or `nethermind` in M3; the patched profile is M3b.
const M3_PROFILES: [&str; 2] = ["oz", "nethermind"];
const PATCHED_PROFILE: &str = "oz-libra-boundary";
/// AC5: "rejects stock-bb ZK proofs (labelled "format change, upstream fix", not a regression)".
const FORMAT_CHANGE_LABEL: &str = "format change, upstream fix (not a regression)";

fn serde_key<T: serde::Serialize>(t: T) -> String {
    serde_json::to_value(t)
        .unwrap()
        .as_str()
        .expect("serialises as a string")
        .to_string()
}

fn flavour_keys() -> Vec<String> {
    ProofFlavour::ALL.iter().map(|f| serde_key(*f)).collect()
}

fn set<I: IntoIterator<Item = T>, T: Ord>(i: I) -> BTreeSet<T> {
    i.into_iter().collect()
}

fn rows_for<'a>(rows: &'a [ExpectationRow], verifier: &str) -> Vec<&'a ExpectationRow> {
    rows.iter().filter(|r| r.verifier == verifier).collect()
}

/// AC5, C9: the table exists in SPEC 3.3 with the stated columns, and every cell parses into the
/// type the code uses (verifier and flavour through serde, expected through `Expectation`'s serde).
#[test]
fn csk003_ac5_spec_expectation_table_parses_into_code_types() {
    let rows = expectation_table();
    let profiles = set(spec_profiles().into_iter().map(|(p, _)| p));
    for r in &rows {
        let v: VerifierId =
            serde_json::from_str(&format!("\"{}\"", r.verifier)).unwrap_or_else(|e| {
                panic!(
                    "SPEC 3.3 verifier {:?} is not a VerifierId: {e}",
                    r.verifier
                )
            });
        assert_eq!(VerifierId::from_key(&r.verifier), Some(v));
        let _: ProofFlavour =
            serde_json::from_str(&format!("\"{}\"", r.flavour)).unwrap_or_else(|e| {
                panic!(
                    "SPEC 3.3 flavour {:?} is not a ProofFlavour: {e}",
                    r.flavour
                )
            });
        let _: Expectation =
            serde_json::from_str(&format!("\"{}\"", r.expected)).unwrap_or_else(|e| {
                panic!(
                    "SPEC 3.3 expected {:?} is not an Expectation: {e}",
                    r.expected
                )
            });
        assert!(
            profiles.contains(&r.profile),
            "SPEC 3.3 profile {:?} is not a SPEC 2.2 profile {profiles:?}",
            r.profile
        );
        assert!(!r.label.is_empty(), "empty label in {r:?}");
    }
}

/// AC5, C9, C15: "It is total over the verifier ids and stock profiles of section 2". The set of
/// `(verifier, flavour, profile)` keys equals SPEC 2.3 ids x both flavours x SPEC 2.2 profiles,
/// with no duplicates; SPEC 2.3 equals the code's known ids; SPEC 2.2 equals the toolchain pins.
#[test]
fn csk003_ac5_spec_expectation_table_is_total_with_no_duplicate_rows() {
    let rows = expectation_table();
    let verifiers = spec_verifier_ids();
    let profiles: Vec<String> = spec_profiles().into_iter().map(|(p, _)| p).collect();
    let flavours = flavour_keys();

    assert_eq!(
        set(verifiers.iter().cloned()),
        set(VerifierId::KNOWN.iter().map(|v| v.key().to_string())),
        "SPEC 2.3 ids must equal VerifierId::KNOWN (nethermind_pr38_vulnerable included)"
    );
    assert!(verifiers.iter().any(|v| v == "nethermind_pr38_vulnerable"));
    assert_eq!(
        set(profiles.iter().cloned()),
        set(spec_tables::toolchain_profiles()),
        "SPEC 2.2 profiles must equal pins/zk-diff-harness/toolchain.json profiles"
    );
    assert_eq!(
        set(profiles.iter().cloned()),
        set(M3_PROFILES.iter().map(|s| s.to_string())),
        "M3 covers the stock profiles oz and nethermind only (AC5; patched profile is M3b)"
    );

    let mut seen: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for r in &rows {
        *seen.entry(r.key()).or_default() += 1;
    }
    let dups: Vec<_> = seen.iter().filter(|(_, n)| **n > 1).collect();
    assert!(dups.is_empty(), "duplicate SPEC 3.3 rows: {dups:?}");

    let mut want = BTreeSet::new();
    for v in &verifiers {
        for f in &flavours {
            for p in &profiles {
                want.insert((v.clone(), f.clone(), p.clone()));
            }
        }
    }
    let have = set(seen.keys().cloned());
    let missing: Vec<_> = want.difference(&have).collect();
    let extra: Vec<_> = have.difference(&want).collect();
    assert!(missing.is_empty(), "SPEC 3.3 has no row for {missing:?}");
    assert!(
        extra.is_empty(),
        "SPEC 3.3 has rows outside the domain: {extra:?}"
    );
    assert_eq!(
        rows.len(),
        4 * 2 * 2,
        "4 verifiers x 2 flavours x 2 stock profiles"
    );
}

/// AC5 content, row by row as the contract proposes it, read from the spec table:
/// - control (`nethermind_main`) rejects every ZK proof and accepts its claimed non-ZK flavour;
/// - fixed `nethermind_pr38` accepts non-ZK and rejects stock ZK, labelled as a format change;
/// - `perch_zk` accepts stock ZK; the vulnerable control accepts both flavours (C7);
/// - no valid-proof row is `none` and no row names the patched profile (M3b).
#[test]
fn csk003_ac5_spec_expectation_rows_say_what_the_contract_says() {
    let rows = expectation_table();
    let zk = serde_key(ProofFlavour::UltraKeccakZk);
    let non_zk = serde_key(ProofFlavour::UltraKeccak);

    let check = |verifier: &str, flavour: &str, expected: &str, label: Option<&str>| {
        let rs: Vec<_> = rows_for(&rows, verifier)
            .into_iter()
            .filter(|r| r.flavour == flavour)
            .collect();
        assert_eq!(
            rs.len(),
            M3_PROFILES.len(),
            "{verifier}/{flavour}: one row per stock profile"
        );
        for r in rs {
            assert_eq!(r.expected, expected, "{r:?}");
            if let Some(l) = label {
                assert_eq!(r.label, l, "{r:?}");
            }
        }
    };
    check("nethermind_main", &zk, "reject", None);
    check("nethermind_main", &non_zk, "accept", None);
    check("nethermind_pr38", &zk, "reject", Some(FORMAT_CHANGE_LABEL));
    check("nethermind_pr38", &non_zk, "accept", None);
    check("perch_zk", &zk, "accept", None);
    check("perch_zk", &non_zk, "accept", None);
    check("nethermind_pr38_vulnerable", &zk, "accept", None);
    check("nethermind_pr38_vulnerable", &non_zk, "accept", None);

    for r in &rows {
        assert_ne!(
            r.expected, "none",
            "a valid-proof row must not be `none`: {r:?}"
        );
        assert_ne!(
            r.profile, PATCHED_PROFILE,
            "patched profile rows are M3b: {r:?}"
        );
        if r.label == FORMAT_CHANGE_LABEL {
            assert_eq!(
                (r.verifier.as_str(), r.flavour.as_str()),
                ("nethermind_pr38", zk.as_str()),
                "the format-change label belongs to the fixed pin's ZK rows only: {r:?}"
            );
        }
    }
}
