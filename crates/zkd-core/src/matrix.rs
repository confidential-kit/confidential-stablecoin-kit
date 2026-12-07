// SPDX-License-Identifier: Apache-2.0
//! The result matrix: what the report generator renders and what `schemas/zk-diff-harness/result-matrix.schema.json`
//! validates. One [`Cell`] per (verifier, circuit, case).

use crate::circuit::CircuitId;
use crate::flavour::ProofFlavour;
use crate::profile::ProverProfile;
use crate::verifier::{RejectKind, Verdict, VerifierId, deserialize_key};
use serde::{Deserialize, Deserializer, Serialize, de};
use std::fmt;

/// Schema version written into every JSON result of a run.
pub const MATRIX_SCHEMA_VERSION: &str = "zkd-result-matrix/3";

/// The historical schema (the 2026-11-08 run). `zkd report` still reads it; a `/2` matrix has no
/// `prover_profile` and no `regressions` (SPEC 3.4).
pub const MATRIX_SCHEMA_VERSION_V2: &str = "zkd-result-matrix/2";

/// Kind of test case a cell belongs to. Reads only the string `"positive"` or the object
/// `{"negative": "<non-empty name>"}` with no other key (C10; schema `case_kind`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseKind {
    /// A valid proof of the given flavour for the circuit's own VK and public inputs.
    Positive,
    /// A negative test; the string is the stable mutation name (see `zkd-harness::negative`).
    Negative(String),
}

impl<'de> Deserialize<'de> for CaseKind {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct CaseVisitor;
        impl<'de> de::Visitor<'de> for CaseVisitor {
            type Value = CaseKind;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(r#""positive" or {"negative": "<mutation name>"}"#)
            }

            fn visit_str<E: de::Error>(self, s: &str) -> Result<CaseKind, E> {
                match s {
                    "positive" => Ok(CaseKind::Positive),
                    _ => Err(E::invalid_value(de::Unexpected::Str(s), &self)),
                }
            }

            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<CaseKind, A::Error> {
                match map.next_key::<String>()? {
                    Some(k) if k == "negative" => {}
                    Some(k) => {
                        return Err(de::Error::invalid_value(de::Unexpected::Str(&k), &self));
                    }
                    None => return Err(de::Error::invalid_length(0, &self)),
                }
                let name: String = map.next_value()?;
                if name.is_empty() {
                    return Err(de::Error::custom("empty negative case name"));
                }
                if map.next_key::<de::IgnoredAny>()?.is_some() {
                    return Err(de::Error::custom(
                        "case object has a key besides `negative`",
                    ));
                }
                Ok(CaseKind::Negative(name))
            }
        }
        d.deserialize_any(CaseVisitor)
    }
}

/// Whether the observed verdict matches what the test expects. Deserialises from its snake_case
/// string only (C10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Expectation {
    /// The verifier should accept.
    Accept,
    /// The verifier should reject cleanly (no crash).
    Reject,
    /// No expectation recorded (informational: e.g. flavour the verifier does not claim).
    None,
}

impl<'de> Deserialize<'de> for Expectation {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        deserialize_key(d, "expectation", |s| match s {
            "accept" => Some(Expectation::Accept),
            "reject" => Some(Expectation::Reject),
            "none" => Some(Expectation::None),
            _ => None,
        })
    }
}

/// One measured cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cell {
    /// Verifier under test.
    pub verifier: VerifierId,
    /// Circuit the case targets.
    pub circuit: CircuitId,
    /// Flavour of the proof presented.
    pub proof_flavour: ProofFlavour,
    /// Case kind.
    pub case: CaseKind,
    /// Flavour the caller required (`require_flavour` in the adapter request), if any.
    pub required_flavour: Option<ProofFlavour>,
    /// SHA-256 over `vk || proof || public_inputs` as presented (to reproduce the case).
    pub input_sha256: String,
    /// Native reference verdict (`bb verify` at the pinned version) for the same bytes, if run.
    /// Only `accept` or `reject` (bb failing for any reason counts as reject).
    pub oracle_verdict: Option<Verdict>,
    /// Expected verdict class.
    pub expected: Expectation,
    /// Observed verdict.
    pub verdict: Verdict,
    /// Reject reason class when rejected.
    pub reject_kind: Option<RejectKind>,
    /// Verifier's own message, verbatim.
    pub detail: String,
    /// Soroban CPU instructions, if metered.
    pub cpu_instructions: Option<u64>,
    /// Soroban memory bytes, if metered.
    pub memory_bytes: Option<u64>,
}

