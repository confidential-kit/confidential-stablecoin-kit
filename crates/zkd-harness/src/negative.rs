// SPDX-License-Identifier: Apache-2.0
//! Negative tests: inputs a sound verifier must REJECT. Each [`Mutation`] is a deterministic byte
//! transformation of a valid [`Case`]. These are verification-rejection tests only; the module
//! contains no forging, key-recovery or exploit logic, and must not grow any (SPEC section 8).

use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::{FIELD_BYTES, ProofFlavour};

/// One verification input set. All byte fields use the layouts of `sik_zkd_core::adapter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    /// Circuit the case belongs to.
    pub circuit: CircuitId,
    /// Flavour the proof was generated in.
    pub flavour: ProofFlavour,
    /// Verification key (1,760 bytes).
    pub vk: Vec<u8>,
    /// Proof bytes.
    pub proof: Vec<u8>,
    /// Public inputs (32-byte big-endian words).
    pub public_inputs: Vec<u8>,
}

/// A deterministic transformation that should make verification fail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mutation {
    /// Flip the low bit of the proof byte at `offset` (tampered proof bytes).
    FlipProofByte {
        /// Byte offset into the proof.
        offset: usize,
    },
    /// Replace the 32-byte proof word `word` with `0xff` bytes (non-canonical field element).
    NonCanonicalProofWord {
        /// Word index into the proof.
        word: usize,
    },
    /// Keep only the first `keep` proof bytes (truncated proof).
    TruncateProof {
        /// Bytes kept.
        keep: usize,
    },
    /// Append `extra` zero bytes to the proof.
    ExtendProof {
        /// Bytes appended.
        extra: usize,
    },
    /// Empty proof.
    EmptyProof,
    /// Swap public-input words `a` and `b` (a well-formed vector that states a different
    /// statement: OZ's "public-input order is a wire contract").
    SwapPublicInputs {
        /// First word index.
        a: usize,
        /// Second word index.
        b: usize,
    },
    /// Flip the low bit of the last byte of public-input word `word` (wrong public input).
    FlipPublicInput {
        /// Word index.
        word: usize,
    },
    /// Replace public-input word `word` with `0xff` bytes (>= field modulus: non-canonical).
    NonCanonicalPublicInput {
        /// Word index.
        word: usize,
    },
    /// Drop the last public-input word (count mismatch against the VK).
    DropPublicInput,
    /// Append a zero public-input word (count mismatch against the VK).
    AddPublicInput,
    /// Truncate public inputs to a length that is not a multiple of 32.
    MisalignPublicInputs,
    /// Flip one bit (`bit` 0..8) of proof byte `offset` (seeded fuzz-lite, ZKD-019).
    FlipProofBit {
        /// Byte offset in the proof.
        offset: usize,
        /// Bit index within the byte.
        bit: u8,
    },
}

impl Mutation {
    /// Stable name used in the result matrix and the JSON schema.
    pub fn name(&self) -> String {
        match self {
            Mutation::FlipProofByte { offset } => format!("flip_proof_byte@{offset}"),
            Mutation::NonCanonicalProofWord { word } => format!("noncanonical_proof_word@{word}"),
            Mutation::TruncateProof { keep } => format!("truncate_proof@{keep}"),
            Mutation::ExtendProof { extra } => format!("extend_proof@{extra}"),
            Mutation::EmptyProof => "empty_proof".to_string(),
            Mutation::SwapPublicInputs { a, b } => format!("swap_public_inputs@{a},{b}"),
            Mutation::FlipPublicInput { word } => format!("flip_public_input@{word}"),
            Mutation::NonCanonicalPublicInput { word } => {
                format!("noncanonical_public_input@{word}")
            }
            Mutation::DropPublicInput => "drop_public_input".to_string(),
            Mutation::AddPublicInput => "add_public_input".to_string(),
            Mutation::MisalignPublicInputs => "misalign_public_inputs".to_string(),
            Mutation::FlipProofBit { offset, bit } => format!("fuzz_flip_bit@{offset}.{bit}"),
        }
    }
}

