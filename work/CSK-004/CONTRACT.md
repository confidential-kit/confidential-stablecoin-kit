<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-004: confidential-engine moves in
Tier: B        Milestone: M4        Date: 2026-12-01
Approved by the user: not required (Tier B, ENGINEERING section 3)

## Goal
Copy confidential-engine into this kit unchanged in behaviour, at the paths in `MIGRATION.md`. The source `../confidential-engine` is read-only: do not modify or delete anything there.

## Baseline (measured by the Lead, 2026-12-01, in `../confidential-engine`)
- `cargo test --workspace --offline`: exit 0, **45 passed, 0 failed** (bench 1, client 15, contract 9, crypto 17, testvectors 3).
- Recorded contract Wasm (file dated 2026-11-08, not rebuilt today): 45,992 B, sha256 `29da8c9a6e1bbc5e6099e2f0f59f8cedc9f9ad26798c2a2d790b0d822f40d816`; same as `data/testnet-run/latest.json`.
- A plain `cargo build --target wasm32v1-none` fails by design in soroban-sdk 29; use `stellar contract build` (25.2.0 is on this machine).

## Two parts
**Part 1 (Rust and files, no install).** This hand-off.
**Part 2 (`packages/engine-testnet`).** Needs `pnpm install`, which only the user can approve. Do NOT create `packages/engine-testnet` or any `package.json` under `packages/` in part 1.

## Acceptance criteria, part 1
- [ ] `crates/ce-{crypto,contract,client,testvectors,bench}` copied from `crates/sik-ce-*`; crate names `sik-ce-*` unchanged; each keeps edition 2021 and its source lint levels (including `todo = "allow"`, `unwrap_used`, `expect_used`, `panic = "allow"`, `unsafe_code`, `missing_docs`), stated at crate level where the root differs.
- [ ] Root `Cargo.toml`: five members, path and third-party workspace dependencies at the source's exact versions, the source's `[profile.dev.package.ark-*|sha2] opt-level = 3`. Host `release` stays as it is; the Wasm settings stay in `release-wasm`; add `release-with-logs` (inherits `release-wasm`, `debug-assertions = true`).
- [ ] Root `Cargo.lock`: every package the engine used resolves to the version in the engine's lockfile; harness versions unchanged. Resolve with `--offline`. Report any package where this is not possible, do not silently upgrade.
- [ ] Moves: `data/*` → `fixtures/confidential-engine/`; `vectors/*` → `vectors/confidential-engine/`; `schemas/*` → `schemas/confidential-engine/`; `tools/*` → `reference/confidential-engine/`; `scripts/*` → `scripts/confidential-engine/`; `adr/*` → `docs/confidential-engine/adr/`; top-level `*.md` → `docs/confidential-engine/`. Not copied: `target/`, `web/`, `testnet/` (part 2), `docs/screenshots/`, `node_modules/`.
- [ ] Only path strings change in `.rs`, `.py`, `.sh` files so they resolve from the new locations.
- [ ] `fixtures/`, `vectors/`, `schemas/`, `docs/` copies byte-identical to the source (sha256 manifest diff empty). Do not rewrite paths inside recorded files.
- [ ] `scripts/confidential-engine/{lint,test,build-wasm,check-todos,check-claims}.sh` run from the repo root, scoped to `-p sik-ce-*` and the engine's own folders. `check-claims.sh` word and qualifier lists unchanged. `build-wasm.sh` uses `stellar contract build --package sik-ce-contract --profile release-wasm` with no plain-cargo fallback that cannot succeed.
- [ ] Root `scripts/check.sh` also runs the engine's todo check, claims check, vector regeneration diff and schema check.
- [ ] `cargo test --workspace`: engine 45 passed, harness 81 passed 2 ignored, 0 failed. fmt and clippy `-D warnings` clean.
- [ ] Contract builds with `release-wasm` to 45,992 B. Report the sha256; if it differs from the recorded one, say so and explain, do not adjust anything to force it.
- [ ] The engine's G-ZK sentence and DEMO-ONLY metadata byte-identical.
- [ ] `MIGRATION.md` engine rows updated (rows not done stay `planned`).

## Acceptance criteria, part 2 (user approved `pnpm install` on 2026-12-01)
- [ ] `packages/engine-testnet` (`@sik/engine-testnet`) holds the source `testnet/` files (`run.ts`, `package.json`, `tsconfig.json`), same dependency versions (`@stellar/stellar-sdk` 17.4.0, TypeScript 7.0.2, `@types/node` 24.19.2). Only path strings change in `run.ts`: repo root is two levels up, the Wasm path is `target/wasm32v1-none/release-wasm/sik_ce_contract.wasm`, recorded runs go to `fixtures/confidential-engine/testnet-run/`, and the provenance `script` string names the new path. No logic change.
- [ ] Root `pnpm-lock.yaml` created by one `pnpm install` at the repo root (network allowed for this command only). Resolved versions of the engine's dependencies equal the source `testnet/pnpm-lock.yaml`; list any that differ.
- [ ] Root `tsconfig.json` covers `packages/engine-testnet/*.ts`; `pnpm check` (typecheck plus tests) exits 0 with no test files being an acceptable pass (state which).
- [ ] `scripts/check.sh` still exits 0. `node_modules/` stays ignored.
- [ ] `MIGRATION.md` `testnet/` row set to `done (M4)`.
- [ ] No testnet run, no key generation, no network call other than the install.

## Files in scope
`packages/engine-testnet/**`, `pnpm-lock.yaml`, `tsconfig.json`, `package.json` (only if `pnpm check` needs it), `MIGRATION.md`, and for part 1: `crates/ce-*/**`, `fixtures|vectors|schemas|reference|scripts|docs/confidential-engine/**` (new), `Cargo.toml`, `Cargo.lock`, `scripts/check.sh`, `MIGRATION.md`, `.gitkeep` removals in folders that now hold files.

## Spec changes first
None. No behaviour changes.

## Gates touched
- G-ZK: wording copied unchanged. G-CRYPTO: no crypto logic changes; `.rs` diff is paths only. G-SECRETS: scan copied files. G-LICENCE: no new dependency; versions equal to source.

## Crypto rules covered
None changed.

## What these checks cannot catch
- Moving code says nothing about whether the engine's proofs are sound; C1-C8 work is M12.
- No testnet run in this part; the recorded run is copied, not repeated.
- `stellar contract build` is not part of `scripts/check.sh`.

## Out of scope
Any behaviour change, `web/` (M14), new tests, dependency upgrades, installs.
