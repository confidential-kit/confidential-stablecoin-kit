// SPDX-License-Identifier: Apache-2.0
//! Typed access to `pins/zk-diff-harness/*.json`. The files are embedded at compile time so the binaries cannot
//! drift from the repository they were built in; tests keep them consistent with the Rust
//! constants and with `scripts/zk-diff-harness/zk-toolchain.sh`.

use crate::error::{Result, ZkdError};
use crate::verifier::VerifierId;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const TOOLCHAIN_JSON: &str = include_str!("../../../pins/zk-diff-harness/toolchain.json");
const CIRCUITS_JSON: &str = include_str!("../../../pins/zk-diff-harness/circuits.json");
const VERIFIERS_JSON: &str = include_str!("../../../pins/zk-diff-harness/verifiers.json");

/// One downloadable, hash-pinned release asset.
#[derive(Debug, Clone, Deserialize)]
pub struct Asset {
    /// File name of the release asset.
    pub asset: String,
    /// Download URL.
    pub url: String,
    /// Lowercase hex SHA-256 of the archive.
    pub sha256: String,
}

/// A nargo+bb pair.
#[derive(Debug, Clone, Deserialize)]
pub struct Profile {
    /// nargo version string.
    pub nargo: String,
    /// bb version string.
    pub bb: String,
}

/// `pins/zk-diff-harness/toolchain.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct ToolchainPins {
    /// Named profiles (`oz`, `nethermind`).
    pub profiles: BTreeMap<String, Profile>,
    /// tool -> version -> platform -> asset.
    pub assets: BTreeMap<String, BTreeMap<String, BTreeMap<String, Asset>>>,
}

/// One circuit row in `pins/zk-diff-harness/circuits.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct CircuitPin {
    /// Stem (`spender_transfer`).
    pub id: String,
    /// Nargo package.
    pub package: String,
    /// On-chain circuit type.
    pub oz_circuit_type: u32,
    /// 2^log.
    pub circuit_size: u64,
    /// log2 circuit size.
    pub log_circuit_size: u64,
    /// VK header public-input count.
    pub vk_public_inputs_size: u64,
    /// Caller-supplied public inputs.
    pub user_public_inputs: usize,
    /// SHA-256 of the committed `.vk.bin`.
    pub vk_sha256: String,
}

/// `pins/zk-diff-harness/circuits.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct CircuitPins {
    /// Repository URL.
    pub repo: String,
    /// Pinned commit.
    pub rev: String,
    /// Path of the Nargo workspace inside the repo.
    pub circuits_path: String,
    /// CI nargo pin.
    pub nargo_ci_pin: String,
    /// CI bb pin.
    pub bb_ci_pin: String,
    /// The six circuits.
    pub circuits: Vec<CircuitPin>,
}

/// One verifier row in `pins/zk-diff-harness/verifiers.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct VerifierPin {
    /// Stable key; must be a known [`VerifierId`] key (an unknown id is a parse error).
    #[serde(deserialize_with = "known_verifier_key")]
    pub id: String,
    /// Git URL.
    pub repo: String,
    /// Full commit SHA.
    pub rev: String,
    /// Path of the crate inside the repo.
    pub crate_path: String,
    /// Licence as read.
    pub licence: String,
    /// `soroban-sdk` major the crate links.
    pub soroban_sdk_major: u32,
    /// Audit status sentence.
    pub audit: String,
}

/// Accept only the exact key of a known [`VerifierId`], so a typo cannot pin nothing.
fn known_verifier_key<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<String, D::Error> {
    let s = String::deserialize(d)?;
    match VerifierId::from_key(&s) {
        Some(_) => Ok(s),
        None => Err(serde::de::Error::custom(format!(
            "unknown active verifier id {s:?}"
        ))),
    }
}

/// A candidate verifier that is not in the active matrix.
#[derive(Debug, Clone, Deserialize)]
pub struct CandidatePin {
    /// Stable key.
    pub id: String,
    /// Git URL.
    pub repo: String,
    /// Commit SHA.
    pub rev: String,
    /// `deferred` or `excluded`.
    pub status: String,
    /// Why.
    pub reason: String,
}

/// `pins/zk-diff-harness/verifiers.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct VerifierPins {
    /// Verifiers in the matrix. Each id appears once (a repeated id is a parse error).
    #[serde(deserialize_with = "distinct_active_ids")]
    pub active: Vec<VerifierPin>,
    /// Verifiers not in the matrix, with the reason.
    pub candidates: Vec<CandidatePin>,
}

/// Refuse a repeated active id, so which pin is "the" verifier never depends on order (C10).
fn distinct_active_ids<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<VerifierPin>, D::Error> {
    let active = Vec::<VerifierPin>::deserialize(d)?;
    let mut seen = BTreeSet::new();
    for p in &active {
        if !seen.insert(p.id.as_str()) {
            return Err(serde::de::Error::custom(format!(
                "active verifier id {:?} appears more than once",
                p.id
            )));
        }
    }
    Ok(active)
}

