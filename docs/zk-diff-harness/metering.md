# Metering decision (ZKD-008 spike)

<!-- SPDX-License-Identifier: Apache-2.0 -->

Date: 2026-11-08. Status: decided, in use.

## Question
Which Soroban test API gives the CPU instructions and memory charged to one verification, comparable across three verifiers that link three `soroban-sdk` majors (28, 26, 27)?

## Decision
Run each verifier **as Wasm**, not as native Rust. Calling the verifier crate natively in a test `Env` meters only host functions (BN254, Keccak), not the field arithmetic and control flow that a contract pays for in Wasm instructions, so native numbers would understate cost and differ in kind from on-chain numbers.

Per adapter (`adapters/<id>/`):
1. `probe/` is a `no_std` contract with one function, `verify(vk, proof, public_inputs, flavour) -> Result<(), ProbeError>`, that only dispatches to the pinned verifier and maps its error enum. It is built with `stellar contract build --profile probe` (opt-level z, LTO, panic abort, overflow checks on: the profile the verifier repos use for their own contracts). PR #38 and Perch need soroban-sdk's `alloc` feature for a global allocator, as PR #38's own contract enables it.
2. The host binary (`soroban-sdk` with `testutils`, same lockfile, so the same verifier commit) registers the Wasm in `Env::new_with_config(EnvTestConfig { capture_snapshot_at_drop: false })`, calls `env.cost_estimate().budget().reset_unlimited()`, invokes `verify` once with `try_invoke_contract`, then reads `cpu_instruction_cost()` and `memory_bytes_cost()`.

What the figure covers: one contract invocation, including VM instantiation of the probe Wasm, VK parsing and validation, and verification. It excludes contract upload/registration. It is the test host's cost model (the same model validators use) evaluated on this machine; it is not a network measurement and not a fee.

## First measurement [P, 2026-11-08]
`nethermind_main` (soroban-sdk 28.0.0), `register`, valid non-ZK proof: **79,561,605 CPU instructions, 3,747,234 memory bytes**, accept. The same adapter on the ZK proof: reject (`InvalidInput`) after 845,330 instructions. Nethermind publishes "about 80M" for the non-ZK verifier [S: Nethermind blog 2026-08-04], consistent with this run; different circuits are not expected to match exactly.

## Traps
A trap (panic, `unreachable`, arithmetic overflow, budget exhaustion) inside the Wasm is caught by the host and surfaced by `try_invoke_contract` as a non-contract error. The adapter then writes the reason to stderr and exits with status 70; the harness host records `crash` (SPEC 3.2: adapters never self-report a crash). With the budget set to unlimited, cost overruns are not traps; the report compares every figure with the 400,000,000-instruction and 41,943,040-byte transaction limits instead.

## Open
- Network limits are validator-configured; re-read them (`stellar network settings`) before quoting the comparison.
- Allocator choice (soroban-sdk's bump allocator via `alloc`) affects memory figures; it matches how PR #38 builds its contract. Perch's own deployment setup was not re-checked [U].