impl Cell {
    /// True when the observed verdict violates the expectation. A [`Verdict::Crash`] on a case
    /// expecting a clean reject counts as a violation.
    pub fn is_violation(&self) -> bool {
        match self.expected {
            Expectation::Accept => self.verdict != Verdict::Accept,
            Expectation::Reject => self.verdict != Verdict::Reject,
            Expectation::None => false,
        }
    }
}

/// Pinned identity of one verifier build, recorded in the report so a reviewer can reproduce it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifierRecord {
    /// Verifier key.
    pub verifier: VerifierId,
    /// Git URL.
    pub repo: String,
    /// Pinned commit SHA.
    pub rev: String,
    /// SPDX licence as read.
    pub licence: String,
    /// Audit status in one phrase (e.g. "non-ZK path audited by OpenZeppelin at 661db07; ZK unaudited").
    pub audit_status: String,
}

/// Result of the witness-hiding sanity statistic for one circuit and flavour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessHidingRow {
    /// Circuit.
    pub circuit: CircuitId,
    /// Flavour proved.
    pub flavour: ProofFlavour,
    /// Number of proofs generated from the *same* witness.
    pub proofs: usize,
    /// Number of distinct proof byte strings among them.
    pub distinct: usize,
    /// Mean fraction of 32-byte proof words that differ between two proofs of the same witness.
    pub mean_word_difference: f64,
    /// Expected pattern: non-ZK `distinct == 1`, ZK `distinct == proofs`.
    pub matches_expectation: bool,
}

/// One replay of a published regression artefact by one published verifier (SPEC 3.4, 5a).
/// No `oracle_verdict`: the oracle is not run on regression artefacts. Every field is required
/// (C10): the nullable ones must be present as an explicit `null`, not left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegressionRow {
    /// Verifier that saw the artefact.
    pub verifier: VerifierId,
    /// Artefact id from `pins/zk-diff-harness/forgeries.json`. Non-empty.
    #[serde(deserialize_with = "non_empty")]
    pub artefact_id: String,
    /// SHA-256 of `vk || proof || public_inputs` as presented (same definition as `input_sha256`).
    /// 64 lower-case hex digits.
    #[serde(deserialize_with = "hex64")]
    pub artefact_sha256: String,
    /// Pinned upstream commit the artefact was fetched from. 40 lower-case hex digits.
    #[serde(deserialize_with = "hex40")]
    pub source_rev: String,
    /// Expected verdict class (SPEC 3.3 regression expectations): `accept` or `reject`, never
    /// `none`.
    #[serde(deserialize_with = "regression_expectation")]
    pub expected: Expectation,
    /// Observed verdict.
    pub verdict: Verdict,
    /// Reject reason class when rejected.
    #[serde(deserialize_with = "Option::deserialize")]
    pub reject_kind: Option<RejectKind>,
    /// Verifier's own message, verbatim.
    pub detail: String,
    /// Soroban CPU instructions, if metered.
    #[serde(deserialize_with = "Option::deserialize")]
    pub cpu_instructions: Option<u64>,
    /// Soroban memory bytes, if metered.
    #[serde(deserialize_with = "Option::deserialize")]
    pub memory_bytes: Option<u64>,
}

/// A regression row's `expected`: `accept` or `reject` only (SPEC 3.3; the schema enum).
fn regression_expectation<'de, D>(d: D) -> Result<Expectation, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Expectation::deserialize(d)? {
        Expectation::None => Err(serde::de::Error::custom(
            "a regression row expects `accept` or `reject`, not `none`",
        )),
        e => Ok(e),
    }
}

/// The schema's `minLength: 1` (B6).
fn non_empty<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    if s.is_empty() {
        return Err(de::Error::custom(
            "empty string where the schema needs minLength 1",
        ));
    }
    Ok(s)
}

/// The schema's `^[0-9a-f]{n}$` (B6): exactly `n` ASCII lower-case hex digits.
fn lower_hex<'de, D: Deserializer<'de>>(d: D, n: usize) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    if s.len() == n && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        Ok(s)
    } else {
        Err(de::Error::custom(format!(
            "{s:?} is not {n} lower-case hex digits"
        )))
    }
}

fn hex64<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    lower_hex(d, 64)
}

fn hex40<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    lower_hex(d, 40)
}

/// An optional key that, when present, must hold a value: an explicit `null` is refused, so
/// absent is the only "no value" form (C4; `/2` leaves these keys out, `/3` requires them).
fn present_not_null<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(d).map(Some)
}

