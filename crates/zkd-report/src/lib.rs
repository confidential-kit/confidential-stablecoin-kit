// SPDX-License-Identifier: Apache-2.0
//! Render a [`ResultMatrix`] as Markdown (for upstream reviewers) and JSON (for machines).
//! Both outputs start with the evidence notice and the G-ZK status; the generator refuses to
//! render a matrix that lacks them.

use sik_zkd_core::error::{Result, ZkdError};
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::{CaseKind, Cell, MATRIX_SCHEMA_VERSION, ResultMatrix};
use sik_zkd_core::verifier::{Verdict, VerifierId};
use sik_zkd_harness::budget;
use sik_zkd_harness::stats::WITNESS_HIDING_DISCLAIMER;
use std::fmt::Write as _;

fn check(m: &ResultMatrix) -> Result<()> {
    if m.schema != MATRIX_SCHEMA_VERSION {
        return Err(ZkdError::InvalidInput(format!(
            "unknown schema {}",
            m.schema
        )));
    }
    if m.notice != sik_zkd_core::EVIDENCE_NOTICE || m.gate_status != sik_zkd_core::G_ZK_STATUS {
        return Err(ZkdError::InvalidInput(
            "matrix is missing the mandatory evidence notice or G-ZK status".into(),
        ));
    }
    Ok(())
}

/// Pretty JSON, after the same checks as the Markdown renderer.
pub fn to_json(m: &ResultMatrix) -> Result<String> {
    check(m)?;
    Ok(serde_json::to_string_pretty(m)? + "\n")
}

fn verdict_glyph(v: Verdict) -> &'static str {
    match v {
        Verdict::Accept => "accept",
        Verdict::Reject => "reject",
        Verdict::Crash => "CRASH",
        Verdict::Unsupported => "n/a",
    }
}

fn flavour_name(f: ProofFlavour) -> &'static str {
    match f {
        ProofFlavour::UltraKeccak => "non-ZK",
        ProofFlavour::UltraKeccakZk => "ZK",
    }
}

fn cell_for<'a>(m: &'a ResultMatrix, v: VerifierId, c: &Cell) -> Option<&'a Cell> {
    m.cells.iter().find(|x| {
        x.verifier == v
            && x.circuit == c.circuit
            && x.proof_flavour == c.proof_flavour
            && x.case == c.case
    })
}

/// Human name of a cell's case (`valid proof` or the mutation name).
pub fn case_name(c: &Cell) -> String {
    match &c.case {
        CaseKind::Positive => "valid proof".to_string(),
        CaseKind::Negative(n) => n.clone(),
    }
}

/// Case family of a negative case name (for summaries).
pub fn case_family(name: &str) -> &'static str {
    if name.starts_with("fuzz_flip_bit") {
        "seeded single-bit fuzz"
    } else if name.contains("from_other_circuit") {
        "cross-circuit (proof or VK of another circuit)"
    } else if name.contains("required") {
        "flavour enforcement"
    } else if name.contains("public_input") {
        "public inputs (value, order, count, alignment)"
    } else {
        "proof bytes (flip, non-canonical, length)"
    }
}

fn family_counts(neg: &[&Cell]) -> Vec<(&'static str, usize, usize, usize, usize)> {
    let mut fams: Vec<&'static str> = Vec::new();
    for c in neg {
        let f = case_family(&case_name(c));
        if !fams.contains(&f) {
            fams.push(f);
        }
    }
    fams.into_iter()
        .map(|f| {
            let mine: Vec<&&Cell> = neg
                .iter()
                .filter(|c| case_family(&case_name(c)) == f)
                .collect();
            let n = |v: Verdict| mine.iter().filter(|c| c.verdict == v).count();
            (
                f,
                mine.len(),
                n(Verdict::Reject),
                n(Verdict::Accept),
                n(Verdict::Crash),
            )
        })
        .collect()
}

