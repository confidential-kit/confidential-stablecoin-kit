// SPDX-License-Identifier: Apache-2.0
//! Orchestration (ZKD-012, 016, 020-023, 025): prove, plan cases, ask the native oracle and every
//! verifier, fill the result matrix, compute the witness-hiding rows.
//!
//! Case plan per (circuit, flavour) with base artifact A (a valid proof of OZ's fixture witness):
//! - `positive`: A as is, no required flavour;
//! - the standard mutation suite on A ([`crate::negative::standard_suite`]);
//! - seeded single-bit fuzz on A's proof ([`crate::negative::fuzz_suite`]);
//! - `wrong_required_flavour`: A with `require_flavour` = the other flavour;
//! - cross cases: proof or VK from the partner circuit; a non-ZK proof where ZK is required;
//!   a ZK proof where non-ZK is required (the control must reject it).
//!
//! Expectations: valid proofs per [`expected_for_valid_proof`]; every other case `reject`; a case
//! that requires a flavour the verifier does not claim has no expectation (`unsupported` is fine).

use crate::differential::expected_for_valid_proof;
use crate::negative::{self, Case, CrossCase};
use crate::stats::witness_hiding_row;
use sha2::{Digest, Sha256};
use sik_zkd_core::adapter::VerifyRequest;
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::error::Result;
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::{CaseKind, Cell, Expectation, ResultMatrix, WitnessHidingRow};
use sik_zkd_core::verifier::{Verdict, VerifierId};
use sik_zkd_driver::proofgen::{
    BbProofGenerator, CommandRunner, ProofArtifact, ProofGenerator, WitnessSource,
};
use sik_zkd_verifiers::VerifierUnderTest;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What to run.
#[derive(Debug, Clone)]
pub struct Plan {
    /// Circuits to cover.
    pub circuits: Vec<CircuitId>,
    /// Verifiers to run.
    pub verifiers: Vec<VerifierId>,
    /// Flavours to prove.
    pub flavours: Vec<ProofFlavour>,
    /// Proofs of the same witness for the witness-hiding statistic (>= 2; 0 or 1 skips it).
    pub repeats: usize,
    /// Seeded single-bit flips per base proof (0 disables fuzz-lite).
    pub fuzz_per_proof: usize,
    /// Fuzz seed (printed in the report).
    pub fuzz_seed: u64,
    /// Parallel verifier/oracle calls.
    pub jobs: usize,
}

impl Plan {
    /// Full matrix: six circuits, three verifiers, both flavours, 5 repeats, 32 fuzz flips.
    pub fn full() -> Self {
        Self {
            circuits: CircuitId::ALL.to_vec(),
            verifiers: VerifierId::ALL.to_vec(),
            flavours: ProofFlavour::ALL.to_vec(),
            repeats: 5,
            fuzz_per_proof: 32,
            fuzz_seed: 0x5eed_2026_1108,
            jobs: 2,
        }
    }
}

/// Native reference verifier (`bb verify`).
pub trait Oracle: Sync {
    /// `Ok(true)` if the reference accepts these bytes under `flavour`'s flags.
    fn accepts(
        &self,
        flavour: ProofFlavour,
        vk: &[u8],
        proof: &[u8],
        public_inputs: &[u8],
        tag: &str,
    ) -> Result<bool>;
}

impl<R: CommandRunner + Sync> Oracle for BbProofGenerator<R> {
    fn accepts(
        &self,
        flavour: ProofFlavour,
        vk: &[u8],
        proof: &[u8],
        public_inputs: &[u8],
        tag: &str,
    ) -> Result<bool> {
        self.native_verify(flavour, vk, proof, public_inputs, tag)
    }
}

/// One case to present to every verifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedCase {
    /// Circuit whose statement is claimed.
    pub circuit: CircuitId,
    /// Flavour of the base proof.
    pub flavour: ProofFlavour,
    /// Case kind (positive or the stable mutation name).
    pub kind: CaseKind,
    /// `require_flavour` sent to the adapter.
    pub required_flavour: Option<ProofFlavour>,
    /// Bytes presented.
    pub case: Case,
}

impl PlannedCase {
    /// Flavour whose flags the native oracle uses for this case.
    pub fn oracle_flavour(&self) -> ProofFlavour {
        self.required_flavour.unwrap_or(self.flavour)
    }

