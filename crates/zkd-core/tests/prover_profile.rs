// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC5, step S4, code side: the `ProverProfile` type and the expectation table
//! `expected_for_valid_proof(verifier, flavour, prover_profile)`, compared with SPEC 3.3 (C9).
//! M3 covers the stock profiles `oz` and `nethermind` only; the patched profile is M3b.
//!
//! Written from CONTRACT.md and SPEC.md before the implementation. Until S4 lands, this file fails
//! to compile for one reason only: `sik_zkd_core::profile` does not exist. Items it expects, all in
//! the new module `crates/zkd-core/src/profile.rs` (`pub mod profile;` in `lib.rs`):
//!
//! ```text
//! #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
//! #[serde(rename_all = "snake_case")]          // wire form "oz" / "nethermind" (SPEC 3.4 header)
//! pub enum ProverProfile { .. }                 // one variant per stock profile; Default = `oz`
//! impl ProverProfile {
//!     pub const ALL: [ProverProfile; N];        // (or a &'static slice) every profile, no duplicates
//!     pub fn key(self) -> &'static str;         // "oz", "nethermind" (may be const fn)
//!     pub fn from_key(s: &str) -> Option<ProverProfile>;   // exact match on key(), else None
//! }
//! pub fn expected_for_valid_proof(
//!     verifier: VerifierId, flavour: ProofFlavour, profile: ProverProfile,
//! ) -> sik_zkd_core::matrix::Expectation;      // the SPEC 3.3 `expected` column
//! pub fn valid_proof_label(
//!     verifier: VerifierId, flavour: ProofFlavour, profile: ProverProfile,
//! ) -> &'static str;                            // the SPEC 3.3 `label` column, verbatim
//! ```
//!
//! The domain is finite (4 verifier ids x 2 flavours x 2 profiles = 16 points), so every property
//! below is checked exhaustively over the whole domain rather than sampled; there are no numeric
//! limb boundaries here, and every enum value is an edge case.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C9 (spec tables are tested): the code table drifts from SPEC 3.3 in any row, label included.
//! - C15 (versioned proof formats): expectations not keyed by prover profile, or a profile id the
//!   toolchain pins or the matrix header do not know.
//! - C10 (strict parsing at every boundary): a near-miss profile id such as `OZ` or `oz ` parses, so
//!   `--prover-profile` or a matrix header silently names the wrong proof format.
//! - C7 (the regression must be real): the known-vulnerable control is expected to reject valid
//!   proofs, so its base proofs and negative cells stop meaning anything.
//! - C6 (a verifier that skips checks must be noticed): a valid-proof expectation of `none` exempts
//!   positive cells from the violation rule; or the code falls back to the superseded rule "accept
//!   iff claimed", which expects the fixed pin to accept stock ZK proofs and turns every honest
//!   reject into a violation (or, if paired with a flipped check, hides a real one).

#[path = "support/spec_tables.rs"]
mod spec_tables;

use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::Expectation;
use sik_zkd_core::profile::{ProverProfile, expected_for_valid_proof, valid_proof_label};
use sik_zkd_core::verifier::VerifierId;
use std::collections::{BTreeMap, BTreeSet};

const PATCHED_PROFILE: &str = "oz-libra-boundary";

fn profiles() -> Vec<ProverProfile> {
    ProverProfile::ALL.to_vec()
}

fn serde_key<T: serde::Serialize>(t: T) -> String {
    serde_json::to_value(t)
        .unwrap()
        .as_str()
        .expect("serialises as a string")
        .to_string()
}

fn serde_profile(key: &str) -> Result<ProverProfile, String> {
    serde_json::from_str::<ProverProfile>(&format!("\"{key}\"")).map_err(|e| e.to_string())
}

fn set<I: IntoIterator<Item = T>, T: Ord>(i: I) -> BTreeSet<T> {
    i.into_iter().collect()
}

/// Every point of the domain: `VerifierId::KNOWN` x `ProofFlavour::ALL` x `ProverProfile::ALL`.
fn domain() -> Vec<(VerifierId, ProofFlavour, ProverProfile)> {
    let mut out = Vec::new();
    for v in VerifierId::KNOWN {
        for f in ProofFlavour::ALL {
            for p in profiles() {
                out.push((v, f, p));
            }
        }
    }
    out
}

fn point_key(v: VerifierId, f: ProofFlavour, p: ProverProfile) -> (String, String, String) {
    (v.key().to_string(), serde_key(f), p.key().to_string())
}

