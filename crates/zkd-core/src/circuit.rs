// SPDX-License-Identifier: Apache-2.0
//! The six OpenZeppelin confidential-token circuits (stellar-contracts v0.8.0).
//!
//! All numbers below are read from the committed `.vk.bin` headers and the Nargo workspace at
//! `OpenZeppelin/stellar-contracts` tag `v0.8.0` (commit `ddc327eb92d63709436da3a8455f641c2d5476c5`)
//! on 2026-10-31 [P]. `pins/zk-diff-harness/circuits.json` repeats them and a unit test keeps both in sync.

use serde::{Deserialize, Deserializer, Serialize};

/// Pairing-point fields that bb prepends to the public inputs of every non-recursive proof.
/// [P: Nethermind `types.rs` `PAIRING_POINTS_SIZE = 16`]
pub const PAIRING_POINTS_SIZE: usize = 16;

/// One of OZ's six circuits. Discriminants of [`CircuitId::oz_circuit_type`] mirror the on-chain
/// `CircuitType` enum (`Register=0, Withdraw=1, Transfer=2, SpenderTransfer=3, SetSpender=4,
/// Clawback=100`) [P: `verifier/mod.rs` at v0.8.0]. Deserialises from its stem string only (C10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CircuitId {
    /// `circuit_register`.
    Register,
    /// `circuit_withdraw`.
    Withdraw,
    /// `circuit_transfer`.
    Transfer,
    /// `circuit_spender_transfer`.
    SpenderTransfer,
    /// `circuit_set_spender`.
    SetSpender,
    /// `circuit_clawback` (compliance extension).
    Clawback,
}

impl<'de> Deserialize<'de> for CircuitId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        crate::verifier::deserialize_key(d, "circuit id", CircuitId::from_stem)
    }
}

/// Static facts about a circuit, taken from the committed verification key header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CircuitSpec {
    /// Which circuit.
    pub id: CircuitId,
    /// Nargo package name inside `packages/confidential/circuits`.
    pub nargo_package: &'static str,
    /// On-chain `CircuitType` discriminant.
    pub oz_circuit_type: u32,
    /// `circuit_size` from the VK header (2^log_circuit_size).
    pub circuit_size: u64,
    /// `log_circuit_size` from the VK header.
    pub log_circuit_size: u64,
    /// `public_inputs_size` from the VK header (includes the 16 pairing-point fields).
    pub vk_public_inputs_size: u64,
    /// SHA-256 of `circuits/vks/<name>.vk.bin` at v0.8.0 (1,760 bytes each).
    pub vk_sha256: &'static str,
}

impl CircuitSpec {
    /// Public inputs the *caller* supplies (VK header count minus the pairing points).
    pub const fn user_public_inputs(&self) -> usize {
        self.vk_public_inputs_size as usize - PAIRING_POINTS_SIZE
    }

    /// Public-input byte length the verifier expects (32 bytes per field element, big-endian).
    pub const fn public_inputs_bytes(&self) -> usize {
        self.user_public_inputs() * 32
    }
}

impl CircuitId {
    /// All six circuits in `CircuitType` order (clawback last).
    pub const ALL: [CircuitId; 6] = [
        CircuitId::Register,
        CircuitId::Withdraw,
        CircuitId::Transfer,
        CircuitId::SpenderTransfer,
        CircuitId::SetSpender,
        CircuitId::Clawback,
    ];

    /// Static spec for this circuit.
    pub const fn spec(self) -> CircuitSpec {
        match self {
            CircuitId::Register => CircuitSpec {
                id: self,
                nargo_package: "circuit_register",
                oz_circuit_type: 0,
                circuit_size: 8192,
                log_circuit_size: 13,
                vk_public_inputs_size: 22,
                vk_sha256: "f994f89b761fac6905926971ab43a60928e39449dbabe934c32d3e13540c3f51",
            },
            CircuitId::Withdraw => CircuitSpec {
                id: self,
                nargo_package: "circuit_withdraw",
                oz_circuit_type: 1,
                circuit_size: 16384,
                log_circuit_size: 14,
                vk_public_inputs_size: 32,
                vk_sha256: "9af904154ad8a92861cb2064e499d777ef571a3144636f549263fe8f5a28af74",
            },
            CircuitId::Transfer => CircuitSpec {
                id: self,
                nargo_package: "circuit_transfer",
                oz_circuit_type: 2,
                circuit_size: 16384,
                log_circuit_size: 14,
                vk_public_inputs_size: 41,
                vk_sha256: "cd77164631a37072d9ef85413b63f12dbaf7720a7c9069afc07277b02932b963",
            },
            CircuitId::SpenderTransfer => CircuitSpec {
                id: self,
                nargo_package: "circuit_spender_transfer",
                oz_circuit_type: 3,
                circuit_size: 16384,
                log_circuit_size: 14,
                vk_public_inputs_size: 41,
                vk_sha256: "c979e925ba265e207dd0de919dc29577e270bf7f75340a487e0d1b6396394ddc",
            },
            CircuitId::SetSpender => CircuitSpec {
                id: self,
                nargo_package: "circuit_set_spender",
                oz_circuit_type: 4,
                circuit_size: 16384,
                log_circuit_size: 14,
                vk_public_inputs_size: 42,
                vk_sha256: "8e5fc7db817e6ba1a536f9b1f98bc75e64ce14e35f636d7f05ca22ed7a8fd656",
            },
            CircuitId::Clawback => CircuitSpec {
                id: self,
                nargo_package: "circuit_clawback",
                oz_circuit_type: 100,
                circuit_size: 8192,
                log_circuit_size: 13,
                vk_public_inputs_size: 27,
                vk_sha256: "665eb9cf680c89228084647b0d601183f44678c259ed400bd08226024310560b",
            },
        }
    }

    /// File stem used by OZ for `vks/<stem>.vk.bin` and by this repo for fixtures.
    pub const fn stem(self) -> &'static str {
        match self {
            CircuitId::Register => "register",
            CircuitId::Withdraw => "withdraw",
            CircuitId::Transfer => "transfer",
            CircuitId::SpenderTransfer => "spender_transfer",
            CircuitId::SetSpender => "set_spender",
            CircuitId::Clawback => "clawback",
        }
    }

    /// Parse a stem such as `spender_transfer`.
    pub fn from_stem(s: &str) -> Option<CircuitId> {
        CircuitId::ALL.into_iter().find(|c| c.stem() == s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_circuits_with_distinct_types() {
        let mut types: Vec<u32> = CircuitId::ALL
            .iter()
            .map(|c| c.spec().oz_circuit_type)
            .collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types.len(), 6);
    }

    #[test]
    fn user_public_input_counts_match_vk_headers() {
        let counts: Vec<usize> = CircuitId::ALL
            .iter()
            .map(|c| c.spec().user_public_inputs())
            .collect();
        // register, withdraw, transfer, spender_transfer, set_spender, clawback
        assert_eq!(counts, vec![6, 16, 25, 25, 26, 11]);
    }

    #[test]
    fn circuit_size_is_two_to_the_log() {
        for c in CircuitId::ALL {
            let s = c.spec();
            assert_eq!(s.circuit_size, 1u64 << s.log_circuit_size, "{}", c.stem());
        }
    }

    #[test]
    fn stems_round_trip() {
        for c in CircuitId::ALL {
            assert_eq!(CircuitId::from_stem(c.stem()), Some(c));
        }
        assert_eq!(CircuitId::from_stem("nope"), None);
    }
}