/// Apply a mutation to a copy of the case. Out-of-range indices leave the case unchanged except
/// that the function never panics (the caller drops no-op mutations via [`is_noop`]).
pub fn apply(m: &Mutation, case: &Case) -> Case {
    let mut c = case.clone();
    match m {
        Mutation::FlipProofByte { offset } => {
            if let Some(b) = c.proof.get_mut(*offset) {
                *b ^= 1;
            }
        }
        Mutation::NonCanonicalProofWord { word } => {
            let s = word * FIELD_BYTES;
            if let Some(w) = c.proof.get_mut(s..s + FIELD_BYTES) {
                w.fill(0xff);
            }
        }
        Mutation::TruncateProof { keep } => c.proof.truncate(*keep),
        Mutation::ExtendProof { extra } => c.proof.extend(std::iter::repeat_n(0u8, *extra)),
        Mutation::EmptyProof => c.proof.clear(),
        Mutation::SwapPublicInputs { a, b } => {
            let (a, b) = (a * FIELD_BYTES, b * FIELD_BYTES);
            if a != b
                && a + FIELD_BYTES <= c.public_inputs.len()
                && b + FIELD_BYTES <= c.public_inputs.len()
            {
                for i in 0..FIELD_BYTES {
                    c.public_inputs.swap(a + i, b + i);
                }
            }
        }
        Mutation::FlipPublicInput { word } => {
            let end = (word + 1) * FIELD_BYTES;
            if let Some(b) = c.public_inputs.get_mut(end - 1) {
                *b ^= 1;
            }
        }
        Mutation::NonCanonicalPublicInput { word } => {
            let s = word * FIELD_BYTES;
            if let Some(w) = c.public_inputs.get_mut(s..s + FIELD_BYTES) {
                w.fill(0xff);
            }
        }
        Mutation::DropPublicInput => {
            let n = c.public_inputs.len().saturating_sub(FIELD_BYTES);
            c.public_inputs.truncate(n);
        }
        Mutation::AddPublicInput => c.public_inputs.extend([0u8; FIELD_BYTES]),
        Mutation::MisalignPublicInputs => {
            let n = c.public_inputs.len().saturating_sub(1);
            c.public_inputs.truncate(n);
        }
        Mutation::FlipProofBit { offset, bit } => {
            if let Some(b) = c.proof.get_mut(*offset) {
                *b ^= 1u8 << (bit % 8);
            }
        }
    }
    c
}

/// True if applying `m` changed nothing (e.g. an index past the end, or swapping equal words).
pub fn is_noop(m: &Mutation, case: &Case) -> bool {
    apply(m, case) == *case
}

/// The standard single-circuit suite: a spread of proof positions, structural damage and
/// public-input damage. Deterministic; no randomness. Per-field offsets for the ZK-only proof
/// elements (Libra, Gemini masking, small-subgroup IPA) are added by ZKD-024 once mapped against
/// the verifiers' parsers.
pub fn standard_suite(case: &Case) -> Vec<Mutation> {
    let words = case.proof.len() / FIELD_BYTES;
    let pis = case.public_inputs.len() / FIELD_BYTES;
    let mut v = vec![
        Mutation::EmptyProof,
        Mutation::TruncateProof {
            keep: case.proof.len().saturating_sub(1),
        },
        Mutation::TruncateProof {
            keep: case.proof.len().saturating_sub(FIELD_BYTES),
        },
        Mutation::TruncateProof {
            keep: case.proof.len() / 2,
        },
        Mutation::ExtendProof { extra: 1 },
        Mutation::ExtendProof { extra: FIELD_BYTES },
        Mutation::MisalignPublicInputs,
        Mutation::DropPublicInput,
        Mutation::AddPublicInput,
    ];
    for frac in [0usize, 1, 2, 3, 4] {
        let w = words.saturating_sub(1) * frac / 4;
        v.push(Mutation::FlipProofByte {
            offset: w * FIELD_BYTES + FIELD_BYTES - 1,
        });
        v.push(Mutation::NonCanonicalProofWord { word: w });
    }
    for w in 0..pis.min(3) {
        v.push(Mutation::FlipPublicInput { word: w });
        v.push(Mutation::NonCanonicalPublicInput { word: w });
    }
    if pis >= 2 {
        v.push(Mutation::SwapPublicInputs { a: 0, b: pis - 1 });
    }
    v.retain(|m| !is_noop(m, case));
    v
}

