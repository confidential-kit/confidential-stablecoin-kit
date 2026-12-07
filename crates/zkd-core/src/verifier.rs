// SPDX-License-Identifier: Apache-2.0
//! Identity and verdict types for the verifiers under test.

use crate::flavour::ProofFlavour;
use serde::{Deserialize, Deserializer, Serialize, de};
use std::fmt;

/// Reads an id from a JSON string only, exact key match (C10). serde's derived form would also
/// accept the externally tagged `{"<id>": null}`, so two byte strings would name one id.
struct KeyVisitor<T> {
    what: &'static str,
    parse: fn(&str) -> Option<T>,
}

impl<T> de::Visitor<'_> for KeyVisitor<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a known {} as a string", self.what)
    }

    fn visit_str<E: de::Error>(self, s: &str) -> Result<T, E> {
        (self.parse)(s).ok_or_else(|| E::invalid_value(de::Unexpected::Str(s), &self))
    }
}

/// Deserialise a key-typed value from a string only (shared by [`VerifierId`], [`Verdict`],
/// [`RejectKind`], [`crate::profile::ProverProfile`], [`crate::matrix::Expectation`],
/// [`crate::circuit::CircuitId`] and [`crate::flavour::ProofFlavour`]).
pub(crate) fn deserialize_key<'de, D: Deserializer<'de>, T>(
    d: D,
    what: &'static str,
    parse: fn(&str) -> Option<T>,
) -> Result<T, D::Error> {
    d.deserialize_str(KeyVisitor { what, parse })
}

/// A verifier under test. The ids are stable keys used in `pins/zk-diff-harness/verifiers.json`, adapter binary
/// names (`zkd-adapter-<id with dashes>`) and the result matrix. Deserialises from the key string
/// only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifierId {
    /// `NethermindEth/rs-soroban-ultrahonk` `main` (non-ZK control; OZ-audited at an earlier commit).
    NethermindMain,
    /// PR #38 head (`indextree/rs-soroban-ultrahonk` branch `feat/zk`): ZK port, unreviewed.
    NethermindPr38,
    /// `stellar-registry/perch` `vendor/ultrahonk-soroban-verifier` with the `zk.rs` delta (unaudited).
    PerchZk,
    /// PR #38 at `de1dfa75`, the commit the 2026-11-08 run measured and upstream later showed
    /// forgeable: known-vulnerable control, forgery regression family only. Not in [`Self::ALL`].
    NethermindPr38Vulnerable,
}

impl VerifierId {
    /// The full-matrix verifiers (`Plan::full()`, the default of `zkd run --verifiers`). The
    /// known-vulnerable control is left out; it runs only when named (SPEC 2.3).
    pub const ALL: [VerifierId; 3] = [
        VerifierId::NethermindMain,
        VerifierId::NethermindPr38,
        VerifierId::PerchZk,
    ];

    /// Every known verifier id: [`Self::ALL`] plus the known-vulnerable control.
    pub const KNOWN: [VerifierId; 4] = [
        VerifierId::NethermindMain,
        VerifierId::NethermindPr38,
        VerifierId::PerchZk,
        VerifierId::NethermindPr38Vulnerable,
    ];

    /// Stable snake_case key.
    pub const fn key(self) -> &'static str {
        match self {
            VerifierId::NethermindMain => "nethermind_main",
            VerifierId::NethermindPr38 => "nethermind_pr38",
            VerifierId::PerchZk => "perch_zk",
            VerifierId::NethermindPr38Vulnerable => "nethermind_pr38_vulnerable",
        }
    }

    /// Adapter binary name (`zkd-adapter-nethermind-main`, ...).
    pub fn adapter_binary(self) -> String {
        format!("zkd-adapter-{}", self.key().replace('_', "-"))
    }

    /// Flavours the verifier claims to accept [P: READMEs and sources, 2026-10-31].
    pub const fn claimed_flavours(self) -> &'static [ProofFlavour] {
        match self {
            VerifierId::NethermindMain => &[ProofFlavour::UltraKeccak],
            VerifierId::NethermindPr38
            | VerifierId::PerchZk
            | VerifierId::NethermindPr38Vulnerable => {
                &[ProofFlavour::UltraKeccak, ProofFlavour::UltraKeccakZk]
            }
        }
    }

    /// Whether the verifier is the non-ZK control (must reject every ZK proof).
    pub const fn is_control(self) -> bool {
        matches!(self, VerifierId::NethermindMain)
    }

    /// Parse a stable key (any known id, including ones outside the full matrix).
    pub fn from_key(s: &str) -> Option<VerifierId> {
        VerifierId::KNOWN.into_iter().find(|v| v.key() == s)
    }
}

impl<'de> Deserialize<'de> for VerifierId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        deserialize_key(d, "verifier id", VerifierId::from_key)
    }
}

/// Outcome class of one verification attempt. Deserialises from its snake_case string only (C10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The verifier returned success.
    Accept,
    /// The verifier returned a clean error.
    Reject,
    /// The adapter process panicked, trapped, ran out of budget or timed out. For negative tests
    /// this is a finding in its own right (a verifier should reject, not crash).
    Crash,
    /// The verifier does not support the requested flavour or operation.
    Unsupported,
}

/// Coarse reason attached to a [`Verdict::Reject`], aligned to the error variants the three
/// codebases expose (`InvalidInput`, `SumcheckFailed`, `ShplonkFailed`, VK load failures).
/// Deserialises from its snake_case string only (C10).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectKind {
    /// Verification key could not be loaded.
    VkLoad,
    /// Proof or public inputs rejected before any cryptographic check (length, canonical form).
    InvalidInput,
    /// Sumcheck failed.
    SumcheckFailed,
    /// Shplemini/KZG batch opening or pairing check failed.
    ShplonkFailed,
    /// Anything else; the adapter puts the verifier's own message in `detail`.
    Other,
}

impl<'de> Deserialize<'de> for Verdict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        deserialize_key(d, "verdict", |s| match s {
            "accept" => Some(Verdict::Accept),
            "reject" => Some(Verdict::Reject),
            "crash" => Some(Verdict::Crash),
            "unsupported" => Some(Verdict::Unsupported),
            _ => None,
        })
    }
}

impl<'de> Deserialize<'de> for RejectKind {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        deserialize_key(d, "reject kind", |s| match s {
            "vk_load" => Some(RejectKind::VkLoad),
            "invalid_input" => Some(RejectKind::InvalidInput),
            "sumcheck_failed" => Some(RejectKind::SumcheckFailed),
            "shplonk_failed" => Some(RejectKind::ShplonkFailed),
            "other" => Some(RejectKind::Other),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_binaries_are_stable() {
        assert_eq!(VerifierId::NethermindPr38.key(), "nethermind_pr38");
        assert_eq!(VerifierId::PerchZk.adapter_binary(), "zkd-adapter-perch-zk");
        for v in VerifierId::ALL {
            assert_eq!(VerifierId::from_key(v.key()), Some(v));
        }
    }

    #[test]
    fn only_main_is_the_control_and_it_is_non_zk_only() {
        assert!(VerifierId::NethermindMain.is_control());
        assert_eq!(
            VerifierId::NethermindMain.claimed_flavours(),
            &[ProofFlavour::UltraKeccak]
        );
        assert!(!VerifierId::PerchZk.is_control());
    }
}
