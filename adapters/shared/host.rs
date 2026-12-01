// SPDX-License-Identifier: Apache-2.0
//! Shared host side of every adapter (included with `#[path]` by each adapter's `main.rs`; each
//! adapter links its own `soroban-sdk` major, whose test-host API is identical for what is used here).
//!
//! What happens per request (protocol zkd-adapter/1, see crates/zkd-core/src/adapter.rs):
//! 1. Read one JSON line from stdin.
//! 2. Build a Soroban test `Env` (testutils, snapshot capture off), register the verifier's probe
//!    contract from its Wasm (`zkd-probe-<id>.wasm`, built by `scripts/build-adapters.sh` with
//!    `stellar contract build`), so the verifier runs as Wasm under the host's metering, as on chain.
//! 3. Reset the budget to unlimited, invoke `verify(vk, proof, public_inputs, flavour)` once, read
//!    CPU instructions and memory bytes charged. That cost covers one contract invocation: VM
//!    instantiation, VK parsing and verification. It is the Soroban test host's cost model on this
//!    machine, not a network measurement (SPEC 3.2, 4.4; docs/metering.md).
//! 4. A contract error maps to `reject` with a reason class. A trap (panic, unreachable, host error
//!    that is not a contract error) is NOT self-reported: the adapter writes the reason to stderr and
//!    exits with status 70, and the harness host classifies the cell as `crash` (SPEC 3.2, I3).

use sik_zkd_core::adapter::{
    AdapterInfo, AdapterRequest, AdapterResponse, PROTOCOL, VerifyRequest, VerifyResponse,
};
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::verifier::{RejectKind, Verdict, VerifierId};
use soroban_sdk::testutils::EnvTestConfig;
use soroban_sdk::{Bytes, Env, IntoVal, Symbol, Val, Vec as SVec};
use std::io::Read;
use std::path::PathBuf;

/// Exit status used when the verifier trapped; the harness host turns it into `crash`.
pub const TRAP_EXIT: i32 = 70;

/// Probe contract error codes (must match `probe/src/lib.rs` in every adapter).
pub mod code {
    pub const VK_WRONG_LENGTH: u32 = 1;
    pub const VK_INVALID_PARAMETERS: u32 = 2;
    pub const VK_INVALID_POINT: u32 = 3;
    pub const INVALID_INPUT: u32 = 4;
    pub const SUMCHECK_FAILED: u32 = 5;
    pub const SHPLONK_FAILED: u32 = 6;
    pub const UNSUPPORTED_FLAVOUR: u32 = 7;
}

/// Static description of one adapter build.
pub struct Adapter {
    pub verifier: VerifierId,
    pub verifier_rev: &'static str,
    pub soroban_sdk_major: u32,
    pub flavours: &'static [ProofFlavour],
}

/// Map a probe contract error code to the harness reject class and a verbatim detail.
pub fn classify(code_value: u32) -> (Verdict, Option<RejectKind>, &'static str) {
    match code_value {
        code::VK_WRONG_LENGTH => (
            Verdict::Reject,
            Some(RejectKind::VkLoad),
            "VkLoadError::WrongLength",
        ),
        code::VK_INVALID_PARAMETERS => (
            Verdict::Reject,
            Some(RejectKind::VkLoad),
            "VkLoadError::InvalidParameters",
        ),
        code::VK_INVALID_POINT => (
            Verdict::Reject,
            Some(RejectKind::VkLoad),
            "VkLoadError::InvalidPoint",
        ),
        code::INVALID_INPUT => (
            Verdict::Reject,
            Some(RejectKind::InvalidInput),
            "VerifyError::InvalidInput",
        ),
        code::SUMCHECK_FAILED => (
            Verdict::Reject,
            Some(RejectKind::SumcheckFailed),
            "VerifyError::SumcheckFailed",
        ),
        code::SHPLONK_FAILED => (
            Verdict::Reject,
            Some(RejectKind::ShplonkFailed),
            "VerifyError::ShplonkFailed",
        ),
        code::UNSUPPORTED_FLAVOUR => (
            Verdict::Unsupported,
            None,
            "verifier has no entry point for the required flavour",
        ),
        _ => (
            Verdict::Reject,
            Some(RejectKind::Other),
            "unknown probe error code",
        ),
    }
}

/// Flavour argument passed to the probe: 0 = let the verifier decide, 1 = non-ZK, 2 = ZK.
pub fn flavour_arg(f: Option<ProofFlavour>) -> u32 {
    match f {
        None => 0,
        Some(ProofFlavour::UltraKeccak) => 1,
        Some(ProofFlavour::UltraKeccakZk) => 2,
    }
}