    /// SHA-256 over `vk || proof || public_inputs`.
    pub fn input_sha256(&self) -> String {
        let mut h = Sha256::new();
        h.update(&self.case.vk);
        h.update(&self.case.proof);
        h.update(&self.case.public_inputs);
        hex::encode(h.finalize())
    }

    fn request(&self) -> VerifyRequest {
        VerifyRequest {
            vk_hex: hex::encode(&self.case.vk),
            proof_hex: hex::encode(&self.case.proof),
            public_inputs_hex: hex::encode(&self.case.public_inputs),
            require_flavour: self.required_flavour,
        }
    }
}

/// Partner circuit for cross cases: same log size where possible (register/clawback are 2^13,
/// the rest 2^14; transfer and spender_transfer also share the public-input count).
pub fn partner(c: CircuitId) -> CircuitId {
    match c {
        CircuitId::Register => CircuitId::Clawback,
        CircuitId::Clawback => CircuitId::Register,
        CircuitId::Withdraw => CircuitId::Transfer,
        CircuitId::Transfer => CircuitId::SpenderTransfer,
        CircuitId::SpenderTransfer => CircuitId::Transfer,
        CircuitId::SetSpender => CircuitId::Transfer,
    }
}

/// What a verifier is expected to do with a planned case.
pub fn expected_for(v: VerifierId, p: &PlannedCase) -> Expectation {
    if let Some(rf) = p.required_flavour
        && !v.claimed_flavours().contains(&rf)
    {
        return Expectation::None;
    }
    match p.kind {
        CaseKind::Positive => expected_for_valid_proof(v, p.flavour),
        CaseKind::Negative(_) => Expectation::Reject,
    }
}

/// Build the case list from base artifacts keyed by (circuit, flavour). Deterministic.
pub fn plan_cases(
    base: &BTreeMap<(CircuitId, ProofFlavour), Case>,
    plan: &Plan,
) -> Vec<PlannedCase> {
    let mut out = Vec::new();
    for (&(circuit, flavour), a) in base {
        let mk = |kind: CaseKind, required: Option<ProofFlavour>, case: Case| PlannedCase {
            circuit,
            flavour,
            kind,
            required_flavour: required,
            case,
        };
        out.push(mk(CaseKind::Positive, None, a.clone()));
        let mut muts = negative::standard_suite(a);
        if plan.fuzz_per_proof > 0 {
            muts.extend(negative::fuzz_suite(a, plan.fuzz_per_proof, plan.fuzz_seed));
        }
        for m in muts {
            out.push(mk(
                CaseKind::Negative(m.name()),
                None,
                negative::apply(&m, a),
            ));
        }
        out.push(mk(
            CaseKind::Negative("wrong_required_flavour".into()),
            Some(flavour.other()),
            a.clone(),
        ));
        // Partner circuit (same flavour) for proof/VK swaps.
        let p = partner(circuit);
        if let Some(other) = base.get(&(p, flavour)) {
            for (kind, name) in [
                (CrossCase::ProofFromOtherCircuit, "proof_from_other_circuit"),
                (CrossCase::VkFromOtherCircuit, "vk_from_other_circuit"),
            ] {
                if let Some(c) = negative::cross(kind, a, other) {
                    out.push(mk(
                        CaseKind::Negative(format!("{name}:{}", p.stem())),
                        None,
                        c,
                    ));
                }
            }
        }
        // Same circuit, other flavour, with the base flavour required.
        if let Some(other) = base.get(&(circuit, flavour.other())) {
            let (kind, name) = match flavour {
                ProofFlavour::UltraKeccakZk => (
                    CrossCase::NonZkProofToZkVerifier,
                    "non_zk_proof_where_zk_required",
                ),
                ProofFlavour::UltraKeccak => (
                    CrossCase::ZkProofToNonZkVerifier,
                    "zk_proof_where_non_zk_required",
                ),
            };
            if let Some(c) = negative::cross(kind, a, other) {
                out.push(mk(CaseKind::Negative(name.into()), Some(flavour), c));
            }
        }
    }
    out
}