/// AC5, C15: the profile ids in code equal SPEC 2.2 and `pins/zk-diff-harness/toolchain.json`, are
/// unique, and in M3 are exactly the stock profiles `oz` and `nethermind`.
#[test]
fn csk003_ac5_prover_profile_ids_equal_spec_2_2_and_toolchain_pins() {
    let code: Vec<String> = profiles().iter().map(|p| p.key().to_string()).collect();
    assert_eq!(
        code.len(),
        set(code.iter().cloned()).len(),
        "duplicate ids in ProverProfile::ALL: {code:?}"
    );
    let spec = set(spec_tables::spec_profiles().into_iter().map(|(p, _)| p));
    assert_eq!(
        set(code.iter().cloned()),
        spec,
        "ProverProfile::ALL vs SPEC 2.2"
    );
    assert_eq!(
        set(code.iter().cloned()),
        set(spec_tables::toolchain_profiles()),
        "ProverProfile::ALL vs pins/zk-diff-harness/toolchain.json profiles"
    );
    assert_eq!(
        set(code.iter().cloned()),
        set(["oz".to_string(), "nethermind".to_string()]),
        "M3: stock profiles only (SPEC 3.4 `prover_profile`: `oz` or `nethermind`)"
    );
}

/// SPEC 3.4 header `prover_profile` and C10: each profile round-trips through `key`/`from_key` and
/// serde, and serde writes the same string as `key()`.
#[test]
fn csk003_ac5_prover_profile_round_trips_through_serde_and_key() {
    for p in profiles() {
        let k = p.key();
        assert_eq!(ProverProfile::from_key(k), Some(p), "from_key({k:?})");
        assert_eq!(serde_key(p), k, "serde must write key() for {p:?}");
        assert_eq!(serde_profile(k), Ok(p), "serde must read {k:?}");
    }
    for a in profiles() {
        for b in profiles() {
            assert_eq!(
                a == b,
                a.key() == b.key(),
                "distinct profiles must have distinct keys"
            );
        }
    }
}

/// C10: near-miss and unknown profile ids are rejected by `from_key` and by serde. The patched
/// profile id is rejected in M3 (moved to M3b, which changes this test with the user's approval).
#[test]
fn csk003_ac5_prover_profile_rejects_unknown_and_near_miss_ids() {
    for bad in [
        "",
        "OZ",
        "Oz",
        " oz",
        "oz ",
        "oz\0",
        "o",
        "ozz",
        "Nethermind",
        "NETHERMIND",
        "nethermind ",
        "nether_mind",
        "nethermind_main",
        "nethermind-main",
        PATCHED_PROFILE,
        "oz_libra_boundary",
        "libra_boundary",
        "stock",
        "default",
    ] {
        assert_eq!(ProverProfile::from_key(bad), None, "from_key({bad:?})");
        assert!(
            serde_profile(bad).is_err(),
            "serde accepted profile {bad:?}"
        );
    }
}

/// SPEC 2.2: "`oz` (default)". The code default is the profile the spec marks default.
#[test]
fn csk003_ac5_default_prover_profile_is_the_spec_default() {
    let defaults: Vec<String> = spec_tables::spec_profiles()
        .into_iter()
        .filter(|(_, d)| *d)
        .map(|(p, _)| p)
        .collect();
    assert_eq!(defaults, ["oz"], "SPEC 2.2 marks exactly one default, `oz`");
    assert_eq!(ProverProfile::default().key(), "oz");
}

