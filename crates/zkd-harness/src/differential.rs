// SPDX-License-Identifier: Apache-2.0
//! Differential comparison: do the verifiers agree with each other and with their claims?

use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::Expectation;
use sik_zkd_core::verifier::{Verdict, VerifierId};

/// Do all verifiers that were asked give the same verdict?
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Agreement {
    /// Everyone gave this verdict.
    Unanimous(Verdict),
    /// At least two verdicts differ; the full list is kept for the report.
    Disagreement(Vec<(VerifierId, Verdict)>),
}

/// Compare verdicts for one case. [`Verdict::Unsupported`] answers are excluded: a verifier that
/// does not claim the flavour is not "disagreeing" by declining. An all-unsupported or empty input
/// is `Unanimous(Unsupported)`.
pub fn compare_verdicts(verdicts: &[(VerifierId, Verdict)]) -> Agreement {
    let judged: Vec<(VerifierId, Verdict)> = verdicts
        .iter()
        .copied()
        .filter(|(_, v)| *v != Verdict::Unsupported)
        .collect();
    match judged.first() {
        None => Agreement::Unanimous(Verdict::Unsupported),
        Some((_, first)) if judged.iter().all(|(_, v)| v == first) => Agreement::Unanimous(*first),
        Some(_) => Agreement::Disagreement(judged),
    }
}

/// What a verifier is expected to do with a VALID proof of `flavour`, from the verifier's own
/// documentation: it must accept flavours it claims and the non-ZK control must reject ZK proofs
/// (different proof length; "rejected by the fixed proof layout" [P: OZ audit of the verifier, L-05 text]).
pub fn expected_for_valid_proof(verifier: VerifierId, flavour: ProofFlavour) -> Expectation {
    if verifier.claimed_flavours().contains(&flavour) {
        Expectation::Accept
    } else {
        Expectation::Reject
    }
}

/// Result of comparing two verification keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VkEquality {
    /// Byte-identical?
    pub equal: bool,
    /// Lengths of the two keys.
    pub lens: (usize, usize),
    /// Offset of the first differing byte, if any (within the shorter key, or its length on a prefix match).
    pub first_diff: Option<usize>,
}

/// OZ claims the ZK flavour "changes the proving recipe and the verifier dependency, not the
/// circuits or the verification keys" [P: OZ README]. This compares the VK written for a
/// non-ZK recipe with the VK written for a ZK recipe (ZKD-021).
pub fn compare_vks(non_zk: &[u8], zk: &[u8]) -> VkEquality {
    let first_diff = non_zk
        .iter()
        .zip(zk.iter())
        .position(|(a, b)| a != b)
        .or_else(|| (non_zk.len() != zk.len()).then(|| non_zk.len().min(zk.len())));
    VkEquality {
        equal: non_zk == zk,
        lens: (non_zk.len(), zk.len()),
        first_diff,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use VerifierId::*;

    #[test]
    fn unanimous_when_all_agree() {
        let a = compare_verdicts(&[
            (NethermindMain, Verdict::Accept),
            (PerchZk, Verdict::Accept),
        ]);
        assert_eq!(a, Agreement::Unanimous(Verdict::Accept));
    }

    #[test]
    fn unsupported_is_not_disagreement() {
        let a = compare_verdicts(&[
            (NethermindMain, Verdict::Unsupported),
            (PerchZk, Verdict::Reject),
        ]);
        assert_eq!(a, Agreement::Unanimous(Verdict::Reject));
        assert_eq!(
            compare_verdicts(&[]),
            Agreement::Unanimous(Verdict::Unsupported)
        );
    }

    #[test]
    fn a_crash_beside_a_reject_is_a_disagreement() {
        let a = compare_verdicts(&[(NethermindPr38, Verdict::Crash), (PerchZk, Verdict::Reject)]);
        assert!(matches!(a, Agreement::Disagreement(v) if v.len() == 2));
    }

    #[test]
    fn control_must_reject_zk_proofs_and_zk_verifiers_must_accept_both() {
        assert_eq!(
            expected_for_valid_proof(NethermindMain, ProofFlavour::UltraKeccakZk),
            Expectation::Reject
        );
        assert_eq!(
            expected_for_valid_proof(NethermindMain, ProofFlavour::UltraKeccak),
            Expectation::Accept
        );
        for v in [NethermindPr38, PerchZk] {
            for f in ProofFlavour::ALL {
                assert_eq!(expected_for_valid_proof(v, f), Expectation::Accept);
            }
        }
    }

    #[test]
    fn vk_comparison_reports_first_difference() {
        assert!(compare_vks(&[1, 2, 3], &[1, 2, 3]).equal);
        let d = compare_vks(&[1, 2, 3], &[1, 9, 3]);
        assert_eq!((d.equal, d.first_diff), (false, Some(1)));
        let p = compare_vks(&[1, 2], &[1, 2, 3]);
        assert_eq!((p.equal, p.first_diff, p.lens), (false, Some(2), (2, 3)));
    }
}