/// Present every case to the oracle (once) and to every verifier; `jobs` calls in parallel.
pub fn execute(
    cases: &[PlannedCase],
    verifiers: &[&(dyn VerifierUnderTest + Sync)],
    oracle: Option<&dyn Oracle>,
    jobs: usize,
    progress: &(dyn Fn(usize, usize) + Sync),
) -> Vec<Cell> {
    let n = cases.len();
    let oracle_v: Vec<Mutex<Option<Verdict>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let tasks = n * (verifiers.len() + usize::from(oracle.is_some()));
    let slots: Vec<Mutex<Option<Cell>>> =
        (0..n * verifiers.len()).map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| {
                loop {
                    let t = next.fetch_add(1, Ordering::SeqCst);
                    if t >= tasks {
                        break;
                    }
                    let per = verifiers.len() + usize::from(oracle.is_some());
                    let (ci, k) = (t / per, t % per);
                    let pc = &cases[ci];
                    if k == verifiers.len() {
                        if let Some(o) = oracle {
                            let ok = o
                                .accepts(
                                    pc.oracle_flavour(),
                                    &pc.case.vk,
                                    &pc.case.proof,
                                    &pc.case.public_inputs,
                                    &format!("case-{ci}"),
                                )
                                .unwrap_or(false);
                            *oracle_v[ci].lock().expect("lock") =
                                Some(if ok { Verdict::Accept } else { Verdict::Reject });
                        }
                    } else {
                        let v = verifiers[k];
                        let r = v.verify(&pc.request());
                        let cell = Cell {
                            verifier: v.id(),
                            circuit: pc.circuit,
                            proof_flavour: pc.flavour,
                            case: pc.kind.clone(),
                            required_flavour: pc.required_flavour,
                            input_sha256: pc.input_sha256(),
                            oracle_verdict: None,
                            expected: expected_for(v.id(), pc),
                            verdict: r.verdict,
                            reject_kind: r.reject_kind,
                            detail: r.detail,
                            cpu_instructions: r.cpu_instructions,
                            memory_bytes: r.memory_bytes,
                        };
                        *slots[ci * verifiers.len() + k].lock().expect("lock") = Some(cell);
                    }
                    progress(done.fetch_add(1, Ordering::SeqCst) + 1, tasks);
                }
            });
        }
    });
    slots
        .into_iter()
        .enumerate()
        .filter_map(|(i, m)| {
            let mut c = m.into_inner().expect("lock")?;
            c.oracle_verdict = *oracle_v[i / verifiers.len()].lock().expect("lock");
            Some(c)
        })
        .collect()
}

/// VK used for a circuit, compared with OZ's committed key (ZKD-021).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct VkRow {
    /// Circuit.
    pub circuit: CircuitId,
    /// SHA-256 of the key written by `bb write_vk --oracle_hash keccak`.
    pub sha256: String,
    /// Equal to the SHA-256 pinned from OZ's `vks/<name>.vk.bin`.
    pub matches_committed: bool,
    /// The same key bytes were used for the non-ZK and the ZK proof (bb 0.87.0 `write_vk` has no `--zk`).
    pub same_key_both_flavours: bool,
}

/// Everything a run produced.
#[derive(Debug, Clone)]
pub struct RunOutput {
    /// Cells and witness-hiding rows (the matrix header is filled by the caller).
    pub cells: Vec<Cell>,
    /// Witness-hiding rows.
    pub witness_hiding: Vec<WitnessHidingRow>,
    /// VK rows.
    pub vks: Vec<VkRow>,
    /// Number of planned cases.
    pub cases: usize,
}

/// Prove, plan, execute. `progress` receives human-readable lines.
pub fn run(
    plan: &Plan,
    generator: &dyn ProofGenerator,
    oracle: Option<&dyn Oracle>,
    verifiers: &[&(dyn VerifierUnderTest + Sync)],
    progress: &(dyn Fn(&str) + Sync),
) -> Result<RunOutput> {
    let mut base: BTreeMap<(CircuitId, ProofFlavour), Case> = BTreeMap::new();
    let mut witness_hiding = Vec::new();
    let mut vks = Vec::new();
    for &c in &plan.circuits {
        let mut keys: Vec<Vec<u8>> = Vec::new();
        for &f in &plan.flavours {
            let mut proofs: Vec<ProofArtifact> = Vec::new();
            for nonce in 0..plan.repeats.max(1) {
                progress(&format!("prove {} {f:?} #{nonce}", c.stem()));
                proofs.push(generator.prove(c, &WitnessSource::OzFixture, f, nonce)?);
            }
            if plan.repeats >= 2 {
                let bytes: Vec<Vec<u8>> = proofs.iter().map(|p| p.proof.clone()).collect();
                witness_hiding.push(witness_hiding_row(c, f, &bytes));
            }
            let a = proofs.swap_remove(0);
            keys.push(a.vk.clone());
            base.insert(
                (c, f),
                Case {
                    circuit: c,
                    flavour: f,
                    vk: a.vk,
                    proof: a.proof,
                    public_inputs: a.public_inputs,
                },
            );
        }
        if let Some(k) = keys.first() {
            let sha = hex::encode(Sha256::digest(k));
            vks.push(VkRow {
                circuit: c,
                matches_committed: sha == c.spec().vk_sha256,
                sha256: sha,
                same_key_both_flavours: keys.iter().all(|x| x == k),
            });
        }
    }
    let cases = plan_cases(&base, plan);
    progress(&format!(
        "{} cases x {} verifiers{}",
        cases.len(),
        verifiers.len(),
        if oracle.is_some() {
            " + native oracle"
        } else {
            ""
        }
    ));
    let step = (cases.len() / 20).max(1);
    let cells = execute(&cases, verifiers, oracle, plan.jobs, &|d, t| {
        if d % (step * (verifiers.len() + 1)) == 0 || d == t {
            progress(&format!("executed {d}/{t}"));
        }
    });
    Ok(RunOutput {
        cells,
        witness_hiding,
        vks,
        cases: cases.len(),
    })
}

