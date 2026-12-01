// SPDX-License-Identifier: Apache-2.0
//! Test-vector format and loader. DEMO-ONLY.
//!
//! The format is specified by `schemas/confidential-engine/testvector.schema.json`. Four non-cryptographic kinds are
//! implemented and checked against `sik-ce-crypto`; every cryptographic kind is reserved for
//! ticket CE-027 and later. Evidence rule (AUDIT-PLAN.md): a cryptographic vector counts for
//! gate G-CRYPTO only if an implementation sharing no code and no crypto library with this
//! workspace (planned: TypeScript with `@noble/curves`, CE-028) reproduces it.

use serde::{Deserialize, Serialize};
use sik_ce_crypto::domain::DomainTag;
use sik_ce_crypto::limbs::split_i128_amount;
use sik_ce_crypto::{CryptoError, G1Point, Scalar};

/// A vector file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VectorFile {
    /// Always 1.
    pub format_version: u32,
    /// Suite name, `<name>-v<N>`.
    pub suite: String,
    /// Human description.
    pub description: String,
    /// The vectors.
    pub vectors: Vec<Vector>,
}

/// One vector.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vector {
    /// `<group>/<name>`.
    pub id: String,
    /// Kind string; see the schema.
    pub kind: String,
    /// Kind-specific input.
    pub input: serde_json::Value,
    /// Kind-specific expected output.
    pub expected: serde_json::Value,
    /// Must-reject mutation of a valid vector.
    #[serde(default)]
    pub negative: bool,
    /// Id of the vector this one mutates.
    #[serde(default)]
    pub mutation_of: Option<String>,
}

/// Provenance record stored beside every vector file (docs/CONVENTIONS.md "Fixtures").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provenance {
    /// Vector file name.
    pub file: String,
    /// Generator path.
    pub generator: String,
    /// Generator language.
    pub generator_language: String,
    /// Generation date, ISO 8601.
    pub generated_on: String,
    /// Whether the file contains secrets (must be false for anything not a throwaway).
    pub contains_secrets: bool,
    /// Names of implementations that share no code with this workspace and reproduce the file.
    #[serde(default)]
    pub independent_of: Vec<String>,
}

/// Outcome of checking one vector.
#[derive(Debug, PartialEq, Eq)]
pub enum Checked {
    /// Implemented kind, matched expectation.
    Pass,
    /// Kind reserved for later tickets; not checked.
    Reserved,
}

fn s<'a>(v: &'a serde_json::Value, k: &str) -> Result<&'a str, String> {
    v.get(k)
        .and_then(|x| x.as_str())
        .ok_or_else(|| format!("missing string field {k}"))
}

fn unhex(h: &str) -> Result<Vec<u8>, String> {
    if !h.len().is_multiple_of(2) {
        return Err("odd hex length".into());
    }
    (0..h.len() / 2)
        .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

fn err_name(e: CryptoError) -> String {
    format!("{e:?}")
}

/// Check a single vector against the Rust implementation.
pub fn check_vector(v: &Vector) -> Result<Checked, String> {
    match v.kind.as_str() {
        "limb_split" => {
            let amount: i128 = s(&v.input, "amount")?.parse().map_err(|e| format!("{e}"))?;
            match split_i128_amount(amount) {
                Ok(l) => {
                    let exp: Vec<u64> = v.expected["limbs"]
                        .as_array()
                        .ok_or("expected.limbs missing")?
                        .iter()
                        .map(|x| x.as_u64().unwrap_or(u64::MAX))
                        .collect();
                    let got: Vec<u64> = l.iter().map(|x| *x as u64).collect();
                    (exp == got)
                        .then_some(Checked::Pass)
                        .ok_or(format!("{}: {exp:?} != {got:?}", v.id))
                }
                Err(e) => (s(&v.expected, "error")? == err_name(e))
                    .then_some(Checked::Pass)
                    .ok_or(format!("{}: unexpected error {e:?}", v.id)),
            }
        }
        "scalar_canonical" => {
            let b: [u8; 32] = unhex(s(&v.input, "hex")?)?.try_into().map_err(|_| "len")?;
            let accept = Scalar::from_be_bytes_canonical(&b).is_ok();
            (v.expected["accept"].as_bool() == Some(accept))
                .then_some(Checked::Pass)
                .ok_or(format!("{}: accept={accept}", v.id))
        }
        "point_syntax" => {
            let b: [u8; 64] = unhex(s(&v.input, "hex")?)?.try_into().map_err(|_| "len")?;
            let got = match G1Point::from_be_bytes_wellformed(&b) {
                Ok(_) => "ok".to_string(),
                Err(e) => err_name(e),
            };
            (s(&v.expected, "result")? == got)
                .then_some(Checked::Pass)
                .ok_or(format!("{}: got {got}", v.id))
        }
        "domain_tag_list" => {
            let exp: Vec<&str> = v.expected["tags"]
                .as_array()
                .ok_or("expected.tags missing")?
                .iter()
                .filter_map(|x| x.as_str())
                .collect();
            let got: Vec<&str> = DomainTag::ALL.iter().map(|t| t.as_str()).collect();
            (exp == got)
                .then_some(Checked::Pass)
                .ok_or(format!("{}: tag list drifted", v.id))
        }
        _ => Ok(Checked::Reserved),
    }
}

/// Check every vector in a file; returns (passed, reserved) or the first failure.
pub fn check_file(f: &VectorFile) -> Result<(usize, usize), String> {
    let (mut pass, mut reserved) = (0, 0);
    for v in &f.vectors {
        match check_vector(v)? {
            Checked::Pass => pass += 1,
            Checked::Reserved => reserved += 1,
        }
    }
    Ok((pass, reserved))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn noncrypto_vectors_pass_against_rust() {
        let txt =
            std::fs::read_to_string(root().join("vectors/confidential-engine/noncrypto-v1.json"))
                .unwrap();
        let f: VectorFile = serde_json::from_str(&txt).unwrap();
        assert_eq!(f.format_version, 1);
        let (pass, reserved) = check_file(&f).unwrap();
        assert_eq!(reserved, 0);
        assert!(pass >= 20, "expected the full non-crypto suite, got {pass}");
    }

    #[test]
    fn provenance_file_is_well_formed_and_secret_free() {
        let txt = std::fs::read_to_string(
            root().join("vectors/confidential-engine/noncrypto-v1.provenance.json"),
        )
        .unwrap();
        let p: Provenance = serde_json::from_str(&txt).unwrap();
        assert!(!p.contains_secrets);
        assert_eq!(p.generator_language, "python");
        assert!(!p.independent_of.is_empty());
    }

    #[test]
    fn mutated_expectation_is_caught() {
        let v = Vector {
            id: "scalar_canonical/x".into(),
            kind: "scalar_canonical".into(),
            input: serde_json::json!({ "hex": "00".repeat(32) }),
            expected: serde_json::json!({ "accept": false }),
            negative: true,
            mutation_of: None,
        };
        assert!(check_vector(&v).is_err());
    }
}