fn probe_wasm_path(verifier: VerifierId) -> PathBuf {
    if let Some(p) = std::env::var_os("ZKD_PROBE_WASM") {
        return PathBuf::from(p);
    }
    let name = format!("zkd-probe-{}.wasm", verifier.key().replace('_', "-"));
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join(&name)))
        .unwrap_or_else(|| PathBuf::from(name))
}

fn trap(why: impl std::fmt::Display) -> ! {
    eprintln!("zkd-adapter: trap: {why}");
    std::process::exit(TRAP_EXIT);
}

fn sha256_hex(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(b))
}

impl Adapter {
    fn info(&self) -> AdapterInfo {
        let wasm = std::fs::read(probe_wasm_path(self.verifier)).ok();
        AdapterInfo {
            protocol: PROTOCOL.to_string(),
            verifier: self.verifier,
            verifier_rev: self.verifier_rev.to_string(),
            soroban_sdk_major: self.soroban_sdk_major,
            flavours: self.flavours.to_vec(),
            probe_wasm_sha256: wasm.as_deref().map(sha256_hex),
        }
    }

    fn verify(&self, req: &VerifyRequest) -> VerifyResponse {
        if let Some(f) = req.require_flavour
            && !self.flavours.contains(&f)
        {
            return VerifyResponse {
                verdict: Verdict::Unsupported,
                reject_kind: None,
                detail: format!("{} does not claim flavour {f:?}", self.verifier.key()),
                cpu_instructions: None,
                memory_bytes: None,
            };
        }
        let decode = |name: &str, h: &str| {
            hex::decode(h).unwrap_or_else(|e| trap(format!("bad {name} hex: {e}")))
        };
        let vk = decode("vk", &req.vk_hex);
        let proof = decode("proof", &req.proof_hex);
        let pis = decode("public inputs", &req.public_inputs_hex);
        let wasm_path = probe_wasm_path(self.verifier);
        let wasm = std::fs::read(&wasm_path)
            .unwrap_or_else(|e| trap(format!("probe wasm {}: {e}", wasm_path.display())));

        let env = Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        let id = env.register(wasm.as_slice(), ());
        let args: SVec<Val> = SVec::from_array(
            &env,
            [
                Bytes::from_slice(&env, &vk).into_val(&env),
                Bytes::from_slice(&env, &proof).into_val(&env),
                Bytes::from_slice(&env, &pis).into_val(&env),
                flavour_arg(req.require_flavour).into_val(&env),
            ],
        );
        let mut budget = env.cost_estimate().budget();
        budget.reset_unlimited();
        let res = env.try_invoke_contract::<(), soroban_sdk::Error>(
            &id,
            &Symbol::new(&env, "verify"),
            args,
        );
        let cpu = budget.cpu_instruction_cost();
        let mem = budget.memory_bytes_cost();
        match res {
            Ok(Ok(())) => VerifyResponse {
                verdict: Verdict::Accept,
                reject_kind: None,
                detail: String::new(),
                cpu_instructions: Some(cpu),
                memory_bytes: Some(mem),
            },
            Ok(Err(e)) => trap(format!("unexpected return value conversion: {e:?}")),
            Err(Ok(err)) if err.is_type(soroban_sdk::xdr::ScErrorType::Contract) => {
                let (verdict, reject_kind, detail) = classify(err.get_code());
                VerifyResponse {
                    verdict,
                    reject_kind,
                    detail: detail.to_string(),
                    cpu_instructions: Some(cpu),
                    memory_bytes: Some(mem),
                }
            }
            Err(Ok(err)) => trap(format!(
                "host error {err:?} after {cpu} CPU instructions, {mem} memory bytes"
            )),
            Err(Err(e)) => trap(format!(
                "invoke error {e:?} after {cpu} CPU instructions, {mem} memory bytes"
            )),
        }
    }

    /// Entry point used by every adapter's `main`.
    pub fn main(&self) {
        let mut line = String::new();
        std::io::stdin()
            .read_to_string(&mut line)
            .unwrap_or_else(|e| trap(format!("read stdin: {e}")));
        let req: AdapterRequest = serde_json::from_str(line.trim())
            .unwrap_or_else(|e| trap(format!("adapter request JSON: {e}")));
        let resp = match req {
            AdapterRequest::Info => AdapterResponse::Info(self.info()),
            AdapterRequest::Verify(v) => AdapterResponse::Verify(self.verify(&v)),
        };
        println!(
            "{}",
            serde_json::to_string(&resp).unwrap_or_else(|e| trap(format!("serialise: {e}")))
        );
    }
}