/// Deterministic xorshift64 (no dependency; reproducible from the printed seed).
#[derive(Debug, Clone)]
pub struct XorShift64(u64);

impl XorShift64 {
    /// A generator; seed 0 is mapped to a fixed non-zero constant.
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            seed
        })
    }

    /// Next value.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Seeded fuzz-lite (ZKD-019): `n` distinct single-bit flips at pseudo-random proof positions.
/// The seed is mixed with the proof length so the two flavours get different positions.
pub fn fuzz_suite(case: &Case, n: usize, seed: u64) -> Vec<Mutation> {
    if case.proof.is_empty() {
        return Vec::new();
    }
    let mut rng = XorShift64::new(seed ^ (case.proof.len() as u64).rotate_left(32));
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    let mut tries = 0;
    while out.len() < n.min(case.proof.len() * 8) && tries < n * 20 {
        tries += 1;
        let r = rng.next_u64();
        let offset = (r % case.proof.len() as u64) as usize;
        let bit = ((r >> 32) % 8) as u8;
        if seen.insert((offset, bit)) {
            out.push(Mutation::FlipProofBit { offset, bit });
        }
    }
    out
}

/// Cross-input negative cases that need a second valid artifact rather than a byte edit. The
/// harness builds them by pairing artifacts (ZKD-023).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossCase {
    /// Present circuit B's proof with circuit A's VK and public inputs ("proof for another circuit").
    ProofFromOtherCircuit,
    /// Present circuit B's VK with circuit A's proof.
    VkFromOtherCircuit,
    /// Present a non-ZK proof (456 words) where a ZK proof is required ("non-ZK proof to ZK verifier").
    NonZkProofToZkVerifier,
    /// Present a ZK proof (507 words) to a verifier that only claims the non-ZK flavour.
    ZkProofToNonZkVerifier,
}

