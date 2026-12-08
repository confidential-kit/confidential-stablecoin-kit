// SPDX-License-Identifier: Apache-2.0
//! Prover profiles (SPEC 2.2) and the valid-proof expectation table (SPEC 3.3).
//!
//! The proof format depends on the prover profile as well as the flavour (C15): the fixed
//! `nethermind_pr38` keeps the stock ZK proof length but rejects stock ZK proofs. So the expectation
//! for a valid proof is keyed by verifier, flavour and profile. M3 has the stock profiles only; the
//! patched-prover profile is milestone M3b.

use crate::flavour::ProofFlavour;
use crate::matrix::Expectation;
use crate::verifier::{VerifierId, deserialize_key};
use serde::{Deserialize, Deserializer, Serialize};

/// A pinned nargo/bb pair that produces the proofs of one run (SPEC 2.2). The wire form is the
/// key (`"oz"`, `"nethermind"`), used by `--prover-profile` and the matrix header `prover_profile`.
/// Deserialises from the key string only (C10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProverProfile {
    /// nargo 1.0.0-beta.11 + stock bb 0.87.0, what OZ CI uses. The default.
    #[default]
    Oz,
    /// nargo 1.0.0-beta.9 + stock bb 0.87.0, what Nethermind's verifier and Perch document.
    Nethermind,
}

impl ProverProfile {
    /// Every profile, the default first.
    pub const ALL: [ProverProfile; 2] = [ProverProfile::Oz, ProverProfile::Nethermind];

    /// Stable key, equal to the serde wire form.
    pub const fn key(self) -> &'static str {
        match self {
            ProverProfile::Oz => "oz",
            ProverProfile::Nethermind => "nethermind",
        }
    }

    /// Parse a key. Exact match only: no case folding, no trimming (C10).
    pub fn from_key(s: &str) -> Option<ProverProfile> {
        ProverProfile::ALL.into_iter().find(|p| p.key() == s)
    }
}

impl<'de> Deserialize<'de> for ProverProfile {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        deserialize_key(d, "prover profile", ProverProfile::from_key)
    }
}

const CLAIMED: &str = "claimed flavour";
const CONTROL_NON_ZK: &str = "control: non-ZK only";
const FORMAT_CHANGE: &str = "format change, upstream fix (not a regression)";

/// The SPEC 3.3 row for one point: `(expected, label)`.
fn row(
    verifier: VerifierId,
    flavour: ProofFlavour,
    profile: ProverProfile,
) -> (Expectation, &'static str) {
    use Expectation::{Accept, Reject};
    use ProofFlavour::{UltraKeccak, UltraKeccakZk};
    // Both stock profiles run the same bb 0.87.0 with byte-identical VKs (SPEC 2.2), so their rows
    // agree. The match is exhaustive so that a new profile must be given its own rows.
    match profile {
        ProverProfile::Oz | ProverProfile::Nethermind => match (verifier, flavour) {
            (VerifierId::NethermindMain, UltraKeccak) => (Accept, CLAIMED),
            (VerifierId::NethermindMain, UltraKeccakZk) => (Reject, CONTROL_NON_ZK),
            (VerifierId::NethermindPr38, UltraKeccak) => (Accept, CLAIMED),
            (VerifierId::NethermindPr38, UltraKeccakZk) => (Reject, FORMAT_CHANGE),
            (VerifierId::NethermindPr38Vulnerable, UltraKeccak) => (Accept, CLAIMED),
            (VerifierId::NethermindPr38Vulnerable, UltraKeccakZk) => (Accept, CLAIMED),
            (VerifierId::PerchZk, UltraKeccak) => (Accept, CLAIMED),
            (VerifierId::PerchZk, UltraKeccakZk) => (Accept, CLAIMED),
        },
    }
}

/// What a valid proof of `flavour`, made under `profile`, should get from `verifier`: the
/// `expected` column of SPEC 3.3. Replaces the rule "accept iff the flavour is claimed".
pub fn expected_for_valid_proof(
    verifier: VerifierId,
    flavour: ProofFlavour,
    profile: ProverProfile,
) -> Expectation {
    row(verifier, flavour, profile).0
}

/// The `label` column of SPEC 3.3 for the same point, verbatim.
pub fn valid_proof_label(
    verifier: VerifierId,
    flavour: ProofFlavour,
    profile: ProverProfile,
) -> &'static str {
    row(verifier, flavour, profile).1
}

/// The SPEC 3.3 "Regression expectations" table: what `verifier` should do with the published
/// artefact `artefact_id` (SPEC 2.4). `None` for any pair not in the table, including every
/// verifier outside the artefact's public rows (`perch_zk`, `nethermind_main`; SPEC 5a). Exact
/// match on the id: no case folding, no trimming (C10).
pub fn expected_for_regression(verifier: VerifierId, artefact_id: &str) -> Option<Expectation> {
    match (verifier, artefact_id) {
        (VerifierId::NethermindPr38Vulnerable, "pr38_libra_forged") => Some(Expectation::Accept),
        (VerifierId::NethermindPr38, "pr38_libra_forged") => Some(Expectation::Reject),
        _ => None,
    }
}