/// Whether a cell can be compared with the native oracle.
pub fn comparable(c: &Cell) -> bool {
    let judged = c.required_flavour.unwrap_or(c.proof_flavour);
    c.oracle_verdict.is_some()
        && matches!(c.verdict, Verdict::Accept | Verdict::Reject)
        && c.verifier.claimed_flavours().contains(&judged)
}

/// Markdown report.
pub fn to_markdown(m: &ResultMatrix) -> Result<String> {
    check(m)?;
    let mut s = String::new();
    let _ = writeln!(s, "# ZK verifier differential report\n");
    let _ = writeln!(s, "> {}\n", m.notice);
    let _ = writeln!(s, "- Gate status: **{}**", m.gate_status);
    let _ = writeln!(s, "- Generated on: {}", m.generated_on);
    let _ = writeln!(s, "- Toolchain: {}", m.toolchain);
    let _ = writeln!(s, "- OZ circuits commit: `{}`\n", m.circuits_rev);

    let _ = writeln!(s, "## Verifiers under test\n");
    let _ = writeln!(
        s,
        "| Verifier | Repo | Commit | Licence | Audit status |\n|---|---|---|---|---|"
    );
    for v in &m.verifiers {
        let _ = writeln!(
            s,
            "| `{}` | {} | `{}` | {} | {} |",
            v.verifier.key(),
            v.repo,
            v.rev,
            v.licence,
            v.audit_status
        );
    }

    let positives: Vec<&Cell> = m
        .cells
        .iter()
        .filter(|c| {
            c.case == CaseKind::Positive
                && c.verifier
                    == m.verifiers
                        .first()
                        .map_or(VerifierId::NethermindMain, |v| v.verifier)
        })
        .collect();
    let _ = writeln!(s, "\n## Valid proofs: accept/reject agreement\n");
    let mut head = String::from("| Circuit | Proof | native `bb verify` |");
    let mut rule = String::from("|---|---|---|");
    for v in &m.verifiers {
        let _ = write!(head, " `{}` |", v.verifier.key());
        rule.push_str("---|");
    }
    let _ = writeln!(s, "{head}\n{rule}");
    for p in positives {
        let _ = write!(
            s,
            "| {} | {} | {} |",
            p.circuit.stem(),
            flavour_name(p.proof_flavour),
            p.oracle_verdict.map_or("not run", verdict_glyph)
        );
        for v in &m.verifiers {
            let txt = cell_for(m, v.verifier, p).map_or("-", |c| verdict_glyph(c.verdict));
            let _ = write!(s, " {txt} |");
        }
        let _ = writeln!(s);
    }

    let neg: Vec<&Cell> = m
        .cells
        .iter()
        .filter(|c| matches!(c.case, CaseKind::Negative(_)))
        .collect();
    let _ = writeln!(s, "\n## Negative tests (all must reject cleanly)\n");
    let _ = writeln!(
        s,
        "| Verifier | Cases | Rejected | Accepted | Crashed | No entry point (no expectation) |\n|---|---|---|---|---|---|"
    );
    for v in &m.verifiers {
        let mine: Vec<&&Cell> = neg.iter().filter(|c| c.verifier == v.verifier).collect();
        let count = |x: Verdict| mine.iter().filter(|c| c.verdict == x).count();
        let _ = writeln!(
            s,
            "| `{}` | {} | {} | {} | {} | {} |",
            v.verifier.key(),
            mine.len(),
            count(Verdict::Reject),
            count(Verdict::Accept),
            count(Verdict::Crash),
            count(Verdict::Unsupported)
        );
    }
    let _ = writeln!(s, "\nBy case family (all verifiers, all circuits):\n");
    let _ = writeln!(
        s,
        "| Family | Cells | Rejected | Accepted | Crashed |\n|---|---|---|---|---|"
    );
    for (fam, n, r, a, c) in family_counts(&neg) {
        let _ = writeln!(s, "| {fam} | {n} | {r} | {a} | {c} |");
    }

    let _ = writeln!(
        s,
        "\n## Agreement with the native reference (`bb verify`)\n"
    );
    let _ = writeln!(
        s,
        "A cell is compared when the verifier claims the flavour the case is judged under and returned accept or reject. \
         Agreement with bb is evidence of port fidelity for these inputs, not of security (bb's own `--zk` mode is not independently audited here).\n"
    );
    let _ = writeln!(
        s,
        "| Verifier | Compared | Agree | Disagree |\n|---|---|---|---|"
    );
    let mut disagreements: Vec<&Cell> = Vec::new();
    for v in &m.verifiers {
        let cmp: Vec<&Cell> = m
            .cells
            .iter()
            .filter(|c| c.verifier == v.verifier && comparable(c))
            .collect();
        let dis: Vec<&Cell> = cmp
            .iter()
            .copied()
            .filter(|c| c.oracle_verdict != Some(c.verdict))
            .collect();
        let _ = writeln!(
            s,
            "| `{}` | {} | {} | {} |",
            v.verifier.key(),
            cmp.len(),
            cmp.len() - dis.len(),
            dis.len()
        );
        disagreements.extend(dis);
    }
    if !disagreements.is_empty() {
        let _ = writeln!(
            s,
            "\n| Verifier | Circuit | Proof | Case | bb | Verifier | Input SHA-256 |\n|---|---|---|---|---|---|---|"
        );
        for c in disagreements {
            let _ = writeln!(
                s,
                "| `{}` | {} | {} | {} | {} | {} | `{}` |",
                c.verifier.key(),
                c.circuit.stem(),
                flavour_name(c.proof_flavour),
                case_name(c),
                c.oracle_verdict.map_or("not run", verdict_glyph),
                verdict_glyph(c.verdict),
                c.input_sha256
            );
        }
    }

    let _ = writeln!(s, "\n## Violations\n");
    let violations: Vec<&Cell> = m.violations().collect();
    if violations.is_empty() {
        let _ = writeln!(s, "None recorded.");
    } else {
        let _ = writeln!(
            s,
            "| Verifier | Circuit | Proof | Case | Expected | Observed | Detail |\n|---|---|---|---|---|---|---|"
        );
        for c in violations {
            let case = case_name(c);
            let _ = writeln!(
                s,
                "| `{}` | {} | {} | {} | {:?} | {} | {} |",
                c.verifier.key(),
                c.circuit.stem(),
                flavour_name(c.proof_flavour),
                case,
                c.expected,
                verdict_glyph(c.verdict),
                c.detail.replace('|', "\\|")
            );
        }
    }

    let _ = writeln!(s, "\n## Soroban resource use (positive cases, metered)\n");
    let rows = budget::summarise(&m.cells);
    if rows.is_empty() {
        let _ = writeln!(s, "No metered cells in this run.");
    } else {
        let _ = writeln!(
            s,
            "| Verifier | Max CPU instructions | % of 400M limit | Max memory bytes | Over limit |\n|---|---|---|---|---|"
        );
        for r in rows {
            let _ = writeln!(
                s,
                "| `{}` | {} | {}.{:02} | {} | {} |",
                r.verifier.key(),
                r.max_cpu,
                r.cpu_bps / 100,
                r.cpu_bps % 100,
                r.max_memory,
                r.over_limit
            );
        }
    }

    let metered: Vec<&Cell> = m
        .cells
        .iter()
        .filter(|c| {
            c.case == CaseKind::Positive
                && c.verdict == Verdict::Accept
                && c.cpu_instructions.is_some()
        })
        .collect();
    if !metered.is_empty() {
        let _ = writeln!(s, "\nPer accepted valid proof:\n");
        let _ = writeln!(
            s,
            "| Verifier | Circuit | Proof | CPU instructions | Memory bytes |\n|---|---|---|---|---|"
        );
        for c in metered {
            let _ = writeln!(
                s,
                "| `{}` | {} | {} | {} | {} |",
                c.verifier.key(),
                c.circuit.stem(),
                flavour_name(c.proof_flavour),
                c.cpu_instructions.unwrap_or(0),
                c.memory_bytes.map_or("-".to_string(), |x| x.to_string())
            );
        }
    }

    let _ = writeln!(
        s,
        "\nSelf-reported figures for comparison only (different circuits and setups, not confirmed by this run): PR #38 body 135.1M CPU / 7.17 MB; Perch `docs/zk/measurements.md` 131.0M CPU / 5.3 MB; Nethermind blog about 80M for the non-ZK verifier."
    );
    let _ = writeln!(
        s,
        "\n## Witness-hiding sanity check\n\n{WITNESS_HIDING_DISCLAIMER}\n"
    );
    if m.witness_hiding.is_empty() {
        let _ = writeln!(s, "Not run.");
    } else {
        let _ = writeln!(
            s,
            "| Circuit | Proof | Proofs | Distinct | Mean differing words | As expected |\n|---|---|---|---|---|---|"
        );
        for r in &m.witness_hiding {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {:.3} | {} |",
                r.circuit.stem(),
                flavour_name(r.flavour),
                r.proofs,
                r.distinct,
                r.mean_word_difference,
                r.matches_expectation
            );
        }
    }

    let _ = writeln!(s, "\n## What this report does not show\n");
    let _ = writeln!(
        s,
        "- It does not show any verifier is sound, complete or zero-knowledge."
    );
    let _ = writeln!(
        s,
        "- Adoption by OpenZeppelin's registry needs a merged, released and audited Nethermind (or other maintained) crate; this report is input to that review, not a substitute."
    );
    let _ = writeln!(
        s,
        "- Budget numbers are from the Soroban test host's cost model (each verifier compiled to Wasm and invoked once per case), not a live network."
    );
    let _ = writeln!(
        s,
        "- Zero accepted negative cases means no violation among the cases run; it does not mean no accepting input exists."
    );
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_zkd_core::circuit::CircuitId;
    use sik_zkd_core::matrix::{Expectation, VerifierRecord};

    fn sample() -> ResultMatrix {
        let mut m = ResultMatrix::new("2026-10-31", "nargo 1.0.0-beta.11, bb 0.87.0", "ddc327eb");
        m.verifiers.push(VerifierRecord {
            verifier: VerifierId::PerchZk,
            repo: "https://github.com/stellar-registry/perch".into(),
            rev: "2258433".into(),
            licence: "Apache-2.0".into(),
            audit_status: "ZK delta unaudited".into(),
        });
        let mut c = Cell {
            verifier: VerifierId::PerchZk,
            circuit: CircuitId::Register,
            proof_flavour: ProofFlavour::UltraKeccakZk,
            case: CaseKind::Positive,
            required_flavour: None,
            input_sha256: String::new(),
            oracle_verdict: Some(Verdict::Accept),
            expected: Expectation::Accept,
            verdict: Verdict::Accept,
            reject_kind: None,
            detail: String::new(),
            cpu_instructions: Some(131_000_000),
            memory_bytes: Some(5_300_000),
        };
        m.cells.push(c.clone());
        c.case = CaseKind::Negative("empty_proof".into());
        c.expected = Expectation::Reject;
        c.verdict = Verdict::Crash;
        c.detail = "panicked | oops".into();
        m.cells.push(c);
        m
    }

    #[test]
    fn markdown_leads_with_the_notice_and_lists_violations() {
        let md = to_markdown(&sample()).unwrap();
        assert!(md.contains("not an audit"));
        assert!(md.contains("G-ZK: CLOSED"));
        assert!(md.contains("| `perch_zk` | 1 | 0 | 0 | 1 |"));
        assert!(md.contains("panicked \\| oops"));
        assert!(md.contains("32.75"));
        assert!(md.contains("NOT a proof of zero-knowledge"));
    }

    #[test]
    fn refuses_a_matrix_without_the_notice() {
        let mut m = sample();
        m.notice = String::new();
        assert!(to_markdown(&m).is_err());
        assert!(to_json(&m).is_err());
    }

    #[test]
    fn families_and_oracle_comparability() {
        assert_eq!(case_family("fuzz_flip_bit@3.1"), "seeded single-bit fuzz");
        assert_eq!(
            case_family("proof_from_other_circuit:clawback"),
            "cross-circuit (proof or VK of another circuit)"
        );
        assert_eq!(case_family("wrong_required_flavour"), "flavour enforcement");
        assert_eq!(
            case_family("swap_public_inputs@0,5"),
            "public inputs (value, order, count, alignment)"
        );
        assert_eq!(
            case_family("empty_proof"),
            "proof bytes (flip, non-canonical, length)"
        );
        let m = sample();
        let c = &m.cells[0];
        assert!(comparable(c));
        let mut ctl = c.clone();
        ctl.verifier = VerifierId::NethermindMain; // does not claim ZK: not compared
        assert!(!comparable(&ctl));
        let md = to_markdown(&m).unwrap();
        assert!(md.contains("Agreement with the native reference"));
        assert!(md.contains("| `perch_zk` | 1 | 1 | 0 |"), "{md}");
    }

    #[test]
    fn json_round_trips() {
        let m = sample();
        let back: ResultMatrix = serde_json::from_str(&to_json(&m).unwrap()).unwrap();
        assert_eq!(back, m);
    }
}

