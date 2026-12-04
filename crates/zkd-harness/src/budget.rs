// SPDX-License-Identifier: Apache-2.0
//! Soroban resource summary. Metering itself happens inside the adapters (they read the Soroban
//! test `Env` budget around the verification call, ZKD-008); this module only aggregates and
//! compares with the network limits.

use sik_zkd_core::matrix::{CaseKind, Cell};
use sik_zkd_core::verifier::VerifierId;

/// Per-transaction CPU instruction limit on mainnet, decoded with `stellar network settings` on
/// 2026-10-29 [P: zk_verifier_deep_dive.md section 3.2]. Validator-configurable; re-read before use.
pub const TX_CPU_LIMIT: u64 = 400_000_000;
/// Per-transaction memory limit in bytes (40 MiB) [P: same source].
pub const TX_MEMORY_LIMIT: u64 = 41_943_040;

/// Worst observed cost for one verifier over all metered positive cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetRow {
    /// Verifier.
    pub verifier: VerifierId,
    /// Maximum CPU instructions seen.
    pub max_cpu: u64,
    /// Maximum memory bytes seen.
    pub max_memory: u64,
    /// Fraction of the CPU limit, in basis points (1/100 of a percent).
    pub cpu_bps: u64,
    /// Over either limit?
    pub over_limit: bool,
}

/// Aggregate the metered positive cells per verifier. Cells without metering are skipped.
pub fn summarise(cells: &[Cell]) -> Vec<BudgetRow> {
    let mut rows: Vec<BudgetRow> = Vec::new();
    for v in VerifierId::KNOWN {
        let metered: Vec<&Cell> = cells
            .iter()
            .filter(|c| {
                c.verifier == v && c.case == CaseKind::Positive && c.cpu_instructions.is_some()
            })
            .collect();
        if metered.is_empty() {
            continue;
        }
        let max_cpu = metered
            .iter()
            .filter_map(|c| c.cpu_instructions)
            .max()
            .unwrap_or(0);
        let max_memory = metered
            .iter()
            .filter_map(|c| c.memory_bytes)
            .max()
            .unwrap_or(0);
        rows.push(BudgetRow {
            verifier: v,
            max_cpu,
            max_memory,
            cpu_bps: max_cpu * 10_000 / TX_CPU_LIMIT,
            over_limit: max_cpu > TX_CPU_LIMIT || max_memory > TX_MEMORY_LIMIT,
        });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_zkd_core::circuit::CircuitId;
    use sik_zkd_core::flavour::ProofFlavour;
    use sik_zkd_core::matrix::Expectation;
    use sik_zkd_core::verifier::Verdict;

    fn cell(v: VerifierId, cpu: Option<u64>, mem: Option<u64>) -> Cell {
        Cell {
            verifier: v,
            circuit: CircuitId::Transfer,
            proof_flavour: ProofFlavour::UltraKeccakZk,
            case: CaseKind::Positive,
            required_flavour: None,
            input_sha256: String::new(),
            oracle_verdict: None,
            expected: Expectation::Accept,
            verdict: Verdict::Accept,
            reject_kind: None,
            detail: String::new(),
            cpu_instructions: cpu,
            memory_bytes: mem,
        }
    }

    #[test]
    fn takes_the_maximum_and_computes_basis_points() {
        let rows = summarise(&[
            cell(VerifierId::PerchZk, Some(100_000_000), Some(1)),
            cell(VerifierId::PerchZk, Some(131_000_000), Some(5_300_000)),
            cell(VerifierId::NethermindMain, None, None),
        ]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].max_cpu, 131_000_000);
        assert_eq!(rows[0].cpu_bps, 3275); // 32.75 %
        assert!(!rows[0].over_limit);
    }

    #[test]
    fn flags_over_limit() {
        let rows = summarise(&[cell(
            VerifierId::NethermindPr38,
            Some(TX_CPU_LIMIT + 1),
            Some(0),
        )]);
        assert!(rows[0].over_limit);
    }
}