fn parse<T: for<'de> Deserialize<'de>>(name: &str, text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|e| ZkdError::Pins {
        path: name.to_string(),
        reason: e.to_string(),
    })
}

/// Load `pins/zk-diff-harness/toolchain.json`.
pub fn toolchain() -> Result<ToolchainPins> {
    parse("pins/zk-diff-harness/toolchain.json", TOOLCHAIN_JSON)
}

/// Load `pins/zk-diff-harness/circuits.json`.
pub fn circuits() -> Result<CircuitPins> {
    parse("pins/zk-diff-harness/circuits.json", CIRCUITS_JSON)
}

/// Load `pins/zk-diff-harness/verifiers.json`.
pub fn verifiers() -> Result<VerifierPins> {
    parse("pins/zk-diff-harness/verifiers.json", VERIFIERS_JSON)
}

/// Platform key for the current host as used in `pins/zk-diff-harness/toolchain.json`, or `None` if unsupported.
pub fn host_platform() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("linux-x86_64"),
        ("macos", "aarch64") => Some("darwin-arm64"),
        ("macos", "x86_64") => Some("darwin-x86_64"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circuit::CircuitId;
    use crate::verifier::VerifierId;

    fn is_hex(s: &str, len: usize) -> bool {
        s.len() == len
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }

    #[test]
    fn circuit_pins_match_rust_constants() {
        let pins = circuits().unwrap();
        assert!(is_hex(&pins.rev, 40));
        assert_eq!(pins.circuits.len(), 6);
        for c in CircuitId::ALL {
            let s = c.spec();
            let p = pins
                .circuits
                .iter()
                .find(|p| p.id == c.stem())
                .expect("pinned");
            assert_eq!(p.package, s.nargo_package);
            assert_eq!(p.oz_circuit_type, s.oz_circuit_type);
            assert_eq!(p.circuit_size, s.circuit_size);
            assert_eq!(p.log_circuit_size, s.log_circuit_size);
            assert_eq!(p.vk_public_inputs_size, s.vk_public_inputs_size);
            assert_eq!(p.user_public_inputs, s.user_public_inputs());
            assert_eq!(p.vk_sha256, s.vk_sha256);
            assert!(is_hex(&p.vk_sha256, 64));
        }
    }

    #[test]
    fn verifier_pins_cover_every_verifier_id_with_full_shas() {
        let pins = verifiers().unwrap();
        for v in VerifierId::KNOWN {
            let p = pins
                .active
                .iter()
                .find(|p| p.id == v.key())
                .expect("pinned");
            assert!(is_hex(&p.rev, 40), "{} rev must be a full SHA", p.id);
            assert!(p.repo.starts_with("https://github.com/"));
        }
        for c in &pins.candidates {
            assert!(is_hex(&c.rev, 40), "{} rev must be a full SHA", c.id);
            assert!(matches!(c.status.as_str(), "deferred" | "excluded"));
        }
    }

    #[test]
    fn toolchain_pins_have_hashes_for_every_profile_and_platform() {
        let t = toolchain().unwrap();
        for (name, prof) in &t.profiles {
            for platform in ["linux-x86_64", "darwin-arm64", "darwin-x86_64"] {
                let n = &t.assets["nargo"][&prof.nargo][platform];
                let b = &t.assets["bb"][&prof.bb][platform];
                assert!(is_hex(&n.sha256, 64), "{name}/{platform} nargo");
                assert!(is_hex(&b.sha256, 64), "{name}/{platform} bb");
            }
        }
    }

    /// `scripts/zk-diff-harness/zk-toolchain.sh` carries its own copy of the pins (so it works without jq or
    /// cargo). Every pinned hash must appear in the script, and vice versa.
    #[test]
    fn toolchain_script_agrees_with_pins_json() {
        let script = include_str!("../../../scripts/zk-diff-harness/zk-toolchain.sh");
        let t = toolchain().unwrap();
        let mut json_hashes: Vec<&str> = Vec::new();
        for tool in t.assets.values() {
            for version in tool.values() {
                for asset in version.values() {
                    json_hashes.push(&asset.sha256);
                    assert!(
                        script.contains(&asset.sha256),
                        "script lacks {}",
                        asset.sha256
                    );
                }
            }
        }
        for line in script
            .lines()
            .filter(|l| l.trim_start().starts_with("sha256="))
        {
            let h = line.split('"').nth(1).unwrap_or("");
            assert!(
                json_hashes.contains(&h),
                "script hash {h} is not in pins/zk-diff-harness/toolchain.json"
            );
        }
    }
}
