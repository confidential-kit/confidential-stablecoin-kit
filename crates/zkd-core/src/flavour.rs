// SPDX-License-Identifier: Apache-2.0
//! Proof flavours of Barretenberg v0.87.0 relevant to OZ's confidential token.

use serde::{Deserialize, Deserializer, Serialize};

/// Number of 32-byte field elements in a non-ZK `UltraKeccakFlavor` proof (public inputs excluded).
/// [P: Nethermind crate README and `lib.rs`, 2026-10-31]
pub const NON_ZK_PROOF_FIELDS: usize = 456;
/// Number of 32-byte field elements in a `UltraKeccakZKFlavor` proof (public inputs excluded).
/// [P: perch `zk.rs` `ZK_PROOF_FIELDS`, PR #38 `lib.rs`, 2026-10-31]
pub const ZK_PROOF_FIELDS: usize = 507;
/// Bytes per field element.
pub const FIELD_BYTES: usize = 32;
/// Verification keys are 1,760 bytes for both flavours at bb 0.87.0. [P: OZ `vks/README.md`; PR #38 body]
pub const VK_BYTES: usize = 1760;

/// Which Barretenberg flavour produced (or is expected to verify) a proof. Deserialises from its
/// snake_case string only (C10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProofFlavour {
    /// `UltraKeccakFlavor`: `bb prove --scheme ultra_honk --oracle_hash keccak` (no masking).
    UltraKeccak,
    /// `UltraKeccakZKFlavor`: the same command plus `--zk` (Libra masking, hiding polynomial).
    UltraKeccakZk,
}

impl<'de> Deserialize<'de> for ProofFlavour {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        crate::verifier::deserialize_key(d, "proof flavour", |s| match s {
            "ultra_keccak" => Some(ProofFlavour::UltraKeccak),
            "ultra_keccak_zk" => Some(ProofFlavour::UltraKeccakZk),
            _ => None,
        })
    }
}

impl ProofFlavour {
    /// Both flavours, non-ZK first.
    pub const ALL: [ProofFlavour; 2] = [ProofFlavour::UltraKeccak, ProofFlavour::UltraKeccakZk];

    /// Proof length in 32-byte field elements.
    pub const fn proof_fields(self) -> usize {
        match self {
            ProofFlavour::UltraKeccak => NON_ZK_PROOF_FIELDS,
            ProofFlavour::UltraKeccakZk => ZK_PROOF_FIELDS,
        }
    }

    /// Proof length in bytes.
    pub const fn proof_bytes(self) -> usize {
        self.proof_fields() * FIELD_BYTES
    }

    /// Whether `bb prove` is invoked with `--zk`.
    pub const fn uses_zk_flag(self) -> bool {
        matches!(self, ProofFlavour::UltraKeccakZk)
    }

    /// Infer the flavour from a proof length, as PR #38's `ProofFlavor::from_proof_len` does.
    pub const fn from_proof_len(len: usize) -> Option<ProofFlavour> {
        if len == ProofFlavour::UltraKeccak.proof_bytes() {
            Some(ProofFlavour::UltraKeccak)
        } else if len == ProofFlavour::UltraKeccakZk.proof_bytes() {
            Some(ProofFlavour::UltraKeccakZk)
        } else {
            None
        }
    }

    /// The other flavour (used by the wrong-flavour negative tests).
    pub const fn other(self) -> ProofFlavour {
        match self {
            ProofFlavour::UltraKeccak => ProofFlavour::UltraKeccakZk,
            ProofFlavour::UltraKeccakZk => ProofFlavour::UltraKeccak,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_lengths_match_published_values() {
        assert_eq!(ProofFlavour::UltraKeccak.proof_bytes(), 14_592);
        assert_eq!(ProofFlavour::UltraKeccakZk.proof_bytes(), 16_224);
    }

    #[test]
    fn length_inference_round_trips() {
        for f in ProofFlavour::ALL {
            assert_eq!(ProofFlavour::from_proof_len(f.proof_bytes()), Some(f));
            assert_eq!(f.other().other(), f);
        }
        assert_eq!(ProofFlavour::from_proof_len(0), None);
    }

    #[test]
    fn only_zk_uses_the_zk_flag() {
        assert!(!ProofFlavour::UltraKeccak.uses_zk_flag());
        assert!(ProofFlavour::UltraKeccakZk.uses_zk_flag());
    }
}