#[cfg(test)]
mod schema_sync {
    use super::*;
    use serde_json::Value;

    const SCHEMA: &str = include_str!("../../../schemas/zk-diff-harness/result-matrix.schema.json");

    fn required(v: &Value) -> Vec<String> {
        let mut r: Vec<String> = v["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect();
        r.sort();
        r
    }

    fn keys(v: &Value) -> Vec<String> {
        let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
        k.sort();
        k
    }

    /// The schema's `required` lists must match the keys serde actually writes, so the schema
    /// cannot silently drift from the Rust types (a full validator is added by ZKD-026).
    #[test]
    fn schema_required_keys_match_serialised_keys() {
        let schema: Value = serde_json::from_str(SCHEMA).unwrap();
        let mut m = ResultMatrix::new("2026-10-31", "t", "ddc327e");
        m.verifiers.push(sik_zkd_core::matrix::VerifierRecord {
            verifier: VerifierId::PerchZk,
            repo: "r".into(),
            rev: "abcdef0".into(),
            licence: "l".into(),
            audit_status: "a".into(),
        });
        m.cells.push(Cell {
            verifier: VerifierId::PerchZk,
            circuit: sik_zkd_core::circuit::CircuitId::Register,
            proof_flavour: ProofFlavour::UltraKeccak,
            case: CaseKind::Negative("empty_proof".into()),
            required_flavour: None,
            input_sha256: String::new(),
            oracle_verdict: None,
            expected: sik_zkd_core::matrix::Expectation::Reject,
            verdict: Verdict::Reject,
            reject_kind: None,
            detail: String::new(),
            cpu_instructions: None,
            memory_bytes: None,
        });
        m.witness_hiding
            .push(sik_zkd_core::matrix::WitnessHidingRow {
                circuit: sik_zkd_core::circuit::CircuitId::Register,
                flavour: ProofFlavour::UltraKeccak,
                proofs: 2,
                distinct: 1,
                mean_word_difference: 0.0,
                matches_expectation: true,
            });
        let doc: Value = serde_json::from_str(&to_json(&m).unwrap()).unwrap();
        assert_eq!(required(&schema), keys(&doc));
        assert_eq!(
            required(&schema["$defs"]["verifier_record"]),
            keys(&doc["verifiers"][0])
        );
        assert_eq!(required(&schema["$defs"]["cell"]), keys(&doc["cells"][0]));
        assert_eq!(
            required(&schema["$defs"]["witness_hiding_row"]),
            keys(&doc["witness_hiding"][0])
        );
        assert_eq!(
            doc["cells"][0]["case"],
            serde_json::json!({"negative": "empty_proof"})
        );
        assert_eq!(doc["schema"], schema["properties"]["schema"]["const"]);
    }
}
