<!-- SPDX-License-Identifier: Apache-2.0 -->
# ADR-CE-0001: soroban-sdk 29.0.1 for the contract and the bench

Status: accepted (project-local). Date: 2026-11-08. Ticket: CE-003.

## Context

The stage-1 verifier needs `Bn254::g1_msm` and the `Bn254Fr` host operations (CAP-80). They first appear in soroban-sdk 26.0.0 and are absent in 25.3.2, which `docs/CONVENTIONS.md` pins for contract projects [P: SDK sources in the local cargo registry, read 2026-10-31]. SDK 25 and 29 cannot share a lockfile (`soroban-wasmi` link conflict), so the scaffold kept the bench as a separate workspace. Mainnet runs protocol 29 (cost-parameter capture 2026-10-31); testnet runs protocol 30 [P: `getVersionInfo`/`getNetwork` from the testnet RPC, 2026-11-08].

## Decision

Pin `soroban-sdk = "=29.0.1"` in the workspace. Make `sik-ce-bench` a normal member again. Build the Wasm with `cargo build --target wasm32v1-none --release` (the CLI 25.2.0 `stellar contract build` wrapper is optional).

## Consequences

* The contract builds against protocol-29 host functions, which protocol-30 testnet accepts. The testnet run (`data/testnet-run/`) is the evidence that deployment works.
* This deviates from the kit CONVENTIONS pin (25.x). A cross-project request is recorded in TASKS.md; `docs/` is not edited here.
* Upgrading to SDK 30 is a later, separate decision after protocol 30 reaches mainnet.