/// The whole result document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultMatrix {
    /// [`MATRIX_SCHEMA_VERSION`].
    pub schema: String,
    /// ISO date of the run.
    pub generated_on: String,
    /// Always [`crate::EVIDENCE_NOTICE`].
    pub notice: String,
    /// Always [`crate::G_ZK_STATUS`].
    pub gate_status: String,
    /// Toolchain used to generate proofs, e.g. `nargo 1.0.0-beta.11, bb 0.87.0`.
    pub toolchain: String,
    /// OZ circuits commit the VKs and circuits came from.
    pub circuits_rev: String,
    /// Prover profile that made the proofs (C15). Required in `/3`, absent in `/2`; `zkd report`
    /// refuses any other combination. An explicit `null` is refused at parse time.
    #[serde(
        default,
        deserialize_with = "present_not_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub prover_profile: Option<ProverProfile>,
    /// Pinned verifier builds.
    pub verifiers: Vec<VerifierRecord>,
    /// All cells.
    pub cells: Vec<Cell>,
    /// Witness-hiding sanity rows.
    pub witness_hiding: Vec<WitnessHidingRow>,
    /// Published regression rows. Required in `/3` (`[]` when none), absent in `/2`. An explicit
    /// `null` is refused at parse time.
    #[serde(
        default,
        deserialize_with = "present_not_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub regressions: Option<Vec<RegressionRow>>,
}

impl ResultMatrix {
    /// An empty matrix carrying the mandatory notices and naming no prover profile. With no
    /// profile it is a `/2` document (SPEC 3.4), so it cannot be mislabelled with a profile it did
    /// not use (C15). The results of a run use [`ResultMatrix::for_profile`]; the `matrix.json`
    /// writer of `zkd run` refuses a document built here (it writes complete `/3` only). Kept for
    /// `/2` fixtures.
    pub fn new(generated_on: &str, toolchain: &str, circuits_rev: &str) -> Self {
        Self {
            schema: MATRIX_SCHEMA_VERSION_V2.to_string(),
            generated_on: generated_on.to_string(),
            notice: crate::EVIDENCE_NOTICE.to_string(),
            gate_status: crate::G_ZK_STATUS.to_string(),
            toolchain: toolchain.to_string(),
            circuits_rev: circuits_rev.to_string(),
            verifiers: Vec::new(),
            cells: Vec::new(),
            witness_hiding: Vec::new(),
            prover_profile: None,
            regressions: None,
        }
    }

    /// An empty `/3` matrix for a run whose proofs were made under `prover_profile`, with no
    /// regression rows yet.
    pub fn for_profile(
        generated_on: &str,
        toolchain: &str,
        circuits_rev: &str,
        prover_profile: ProverProfile,
    ) -> Self {
        Self {
            schema: MATRIX_SCHEMA_VERSION.to_string(),
            prover_profile: Some(prover_profile),
            regressions: Some(Vec::new()),
            ..Self::new(generated_on, toolchain, circuits_rev)
        }
    }

    /// Cells that violate their expectation.
    pub fn violations(&self) -> impl Iterator<Item = &Cell> {
        self.cells.iter().filter(|c| c.is_violation())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(expected: Expectation, verdict: Verdict) -> Cell {
        Cell {
            verifier: VerifierId::PerchZk,
            circuit: CircuitId::Register,
            proof_flavour: ProofFlavour::UltraKeccakZk,
            case: CaseKind::Positive,
            required_flavour: None,
            input_sha256: String::new(),
            oracle_verdict: None,
            expected,
            verdict,
            reject_kind: None,
            detail: String::new(),
            cpu_instructions: None,
            memory_bytes: None,
        }
    }

    #[test]
    fn crash_on_a_reject_case_is_a_violation() {
        assert!(cell(Expectation::Reject, Verdict::Crash).is_violation());
        assert!(!cell(Expectation::Reject, Verdict::Reject).is_violation());
        assert!(cell(Expectation::Accept, Verdict::Reject).is_violation());
        assert!(!cell(Expectation::None, Verdict::Crash).is_violation());
    }

    #[test]
    fn new_matrix_carries_the_notices() {
        let m = ResultMatrix::new("2026-10-31", "t", "r");
        assert!(m.notice.contains("not an audit"));
        assert!(m.gate_status.contains("CLOSED"));
        assert_eq!(m.violations().count(), 0);
    }
}