/// Build a cross case from two valid cases of different circuits or flavours; `None` when the
/// pair cannot express it (e.g. identical circuits).
pub fn cross(kind: CrossCase, base: &Case, other: &Case) -> Option<Case> {
    let mut c = base.clone();
    match kind {
        CrossCase::ProofFromOtherCircuit if base.circuit != other.circuit => {
            c.proof = other.proof.clone();
        }
        CrossCase::VkFromOtherCircuit if base.circuit != other.circuit => {
            c.vk = other.vk.clone();
        }
        CrossCase::NonZkProofToZkVerifier
            if base.flavour == ProofFlavour::UltraKeccakZk
                && other.flavour == ProofFlavour::UltraKeccak
                && base.circuit == other.circuit =>
        {
            c.proof = other.proof.clone();
        }
        CrossCase::ZkProofToNonZkVerifier
            if base.flavour == ProofFlavour::UltraKeccak
                && other.flavour == ProofFlavour::UltraKeccakZk
                && base.circuit == other.circuit =>
        {
            c.proof = other.proof.clone();
        }
        _ => return None,
    }
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(flavour: ProofFlavour, circuit: CircuitId) -> Case {
        let proof: Vec<u8> = (0..flavour.proof_bytes())
            .map(|i| (i % 251) as u8)
            .collect();
        let pis: Vec<u8> = (0..circuit.spec().public_inputs_bytes())
            .map(|i| (i % 13) as u8)
            .collect();
        Case {
            circuit,
            flavour,
            vk: vec![7; 1760],
            proof,
            public_inputs: pis,
        }
    }

    #[test]
    fn mutations_change_what_they_claim_to() {
        let c = case(ProofFlavour::UltraKeccak, CircuitId::Register);
        assert_eq!(apply(&Mutation::EmptyProof, &c).proof.len(), 0);
        assert_eq!(
            apply(&Mutation::TruncateProof { keep: 10 }, &c).proof.len(),
            10
        );
        assert_eq!(
            apply(&Mutation::ExtendProof { extra: 3 }, &c).proof.len(),
            c.proof.len() + 3
        );
        let f = apply(&Mutation::FlipProofByte { offset: 5 }, &c);
        assert_eq!(f.proof[5], c.proof[5] ^ 1);
        assert_eq!(f.proof[6..], c.proof[6..]);
        assert_eq!(
            apply(&Mutation::DropPublicInput, &c).public_inputs.len(),
            c.public_inputs.len() - 32
        );
        assert_eq!(
            apply(&Mutation::MisalignPublicInputs, &c)
                .public_inputs
                .len()
                % 32,
            31
        );
        assert!(
            apply(&Mutation::NonCanonicalPublicInput { word: 1 }, &c).public_inputs[32..64]
                .iter()
                .all(|b| *b == 0xff)
        );
    }

    #[test]
    fn swap_changes_statement_but_not_length() {
        let c = case(ProofFlavour::UltraKeccak, CircuitId::Register);
        let s = apply(&Mutation::SwapPublicInputs { a: 0, b: 5 }, &c);
        assert_eq!(s.public_inputs.len(), c.public_inputs.len());
        assert_ne!(s.public_inputs, c.public_inputs);
        assert_eq!(s.public_inputs[..32], c.public_inputs[5 * 32..6 * 32]);
    }

    #[test]
    fn out_of_range_mutations_are_noops_and_filtered() {
        let c = case(ProofFlavour::UltraKeccak, CircuitId::Register);
        assert!(is_noop(&Mutation::FlipProofByte { offset: 10_000_000 }, &c));
        assert!(is_noop(&Mutation::SwapPublicInputs { a: 0, b: 99 }, &c));
    }

    #[test]
    fn standard_suite_is_deterministic_noop_free_and_uniquely_named() {
        for (f, ci) in [
            (ProofFlavour::UltraKeccak, CircuitId::Transfer),
            (ProofFlavour::UltraKeccakZk, CircuitId::Clawback),
        ] {
            let c = case(f, ci);
            let a = standard_suite(&c);
            assert_eq!(a, standard_suite(&c));
            assert!(a.len() >= 20);
            assert!(a.iter().all(|m| !is_noop(m, &c)));
            let mut names: Vec<String> = a.iter().map(Mutation::name).collect();
            names.sort();
            let n = names.len();
            names.dedup();
            assert_eq!(names.len(), n, "mutation names must be unique");
        }
    }

    #[test]
    fn fuzz_suite_is_seeded_distinct_and_flips_exactly_one_bit() {
        let c = case(ProofFlavour::UltraKeccakZk, CircuitId::Register);
        let a = fuzz_suite(&c, 16, 42);
        assert_eq!(a.len(), 16);
        assert_eq!(a, fuzz_suite(&c, 16, 42));
        assert_ne!(a, fuzz_suite(&c, 16, 43));
        for m in &a {
            let f = apply(m, &c);
            let diff: u32 = f
                .proof
                .iter()
                .zip(&c.proof)
                .map(|(x, y)| (x ^ y).count_ones())
                .sum();
            assert_eq!(diff, 1, "{}", m.name());
        }
        let mut names: Vec<String> = a.iter().map(Mutation::name).collect();
        names.dedup();
        assert_eq!(names.len(), 16);
    }

    #[test]
    fn cross_cases_require_the_right_pairing() {
        let zk = case(ProofFlavour::UltraKeccakZk, CircuitId::Register);
        let nz = case(ProofFlavour::UltraKeccak, CircuitId::Register);
        let other = case(ProofFlavour::UltraKeccakZk, CircuitId::Withdraw);
        let c = cross(CrossCase::NonZkProofToZkVerifier, &zk, &nz).unwrap();
        assert_eq!(c.proof.len(), ProofFlavour::UltraKeccak.proof_bytes());
        assert!(cross(CrossCase::NonZkProofToZkVerifier, &nz, &zk).is_none());
        assert!(cross(CrossCase::ProofFromOtherCircuit, &zk, &zk).is_none());
        assert_eq!(
            cross(CrossCase::ProofFromOtherCircuit, &zk, &other)
                .unwrap()
                .proof,
            other.proof
        );
        assert_eq!(
            cross(CrossCase::VkFromOtherCircuit, &zk, &other)
                .unwrap()
                .vk,
            other.vk
        );
    }
}
