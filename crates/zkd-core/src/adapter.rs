// SPDX-License-Identifier: Apache-2.0
//! Adapter protocol v1: how the harness talks to a per-verifier adapter binary.
//!
//! Why a process boundary: the three verifiers pin different `soroban-sdk` majors (26, 27, 28)
//! and a verifier that panics or traps must not take the harness down. Each adapter reads **one
//! JSON line** from stdin and writes **one JSON line** to stdout. Hex fields are lowercase,
//! no `0x` prefix. A non-zero exit status or empty stdout is classified as [`Verdict::Crash`] by
//! the host (ZKD-009).

use crate::flavour::ProofFlavour;
use crate::verifier::{RejectKind, Verdict, VerifierId};
use serde::{Deserialize, Serialize};

/// Protocol version string echoed in every response.
pub const PROTOCOL: &str = "zkd-adapter/1";

/// A request sent to an adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AdapterRequest {
    /// Ask the adapter to describe itself (pinned commit, SDK major, claimed flavours).
    Info,
    /// Verify one proof.
    Verify(VerifyRequest),
}

/// Payload of [`AdapterRequest::Verify`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyRequest {
    /// Verification key bytes, hex (1,760 bytes for bb 0.87.0).
    pub vk_hex: String,
    /// Proof bytes, hex (14,592 non-ZK, 16,224 ZK; anything else is a negative test).
    pub proof_hex: String,
    /// Public inputs, concatenated big-endian 32-byte field elements, hex (pairing points excluded).
    pub public_inputs_hex: String,
    /// Flavour the *caller* wants enforced, for verifiers that take one explicitly
    /// (`verify_with_flavor` in PR #38). `None` lets the verifier infer from proof length.
    pub require_flavour: Option<ProofFlavour>,
}

/// A response from an adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AdapterResponse {
    /// Reply to [`AdapterRequest::Info`].
    Info(AdapterInfo),
    /// Reply to [`AdapterRequest::Verify`].
    Verify(VerifyResponse),
}

/// Self-description of an adapter build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterInfo {
    /// Always [`PROTOCOL`].
    pub protocol: String,
    /// Which verifier this adapter wraps.
    pub verifier: VerifierId,
    /// Git revision of the verifier crate the adapter was built against.
    pub verifier_rev: String,
    /// `soroban-sdk` major the adapter links.
    pub soroban_sdk_major: u32,
    /// Flavours the adapter can attempt.
    pub flavours: Vec<ProofFlavour>,
    /// SHA-256 of the probe contract Wasm the adapter registers (the verifier compiled for
    /// `wasm32v1-none`), when the file is present. Absent in adapters older than ZKD-008.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe_wasm_sha256: Option<String>,
}

/// Result of one verification attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyResponse {
    /// Accept / reject / unsupported (crash is decided by the host, never self-reported).
    pub verdict: Verdict,
    /// Reason class when `verdict == Reject`.
    pub reject_kind: Option<RejectKind>,
    /// The verifier's own error text, verbatim.
    pub detail: String,
    /// Soroban CPU instructions charged to the verification call (budget metering), if measured.
    pub cpu_instructions: Option<u64>,
    /// Soroban memory bytes charged, if measured.
    pub memory_bytes: Option<u64>,
}

impl VerifyResponse {
    /// A clean rejection.
    pub fn reject(kind: RejectKind, detail: impl Into<String>) -> Self {
        Self {
            verdict: Verdict::Reject,
            reject_kind: Some(kind),
            detail: detail.into(),
            cpu_instructions: None,
            memory_bytes: None,
        }
    }

    /// An acceptance.
    pub fn accept() -> Self {
        Self {
            verdict: Verdict::Accept,
            reject_kind: None,
            detail: String::new(),
            cpu_instructions: None,
            memory_bytes: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_wire_format_is_stable() {
        let req = AdapterRequest::Verify(VerifyRequest {
            vk_hex: "00".into(),
            proof_hex: "01".into(),
            public_inputs_hex: String::new(),
            require_flavour: Some(ProofFlavour::UltraKeccakZk),
        });
        let line = serde_json::to_string(&req).unwrap();
        assert_eq!(
            line,
            r#"{"op":"verify","vk_hex":"00","proof_hex":"01","public_inputs_hex":"","require_flavour":"ultra_keccak_zk"}"#
        );
        assert_eq!(serde_json::from_str::<AdapterRequest>(&line).unwrap(), req);
        assert_eq!(
            serde_json::to_string(&AdapterRequest::Info).unwrap(),
            r#"{"op":"info"}"#
        );
    }

    #[test]
    fn response_round_trips() {
        let r = AdapterResponse::Verify(VerifyResponse::reject(RejectKind::ShplonkFailed, "x"));
        let line = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<AdapterResponse>(&line).unwrap(), r);
    }
}
