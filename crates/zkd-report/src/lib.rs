// SPDX-License-Identifier: Apache-2.0
//! Render a [`ResultMatrix`] as Markdown (for upstream reviewers) and JSON (for machines).
//! Both outputs start with the evidence notice and the G-ZK status; the generator refuses to
//! render a matrix that lacks them.

use sik_zkd_core::error::{Result, ZkdError};
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::{
    CaseKind, Cell, Expectation, MATRIX_SCHEMA_VERSION, MATRIX_SCHEMA_VERSION_V2, RegressionRow,
    ResultMatrix,
};
use sik_zkd_core::pins::ForgeryPins;
use sik_zkd_core::profile::expected_for_regression;
use sik_zkd_core::verifier::{Verdict, VerifierId};
use sik_zkd_harness::budget;
use sik_zkd_harness::stats::WITNESS_HIDING_DISCLAIMER;
use std::fmt::Write as _;

fn check(m: &ResultMatrix) -> Result<()> {
    let bad = |why: &str| Err(ZkdError::InvalidInput(format!("{}: {why}", m.schema)));
    // `/3` names its prover profile and carries `regressions` (C15); `/2` has neither, and its
    // verifier enum predates the known-vulnerable control (SPEC 3.4).
    if m.schema == MATRIX_SCHEMA_VERSION {
        if m.prover_profile.is_none() || m.regressions.is_none() {
            return bad("needs prover_profile and regressions");
        }
    } else if m.schema == MATRIX_SCHEMA_VERSION_V2 {
        let v2_id = |v: VerifierId| v != VerifierId::NethermindPr38Vulnerable;
        if m.prover_profile.is_some() || m.regressions.is_some() {
            return bad("has no prover_profile or regressions");
        }
        if !(m.verifiers.iter().all(|r| v2_id(r.verifier))
            && m.cells.iter().all(|c| v2_id(c.verifier)))
        {
            return bad("verifier id not in the /2 enum");
        }
    } else {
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

/// The `zkd report` row checks (SPEC 3.4 "Regression-row checks"): every `regressions[]` row
/// must name an artefact pinned in `forgeries` with its `rev`, carry that artefact's combined
/// SHA-256 from `combined` (an artefact with no entry there is refused, SPEC 2.4), name a
/// verifier in that artefact's `publish_verdicts_for` (SPEC 5a) and the SPEC 3.3 regression
/// expectation for that verifier and artefact. Comparisons are exact. A `/2` matrix and
/// `regressions: []` pass. Not run by [`to_markdown`] or [`to_json`]; the `zkd report` command
/// runs it before it creates or writes anything. Does not check the set of rows (completeness,
/// repeats) or the verdicts.
pub fn check_regressions(
    m: &ResultMatrix,
    forgeries: &ForgeryPins,
    combined: &[(&str, &str)],
) -> Result<()> {
    for (i, r) in m.regressions.iter().flatten().enumerate() {
        let refuse = |field: &str, why: &str| {
            Err(ZkdError::InvalidInput(format!(
                "regressions[{i}] ({}, artefact {:?}): {field} {why}",
                r.verifier.key(),
                r.artefact_id
            )))
        };
        let Some(a) = forgeries.artefacts.iter().find(|a| a.id == r.artefact_id) else {
            return refuse("artefact_id", "is not pinned in forgeries.json");
        };
        if r.source_rev != a.rev {
            return refuse("source_rev", "is not the pinned rev of the artefact");
        }
        match combined.iter().find(|(id, _)| *id == r.artefact_id) {
            None => return refuse("artefact_sha256", "has no pinned combined value (SPEC 2.4)"),
            Some((_, v)) if r.artefact_sha256 != *v => {
                return refuse("artefact_sha256", "differs from the pinned combined value");
            }
            Some(_) => {}
        }
        if !a.publish_verdicts_for.contains(&r.verifier) {
            return refuse("verifier", "is not in the artefact's publish_verdicts_for");
        }
        if expected_for_regression(r.verifier, &r.artefact_id) != Some(r.expected) {
            return refuse(
                "expected",
                "differs from the SPEC 3.3 regression expectation",
            );
        }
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

fn expectation_name(e: Expectation) -> &'static str {
    match e {
        Expectation::Accept => "accept",
        Expectation::Reject => "reject",
        Expectation::None => "none",
    }
}

/// A regression row is a violation in the same sense as a cell (SPEC 3.3): its `verdict` differs
/// from its `expected`. `Expectation::None` never violates; the matrix parser refuses it for a row,
/// so only a row built in code can carry it.
fn row_violates(r: &RegressionRow) -> bool {
    match r.expected {
        Expectation::Accept => r.verdict != Verdict::Accept,
        Expectation::Reject => r.verdict != Verdict::Reject,
        Expectation::None => false,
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

/// One line: each CRLF, CR or LF (CommonMark line endings) becomes a space. `report.json` keeps
/// the original value.
fn one_line(v: &str) -> String {
    v.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

/// A table cell showing `v` as text: [`one_line`], then every ASCII punctuation character except
/// `-` backslash-escaped. CommonMark reads a backslash-escaped ASCII punctuation character as that
/// character, so none of them opens emphasis, a link, a code span or an HTML tag, and an escaped
/// `|` does not open a new cell (C10, review A1). `-` is left as is: it has no inline meaning and a
/// cell holds no blocks. Not covered (review C5): a renderer may still link or format the escaped
/// text, as with GitHub mentions, issue references or bare-URL autolinks [I]; this is not checked.
/// Every other character passes unchanged: letters, digits, `-`, ASCII space, tab, the C0
/// control characters other than CR and LF (NUL, BS, VT, FF and ESC among them), DEL and non-ASCII
/// characters. So those control characters, DEL, and Unicode bidi, zero-width and line or
/// paragraph separator characters reach the output; backspaces can hide a character from a reader
/// of the file in a terminal [I] (B3, S10).
fn md_text_cell(v: &str) -> String {
    let mut out = String::new();
    for c in one_line(v).chars() {
        if c.is_ascii_punctuation() && c != '-' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A table cell showing `v` in a code span: [`one_line`], then `\` written as `\\` and `|` as `\|`
/// for the table (GFM splits cells before inline parsing), delimited by a backtick run longer than
/// any inside the value, padded with a space when the value starts or ends with a backtick or a
/// space (CommonMark strips one space each side), so the value cannot close the span early (review
/// A1). Nothing else is changed. Not covered (review C5): what a renderer does with the text inside
/// the span is not checked, and non-ASCII characters, Unicode bidi, zero-width and line or
/// paragraph separator characters included, reach the output (B3, S10).
fn md_code_cell(v: &str) -> String {
    let body = one_line(v).replace('\\', "\\\\").replace('|', "\\|");
    let longest = body.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    let pad = if body.starts_with(['`', ' ']) || body.ends_with(['`', ' ']) {
        " "
    } else {
        ""
    };
    format!("{fence}{pad}{body}{pad}{fence}")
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
    match m.prover_profile {
        Some(p) => {
            let _ = writeln!(s, "- Prover profile: `{}`", p.key());
        }
        None => {
            let _ = writeln!(
                s,
                "- Prover profile: not recorded (a `{}` file predates prover profiles)",
                m.schema
            );
        }
    }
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
    let row_violations: Vec<&RegressionRow> = m
        .regressions
        .iter()
        .flatten()
        .filter(|r| row_violates(r))
        .collect();
    let cells_violate = !violations.is_empty();
    if !cells_violate && row_violations.is_empty() {
        let _ = writeln!(s, "None recorded.");
    }
    if cells_violate {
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
                md_text_cell(&case),
                c.expected,
                verdict_glyph(c.verdict),
                md_text_cell(&c.detail)
            );
        }
    }
    if !row_violations.is_empty() {
        if cells_violate {
            let _ = writeln!(s);
        }
        let _ = writeln!(
            s,
            "| Artefact | Verifier | Expected | Observed | Detail |\n|---|---|---|---|---|"
        );
        for r in row_violations {
            let _ = writeln!(
                s,
                "| {} | `{}` | {} | {} | {} |",
                md_code_cell(&r.artefact_id),
                r.verifier.key(),
                expectation_name(r.expected),
                verdict_glyph(r.verdict),
                md_text_cell(&r.detail)
            );
        }
    }

    let _ = writeln!(s, "\n## Regression family (published artefacts)\n");
    match &m.regressions {
        None => {
            let _ = writeln!(
                s,
                "No regression rows: a `{}` file predates the regression family.",
                m.schema
            );
        }
        Some(rows) if rows.is_empty() => {
            let _ = writeln!(s, "This matrix file has no regression rows.");
        }
        Some(rows) => {
            let _ = writeln!(
                s,
                "| Artefact | Verifier | Expected | Observed | Reject kind | Detail | CPU instructions | Memory bytes | Artefact SHA-256 | Source rev |\n|---|---|---|---|---|---|---|---|---|---|"
            );
            for r in rows {
                let opt = |x: Option<u64>| x.map_or("-".to_string(), |x| x.to_string());
                let _ = writeln!(
                    s,
                    "| {} | `{}` | {} | {} | {} | {} | {} | {} | {} | {} |",
                    md_code_cell(&r.artefact_id),
                    r.verifier.key(),
                    expectation_name(r.expected),
                    verdict_glyph(r.verdict),
                    r.reject_kind
                        .as_ref()
                        .map_or("-".to_string(), |k| format!("{k:?}")),
                    md_text_cell(&r.detail),
                    opt(r.cpu_instructions),
                    opt(r.memory_bytes),
                    md_code_cell(&r.artefact_sha256),
                    md_code_cell(&r.source_rev)
                );
            }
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
        let mut m = ResultMatrix::for_profile(
            "2026-10-31",
            "t",
            "ddc327e",
            sik_zkd_core::profile::ProverProfile::Oz,
        );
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
