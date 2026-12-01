// SPDX-License-Identifier: Apache-2.0
//! Witness-hiding sanity check.
//!
//! Prove the SAME witness N times. A non-ZK UltraHonk proof is a deterministic function of the
//! witness, so all N proofs must be byte-identical. A ZK-flavour proof is masked with fresh
//! randomness, so the N proofs must all differ.
//!
//! THIS IS NOT A PROOF OF ZERO-KNOWLEDGE. Fresh randomness is necessary, not sufficient: proofs
//! can differ and still leak (bad masking, low-entropy randomness, a missing masked element). The
//! check catches only the gross failure "the ZK flag did nothing" and gives reviewers a cheap
//! regression signal. The real argument is the Barretenberg ZK construction plus an independent
//! review of the verifier port (gate G-ZK).

use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::{FIELD_BYTES, ProofFlavour};
use sik_zkd_core::matrix::WitnessHidingRow;
use std::collections::HashSet;

/// Text copied into every report next to the witness-hiding table.
pub const WITNESS_HIDING_DISCLAIMER: &str = "Witness-hiding sanity check only: it shows that ZK proofs \
of one witness differ and non-ZK proofs of one witness do not. It is NOT a proof of zero-knowledge \
and says nothing about how much a proof leaks.";

/// Number of distinct proofs among `proofs`.
pub fn distinct_count(proofs: &[Vec<u8>]) -> usize {
    proofs
        .iter()
        .map(Vec::as_slice)
        .collect::<HashSet<_>>()
        .len()
}

/// Mean over all unordered pairs of the fraction of 32-byte words that differ. Proofs of unequal
/// length count the length difference as differing words. Returns 0.0 for fewer than two proofs.
pub fn mean_word_difference(proofs: &[Vec<u8>]) -> f64 {
    let n = proofs.len();
    if n < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    let mut pairs = 0u32;
    for i in 0..n {
        for j in (i + 1)..n {
            total += pair_word_difference(&proofs[i], &proofs[j]);
            pairs += 1;
        }
    }
    total / f64::from(pairs)
}

fn pair_word_difference(a: &[u8], b: &[u8]) -> f64 {
    let wa = a.len().div_ceil(FIELD_BYTES);
    let wb = b.len().div_ceil(FIELD_BYTES);
    let words = wa.max(wb);
    if words == 0 {
        return 0.0;
    }
    let differing = (0..words)
        .filter(|w| {
            let s = w * FIELD_BYTES;
            a.get(s..(s + FIELD_BYTES).min(a.len())) != b.get(s..(s + FIELD_BYTES).min(b.len()))
        })
        .count();
    differing as f64 / words as f64
}

/// Expected pattern: non-ZK deterministic, ZK all-distinct. Needs at least two proofs to say anything.
pub fn matches_expectation(
    flavour: ProofFlavour,
    proofs: usize,
    distinct: usize,
    mean_diff: f64,
) -> bool {
    if proofs < 2 {
        return false;
    }
    match flavour {
        ProofFlavour::UltraKeccak => distinct == 1 && mean_diff == 0.0,
        ProofFlavour::UltraKeccakZk => distinct == proofs && mean_diff > 0.0,
    }
}

/// Build the report row for one (circuit, flavour) from proofs of one witness.
pub fn witness_hiding_row(
    circuit: CircuitId,
    flavour: ProofFlavour,
    proofs: &[Vec<u8>],
) -> WitnessHidingRow {
    let distinct = distinct_count(proofs);
    let mean = mean_word_difference(proofs);
    WitnessHidingRow {
        circuit,
        flavour,
        proofs: proofs.len(),
        distinct,
        mean_word_difference: mean,
        matches_expectation: matches_expectation(flavour, proofs.len(), distinct, mean),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(fill: u8, len: usize) -> Vec<u8> {
        vec![fill; len]
    }

    #[test]
    fn identical_proofs_are_one_distinct_and_zero_difference() {
        let proofs = vec![p(1, 64), p(1, 64), p(1, 64)];
        assert_eq!(distinct_count(&proofs), 1);
        assert_eq!(mean_word_difference(&proofs), 0.0);
        assert!(matches_expectation(ProofFlavour::UltraKeccak, 3, 1, 0.0));
        assert!(!matches_expectation(ProofFlavour::UltraKeccakZk, 3, 1, 0.0));
    }

    #[test]
    fn fully_different_proofs_differ_in_every_word() {
        let proofs = vec![p(1, 64), p(2, 64)];
        assert_eq!(mean_word_difference(&proofs), 1.0);
        assert!(matches_expectation(ProofFlavour::UltraKeccakZk, 2, 2, 1.0));
        assert!(!matches_expectation(ProofFlavour::UltraKeccak, 2, 2, 1.0));
    }

    #[test]
    fn partial_difference_is_fractional() {
        let mut b = p(1, 128);
        b[0] = 9;
        let d = mean_word_difference(&[p(1, 128), b]);
        assert!((d - 0.25).abs() < 1e-12, "{d}");
    }

    #[test]
    fn length_mismatch_counts_missing_words_as_different() {
        let d = mean_word_difference(&[p(1, 32), p(1, 64)]);
        assert!((d - 0.5).abs() < 1e-12, "{d}");
    }

    #[test]
    fn fewer_than_two_proofs_never_match() {
        assert_eq!(mean_word_difference(&[p(1, 32)]), 0.0);
        assert!(!matches_expectation(ProofFlavour::UltraKeccak, 1, 1, 0.0));
    }

    #[test]
    fn row_carries_the_counts() {
        let r = witness_hiding_row(
            CircuitId::Register,
            ProofFlavour::UltraKeccakZk,
            &[p(1, 64), p(2, 64), p(3, 64)],
        );
        assert_eq!((r.proofs, r.distinct), (3, 3));
        assert!(r.matches_expectation);
        assert!(WITNESS_HIDING_DISCLAIMER.contains("NOT a proof of zero-knowledge"));
    }
}
