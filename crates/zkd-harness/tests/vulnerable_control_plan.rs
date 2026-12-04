// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC4, code part (step S3): the known-vulnerable control `nethermind_pr38_vulnerable` is
//! left out of the full-matrix plan by default (SPEC section 2.3: "It runs in the regression family
//! (section 5a) and is left out of the full-matrix plan unless named in `--verifiers`"), and the
//! budget summary covers it like every other verifier.
//!
//! The id is reached through `VerifierId::from_key` only (no variant name), so this file compiles
//! before S3 and fails at run time because the id does not resolve.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C7 / C18 scope: the known-forgeable verifier silently joins the full matrix, so the published
//!   matrix carries verdicts for a verifier whose results are meant for the regression family only
//!   (SPEC 5a), and the full-matrix run changes shape without anyone choosing it.
//! - C9 (lists stay exhaustive): the budget summary iterates a fixed id list that omits the new
//!   verifier, so its metered cost (including an over-limit cost) is silently dropped.

use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::{CaseKind, Cell, Expectation};
use sik_zkd_core::verifier::{Verdict, VerifierId};
use sik_zkd_harness::budget::{TX_CPU_LIMIT, TX_MEMORY_LIMIT, summarise};
use sik_zkd_harness::run::Plan;

const NEW_ID: &str = "nethermind_pr38_vulnerable";
/// The full-matrix verifiers of SPEC 2.3 (every row except the vulnerable control).
const FULL_MATRIX_IDS: [&str; 3] = ["nethermind_main", "nethermind_pr38", "perch_zk"];

fn id(key: &str) -> VerifierId {
    VerifierId::from_key(key)
        .unwrap_or_else(|| panic!("VerifierId::from_key({key:?}) must resolve (SPEC 2.3, AC4)"))
}

fn metered(v: VerifierId, cpu: u64, mem: u64) -> Cell {
    Cell {
        verifier: v,
        circuit: CircuitId::Register,
        proof_flavour: ProofFlavour::UltraKeccakZk,
        case: CaseKind::Positive,
        required_flavour: None,
        input_sha256: String::new(),
        oracle_verdict: None,
        expected: Expectation::Accept,
        verdict: Verdict::Accept,
        reject_kind: None,
        detail: String::new(),
        cpu_instructions: Some(cpu),
        memory_bytes: Some(mem),
    }
}

/// AC4: "excluded from the full-matrix plan by default". The default plan is exactly the three
/// full-matrix verifiers, and the vulnerable control is not among them.
#[test]
fn csk003_ac4_full_plan_excludes_the_vulnerable_control() {
    let vulnerable = id(NEW_ID);
    let plan = Plan::full();
    assert!(
        !plan.verifiers.contains(&vulnerable),
        "Plan::full() must not include {NEW_ID} (SPEC 2.3: regression family only)"
    );
    let mut got: Vec<&str> = plan.verifiers.iter().map(|v| v.key()).collect();
    got.sort_unstable();
    assert_eq!(
        got, FULL_MATRIX_IDS,
        "the full-matrix plan is the three SPEC 2.3 verifiers other than the vulnerable control"
    );
}

/// The budget summary has one row per verifier that has metered cells, the vulnerable control
/// included, at the limit boundaries (0, 1, limit, limit + 1).
#[test]
fn csk003_ac4_budget_summary_covers_every_verifier_including_the_vulnerable_control() {
    let vulnerable = id(NEW_ID);
    let mut all: Vec<VerifierId> = FULL_MATRIX_IDS.iter().map(|k| id(k)).collect();
    all.push(vulnerable);

    // Each verifier gets a distinct worst case so rows cannot be swapped unnoticed.
    let cases: [(u64, u64, bool); 4] = [
        (0, 0, false),
        (1, 1, false),
        (TX_CPU_LIMIT, TX_MEMORY_LIMIT, false),
        (TX_CPU_LIMIT + 1, TX_MEMORY_LIMIT + 1, true),
    ];
    for rot in 0..all.len() {
        let mut cells = Vec::new();
        let mut want = Vec::new();
        for (i, v) in all.iter().enumerate() {
            let (cpu, mem, over) = cases[(i + rot) % cases.len()];
            cells.push(metered(*v, cpu / 2, mem / 2));
            cells.push(metered(*v, cpu, mem));
            want.push((*v, cpu, mem, over));
        }
        let rows = summarise(&cells);
        for (v, cpu, mem, over) in want {
            let row = rows
                .iter()
                .find(|r| r.verifier == v)
                .unwrap_or_else(|| panic!("budget summary has no row for {}", v.key()));
            assert_eq!(row.max_cpu, cpu, "{} max_cpu", v.key());
            assert_eq!(row.max_memory, mem, "{} max_memory", v.key());
            assert_eq!(row.over_limit, over, "{} over_limit", v.key());
        }
        assert_eq!(rows.len(), all.len(), "one row per verifier, no extras");
    }

    // The vulnerable control alone still gets its row.
    let rows = summarise(&[metered(vulnerable, TX_CPU_LIMIT + 1, 0)]);
    assert_eq!(rows.len(), 1, "a lone {NEW_ID} cell must be summarised");
    assert!(rows[0].over_limit);
}