/// Fill a matrix from a run.
pub fn into_matrix(mut m: ResultMatrix, out: &RunOutput) -> ResultMatrix {
    m.cells = out.cells.clone();
    m.witness_hiding = out.witness_hiding.clone();
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_zkd_core::adapter::VerifyResponse;
    use sik_zkd_core::verifier::RejectKind;

    fn case(c: CircuitId, f: ProofFlavour, fill: u8) -> Case {
        Case {
            circuit: c,
            flavour: f,
            vk: vec![fill; 1760],
            proof: vec![fill; f.proof_bytes()],
            public_inputs: vec![fill; c.spec().public_inputs_bytes()],
        }
    }

    fn base() -> BTreeMap<(CircuitId, ProofFlavour), Case> {
        let mut b = BTreeMap::new();
        for (i, c) in [CircuitId::Register, CircuitId::Clawback]
            .into_iter()
            .enumerate()
        {
            for f in ProofFlavour::ALL {
                b.insert((c, f), case(c, f, i as u8 * 2 + f.uses_zk_flag() as u8 + 1));
            }
        }
        b
    }

    /// Accepts exactly the bytes of the valid base proofs it claims; rejects everything else.
    struct Fake {
        id: VerifierId,
        valid: Vec<Case>,
        accept_name_containing: Option<&'static str>,
    }

    impl VerifierUnderTest for Fake {
        fn id(&self) -> VerifierId {
            self.id
        }
        fn verify(&self, r: &VerifyRequest) -> VerifyResponse {
            if let Some(rf) = r.require_flavour
                && !self.id.claimed_flavours().contains(&rf)
            {
                return VerifyResponse {
                    verdict: Verdict::Unsupported,
                    reject_kind: None,
                    detail: String::new(),
                    cpu_instructions: None,
                    memory_bytes: None,
                };
            }
            let proof = hex::decode(&r.proof_hex).unwrap();
            let vk = hex::decode(&r.vk_hex).unwrap();
            let pis = hex::decode(&r.public_inputs_hex).unwrap();
            let ok = self.valid.iter().any(|c| {
                c.proof == proof
                    && c.vk == vk
                    && c.public_inputs == pis
                    && self.id.claimed_flavours().contains(&c.flavour)
                    && r.require_flavour.is_none_or(|rf| rf == c.flavour)
            });
            // A deliberately broken fake: accepts any non-ZK-length proof containing 0xff bytes.
            let bad = self.accept_name_containing.is_some()
                && proof.len() == 14_592
                && proof.contains(&0xff);
            if ok || bad {
                let mut a = VerifyResponse::accept();
                a.cpu_instructions = Some(1);
                a
            } else {
                VerifyResponse::reject(RejectKind::InvalidInput, "x")
            }
        }
    }

    fn plan() -> Plan {
        Plan {
            circuits: vec![CircuitId::Register, CircuitId::Clawback],
            verifiers: VerifierId::ALL.to_vec(),
            flavours: ProofFlavour::ALL.to_vec(),
            repeats: 0,
            fuzz_per_proof: 4,
            fuzz_seed: 7,
            jobs: 3,
        }
    }

    #[test]
    fn plan_is_deterministic_and_has_every_case_family() {
        let p = plan_cases(&base(), &plan());
        assert_eq!(p, plan_cases(&base(), &plan()));
        let names: Vec<String> = p
            .iter()
            .map(|c| match &c.kind {
                CaseKind::Positive => "positive".into(),
                CaseKind::Negative(n) => n.clone(),
            })
            .collect();
        for want in [
            "positive",
            "empty_proof",
            "fuzz_flip_bit@",
            "wrong_required_flavour",
            "proof_from_other_circuit:clawback",
            "vk_from_other_circuit:register",
            "non_zk_proof_where_zk_required",
            "zk_proof_where_non_zk_required",
        ] {
            assert!(names.iter().any(|n| n.starts_with(want)), "missing {want}");
        }
        assert_eq!(p.iter().filter(|c| c.kind == CaseKind::Positive).count(), 4);
    }

    #[test]
    fn expectations_follow_claims() {
        let p = plan_cases(&base(), &plan());
        let pos_zk = p
            .iter()
            .find(|c| c.kind == CaseKind::Positive && c.flavour == ProofFlavour::UltraKeccakZk)
            .unwrap();
        assert_eq!(
            expected_for(VerifierId::NethermindMain, pos_zk),
            Expectation::Reject
        );
        assert_eq!(
            expected_for(VerifierId::PerchZk, pos_zk),
            Expectation::Accept
        );
        let nz = p
            .iter()
            .find(|c| c.kind == CaseKind::Negative("non_zk_proof_where_zk_required".into()))
            .unwrap();
        assert_eq!(
            expected_for(VerifierId::NethermindMain, nz),
            Expectation::None
        );
        assert_eq!(
            expected_for(VerifierId::NethermindPr38, nz),
            Expectation::Reject
        );
        let zn = p
            .iter()
            .find(|c| c.kind == CaseKind::Negative("zk_proof_where_non_zk_required".into()))
            .unwrap();
        assert_eq!(
            expected_for(VerifierId::NethermindMain, zn),
            Expectation::Reject
        );
    }

    struct FakeOracle;
    impl Oracle for FakeOracle {
        fn accepts(
            &self,
            f: ProofFlavour,
            _vk: &[u8],
            proof: &[u8],
            _p: &[u8],
            _t: &str,
        ) -> Result<bool> {
            Ok(proof.len() == f.proof_bytes()
                && proof.iter().all(|b| *b == proof[0])
                && proof[0] % 2 == u8::from(!f.uses_zk_flag()))
        }
    }

    fn fakes(b: &BTreeMap<(CircuitId, ProofFlavour), Case>, bad: bool) -> Vec<Fake> {
        let valid: Vec<Case> = b.values().cloned().collect();
        VerifierId::ALL
            .into_iter()
            .map(|id| Fake {
                id,
                valid: valid.clone(),
                accept_name_containing: (bad && id == VerifierId::PerchZk).then_some("x"),
            })
            .collect()
    }

    #[test]
    fn honest_fakes_give_zero_violations_and_oracle_agrees_on_positives() {
        let b = base();
        let cases = plan_cases(&b, &plan());
        let f = fakes(&b, false);
        let vs: Vec<&(dyn VerifierUnderTest + Sync)> = f.iter().map(|x| x as _).collect();
        let cells = execute(&cases, &vs, Some(&FakeOracle), 3, &|_, _| {});
        assert_eq!(cells.len(), cases.len() * 3);
        let bad: Vec<_> = cells.iter().filter(|c| c.is_violation()).collect();
        assert!(bad.is_empty(), "{bad:?}");
        assert!(
            cells
                .iter()
                .filter(|c| c.case == CaseKind::Positive)
                .all(|c| c.oracle_verdict == Some(Verdict::Accept))
        );
        assert!(cells.iter().all(|c| c.input_sha256.len() == 64));
    }

    #[test]
    fn an_accepting_fake_is_reported_as_violations() {
        let b = base();
        let cases = plan_cases(&b, &plan());
        let f = fakes(&b, true);
        let vs: Vec<&(dyn VerifierUnderTest + Sync)> = f.iter().map(|x| x as _).collect();
        let cells = execute(&cases, &vs, None, 2, &|_, _| {});
        let v: Vec<_> = cells.iter().filter(|c| c.is_violation()).collect();
        assert!(!v.is_empty());
        assert!(
            v.iter()
                .all(|c| c.verifier == VerifierId::PerchZk && c.verdict == Verdict::Accept)
        );
    }
}