/// AC5, C9: the code table equals the SPEC 3.3 table in both directions, `expected` and `label`
/// columns, over the whole domain. Every mismatch is listed, not only the first.
#[test]
fn csk003_ac5_expected_for_valid_proof_matches_spec_table_at_every_point() {
    let spec = spec_tables::expectation_table();
    let by_key: BTreeMap<_, _> = spec.iter().map(|r| (r.key(), r)).collect();
    assert_eq!(by_key.len(), spec.len(), "duplicate SPEC 3.3 rows");

    // Spec -> code: every spec row names ids the code parses.
    for r in &spec {
        assert!(
            VerifierId::from_key(&r.verifier).is_some(),
            "SPEC row verifier {r:?}"
        );
        assert!(
            ProverProfile::from_key(&r.profile).is_some(),
            "SPEC row profile {r:?}"
        );
    }

    // Code -> spec: every point of the code domain has a row with the same answer and label.
    let mut mismatches = Vec::new();
    let points = domain();
    for &(v, f, p) in &points {
        let k = point_key(v, f, p);
        let Some(row) = by_key.get(&k) else {
            mismatches.push(format!("{k:?}: no SPEC 3.3 row"));
            continue;
        };
        let got = serde_key(expected_for_valid_proof(v, f, p));
        if got != row.expected {
            mismatches.push(format!(
                "{k:?}: code expects {got}, SPEC says {}",
                row.expected
            ));
        }
        let label = valid_proof_label(v, f, p);
        if label != row.label {
            mismatches.push(format!(
                "{k:?}: code label {label:?}, SPEC label {:?}",
                row.label
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "code vs SPEC 3.3:\n{}",
        mismatches.join("\n")
    );
    assert_eq!(
        points.len(),
        spec.len(),
        "code domain and SPEC 3.3 differ in size"
    );
    assert_eq!(
        points.len(),
        16,
        "4 verifiers x 2 flavours x 2 stock profiles"
    );
}

/// C6/C9 negative: the superseded rule "accept iff F is in V's claimed flavours" (SPEC 3.3) differs
/// from the new table at exactly the fixed pin's ZK rows. An implementation that reuses
/// `claimed_flavours()` expects `accept` there and fails this test.
#[test]
fn csk003_ac5_fixed_pr38_rejects_stock_zk_proofs_although_it_claims_zk() {
    let pr38 = VerifierId::from_key("nethermind_pr38").expect("known id");
    assert!(
        pr38.claimed_flavours()
            .contains(&ProofFlavour::UltraKeccakZk),
        "precondition: SPEC 2.3 says the fixed pin claims both flavours"
    );
    for p in profiles() {
        assert_eq!(
            expected_for_valid_proof(pr38, ProofFlavour::UltraKeccakZk, p),
            Expectation::Reject,
            "fixed nethermind_pr38 must be expected to reject stock ZK proofs under {}",
            p.key()
        );
        assert_eq!(
            valid_proof_label(pr38, ProofFlavour::UltraKeccakZk, p),
            "format change, upstream fix (not a regression)"
        );
        assert_eq!(
            expected_for_valid_proof(pr38, ProofFlavour::UltraKeccak, p),
            Expectation::Accept,
            "fixed nethermind_pr38 non-ZK under {}",
            p.key()
        );
    }

    let old_rule = |v: VerifierId, f: ProofFlavour| {
        if v.claimed_flavours().contains(&f) {
            Expectation::Accept
        } else {
            Expectation::Reject
        }
    };
    let differs: BTreeSet<_> = domain()
        .into_iter()
        .filter(|&(v, f, p)| expected_for_valid_proof(v, f, p) != old_rule(v, f))
        .map(|(v, f, p)| point_key(v, f, p))
        .collect();
    let want: BTreeSet<_> = profiles()
        .into_iter()
        .map(|p| point_key(pr38, ProofFlavour::UltraKeccakZk, p))
        .collect();
    assert_eq!(
        differs, want,
        "the new table departs from the old rule only at the fixed pin's ZK rows"
    );
}

/// SPEC 3.3: "The control (`nethermind_main`) MUST reject every ZK proof", under every profile.
/// Guards a control that silently accepts ZK, which would stop it being a control.
#[test]
fn csk003_ac5_control_is_expected_to_reject_every_zk_proof() {
    let controls: Vec<VerifierId> = VerifierId::KNOWN
        .into_iter()
        .filter(|v| v.is_control())
        .collect();
    assert_eq!(
        controls.iter().map(|v| v.key()).collect::<Vec<_>>(),
        ["nethermind_main"],
        "exactly one control, so this test is not vacuous"
    );
    let zk: Vec<ProofFlavour> = ProofFlavour::ALL
        .into_iter()
        .filter(|f| f.uses_zk_flag())
        .collect();
    assert!(!zk.is_empty());
    for v in controls {
        for &f in &zk {
            for p in profiles() {
                assert_eq!(
                    expected_for_valid_proof(v, f, p),
                    Expectation::Reject,
                    "{} must be expected to reject {f:?} under {}",
                    v.key(),
                    p.key()
                );
            }
        }
    }
}

/// C7 negative: the known-vulnerable control is expected to accept valid proofs of both flavours
/// under every stock profile. If it were `reject`, its ZK base proofs would be "not accepted" and
/// every ZK negative cell on it uninformative, so the control would show nothing.
#[test]
fn csk003_ac5_vulnerable_control_is_expected_to_accept_valid_proofs_of_both_flavours() {
    let v = VerifierId::from_key("nethermind_pr38_vulnerable").expect("known id (S3)");
    for f in ProofFlavour::ALL {
        for p in profiles() {
            assert_eq!(
                expected_for_valid_proof(v, f, p),
                Expectation::Accept,
                "nethermind_pr38_vulnerable {f:?} under {}",
                p.key()
            );
        }
    }
}

/// C6 negative: no valid-proof expectation is `none` anywhere in the domain. A `none` would exempt
/// those positive cells from the violation rule, so a verifier that wrongly rejects (or accepts)
/// there would go unnoticed.
#[test]
fn csk003_ac5_no_valid_proof_expectation_is_none() {
    let nones: Vec<_> = domain()
        .into_iter()
        .filter(|&(v, f, p)| expected_for_valid_proof(v, f, p) == Expectation::None)
        .map(|(v, f, p)| point_key(v, f, p))
        .collect();
    assert!(
        nones.is_empty(),
        "valid-proof expectation is `none` at {nones:?}"
    );
}
