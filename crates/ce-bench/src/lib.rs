// SPDX-License-Identifier: Apache-2.0
//! Spike harness for CE-001 (and CE-002/CE-010 follow-ups). DEMO-ONLY.
//!
//! What this measures: CPU instructions and memory charged by the Soroban *host's built-in
//! cost model* (the cost parameters baked into the soroban-env-host version that
//! `soroban-sdk` pulls in), for BN254 host functions called directly from Rust tests.
//!
//! What it does NOT measure:
//! * Guest (Wasm) instruction costs: calls are native, not Wasm. Use CE-002 on testnet.
//! * Mainnet's live cost parameters: those are network settings and can differ from the host
//!   defaults. `fixtures/confidential-engine/mainnet-cost-params-2026-10-31.json` holds the live ones; the cost model
//!   script compares them.
//! * Storage, footprint, auth, event or fee costs.
//!
//! Treat every number as `[V-local]` until reproduced by CE-002.

use soroban_sdk::{
    crypto::bn254::{Bn254Fr, Bn254G1Affine},
    Bytes, BytesN, Env, Vec, U256,
};

/// One measurement.
#[derive(Debug, Clone)]
pub struct Sample {
    /// Operation name.
    pub op: &'static str,
    /// Size parameter (points in an MSM, bytes hashed, ...).
    pub n: u32,
    /// CPU instructions charged by the local host cost model.
    pub cpu: u64,
    /// Memory bytes charged.
    pub mem: u64,
}

fn generator(env: &Env) -> Bn254G1Affine {
    // BN254 G1 generator (1, 2), CAP-74 encoding: be(X) || be(Y).
    let mut b = [0u8; 64];
    b[31] = 1;
    b[63] = 2;
    Bn254G1Affine::from_bytes(BytesN::from_array(env, &b))
}

fn fr(env: &Env, k: u32) -> Bn254Fr {
    Bn254Fr::from_u256(U256::from_u32(env, k))
}

fn begin(env: &Env) {
    let mut b = env.cost_estimate().budget();
    b.reset_unlimited();
    b.reset_tracker();
}

fn end(env: &Env, op: &'static str, n: u32) -> Sample {
    let b = env.cost_estimate().budget();
    Sample {
        op,
        n,
        cpu: b.cpu_instruction_cost(),
        mem: b.memory_bytes_cost(),
    }
}

/// `n` distinct points `k*G` for k in 1..=n, built outside the measured region.
fn points(env: &Env, n: u32) -> Vec<Bn254G1Affine> {
    let g = generator(env);
    let mut v = Vec::new(env);
    for k in 1..=n {
        v.push_back(env.crypto().bn254().g1_mul(&g, &fr(env, k)));
    }
    v
}

/// Measure `bn254().g1_msm` with `n` points and small distinct scalars.
pub fn measure_g1_msm(n: u32) -> Sample {
    let env = Env::default();
    let pts = points(&env, n);
    let mut sc = Vec::new(&env);
    for k in 1..=n {
        sc.push_back(fr(&env, 1000 + k));
    }
    begin(&env);
    let _ = env.crypto().bn254().g1_msm(pts, sc);
    end(&env, "bn254_g1_msm", n)
}

/// Measure a single `g1_mul`.
pub fn measure_g1_mul() -> Sample {
    let env = Env::default();
    let g = generator(&env);
    let k = fr(&env, 123_456_789);
    begin(&env);
    let _ = env.crypto().bn254().g1_mul(&g, &k);
    end(&env, "bn254_g1_mul", 1)
}

/// Measure a single `g1_add` of two distinct points.
pub fn measure_g1_add() -> Sample {
    let env = Env::default();
    let pts = points(&env, 2);
    let (a, b) = (
        pts.get(0).unwrap_or_else(|| generator(&env)),
        pts.get(1).unwrap_or_else(|| generator(&env)),
    );
    begin(&env);
    let _ = env.crypto().bn254().g1_add(&a, &b);
    end(&env, "bn254_g1_add", 1)
}

/// Measure a single Fr multiplication.
pub fn measure_fr_mul() -> Sample {
    let env = Env::default();
    let (a, b) = (fr(&env, 7), fr(&env, 11));
    begin(&env);
    let _ = env.crypto().bn254().fr_mul(&a, &b);
    end(&env, "bn254_fr_mul", 1)
}

/// Measure SHA-256 over `n` bytes (transcript hashing).
pub fn measure_sha256(n: u32) -> Sample {
    let env = Env::default();
    let data = Bytes::from_slice(&env, &std::vec![7u8; n as usize]);
    begin(&env);
    let _ = env.crypto().sha256(&data);
    end(&env, "sha256", n)
}

/// The default sweep run by the binary.
pub fn default_sweep() -> std::vec::Vec<Sample> {
    let mut out = std::vec![measure_g1_add(), measure_g1_mul(), measure_fr_mul()];
    for n in [1, 2, 8, 32, 64, 128, 256] {
        out.push(measure_g1_msm(n));
    }
    for n in [64, 512, 2048] {
        out.push(measure_sha256(n));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harness_runs_and_msm_grows_with_n() {
        let a = measure_g1_msm(2);
        let b = measure_g1_msm(32);
        assert!(a.cpu > 0 && b.cpu > a.cpu, "{a:?} {b:?}");
    }
}
