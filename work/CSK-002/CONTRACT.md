<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-002: zk-diff-harness moves in
Tier: B        Milestone: M2        Date: 2026-11-26
Approved by the user: not required (Tier B, ENGINEERING section 3)

## Goal
Copy zk-diff-harness into this kit unchanged in behaviour: its six crates join the root Cargo workspace, its three adapters stay separate workspaces, its pins, schemas, fixtures, reports, scripts, docs and drafts land at the paths in `MIGRATION.md`, and only the paths that must change are rewritten. Its tests pass here and its recorded reports are byte-identical. The source project at `../zk-diff-harness` is read-only and is not modified or deleted.

## Baseline (measured by the Lead, 2026-11-26, in `../zk-diff-harness`)
`cargo test --workspace --offline`: exit 0, **81 passed, 0 failed, 2 ignored** (cli 5 + notice 2, core 17, driver 20 + native 0/2 ignored, harness 23, report 5, verifiers 9). MILESTONES says 80; the measured baseline is 81 and is the number to match.

## Acceptance criteria
- [ ] `crates/zkd-{core,driver,verifiers,harness,report,cli}` copied from `../zk-diff-harness/crates/`; crate names `sik-zkd-*` unchanged; each crate keeps `edition = "2024"` (set per crate, since the root `[workspace.package]` has no edition) and keeps clippy `todo = "deny"` plus the harness lints (`unsafe_code = "forbid"`, `missing_docs = "warn"`) at crate level.
- [ ] Root `Cargo.toml`: the six crates in `members`; `sik-zkd-*` path entries in `[workspace.dependencies]`; the harness's `[profile.dev.package."*"] opt-level = 2` kept (its tests hash thousands of 16 KB proofs). Root `Cargo.lock` starts from the harness's lockfile so every dependency version is the same as in the source (`cargo` may add nothing new; any lockfile diff beyond the root package list must be explained).
- [ ] `adapters/{nethermind-main,nethermind-pr38,perch-zk,shared}` copied with their own `Cargo.toml`, `Cargo.lock`, `src/`, `probe/` (no `target/`); they stay out of the root workspace; `../../crates/zkd-core` path still resolves.
- [ ] `pins/*` → `pins/zk-diff-harness/`; `schemas/result-matrix.schema.json` → `schemas/zk-diff-harness/`; `fixtures/*` → `fixtures/zk-diff-harness/`; `reports/*` → `reports/zk-diff-harness/`; `scripts/*` → `scripts/zk-diff-harness/`; `drafts/*` → `drafts/zk-diff-harness/`; top-level `*.md` and `docs/*.md` → `docs/zk-diff-harness/` (not `docs/screenshots/`).
- [ ] Paths rewritten so they resolve from the new locations: every `include_str!` (pins, `scripts/zk-toolchain.sh`, schema); `CARGO_MANIFEST_DIR` joins (fixtures/toolchain-help, repo root); the `zkd run` default `--out` (`reports/zk-diff-harness/latest`); each script's repo-root line (`$(dirname ...)/../..`) and the paths it reads (`pins/zk-diff-harness/...`, `fixtures/zk-diff-harness/...`); user-facing hint strings that name a moved script (`scripts/zk-diff-harness/zk-toolchain.sh` etc.). Shared locations stay at the repo root: `.cache/oz-stellar-contracts`, `.cache/bb-crs`, `.toolchain/`, `target/adapters`, `third_party/`.
- [ ] `scripts/zk-diff-harness/check.sh` runs the harness checks from the repo root scoped to the harness (`-p sik-zkd-*`), plus `bash -n` on its scripts and `zkd pins check`.
- [ ] Root `scripts/check.sh` additionally runs `bash -n` on every `scripts/**/*.sh` and `cargo run -q -p sik-zkd-cli -- pins check`.
- [ ] `cargo test --workspace` at the root: 81 passed, 0 failed, 2 ignored. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean. `zkd pins check` prints agreement.
- [ ] `reports/zk-diff-harness/**`, `fixtures/zk-diff-harness/**`, `pins/zk-diff-harness/**`, `schemas/zk-diff-harness/**`, `drafts/zk-diff-harness/**` byte-identical to the source (sha256 manifest diff empty). Provenance files keep the script path that was true at capture time (do not rewrite paths inside recorded files).
- [ ] The `EVIDENCE_NOTICE` and `G_ZK_STATUS` constants in `crates/zkd-core/src/lib.rs` byte-identical to the source.

## Files in scope
- `crates/zkd-*/**` (new), `adapters/**` (new), `pins/zk-diff-harness/**`, `schemas/zk-diff-harness/**`, `fixtures/zk-diff-harness/**`, `reports/zk-diff-harness/**`, `scripts/zk-diff-harness/**`, `drafts/zk-diff-harness/**`, `docs/zk-diff-harness/**` (all new)
- `Cargo.toml`, `Cargo.lock` (new), `scripts/check.sh`
- Remove `.gitkeep` from directories that now hold files.

## Spec changes first
- None. No behaviour changes.

## Gates touched
- G-ZK: notice and status constants copied unchanged; no new user-facing wording.
- G-CRYPTO / C18: no crypto, verdict or mutation logic changes. Diff in `.rs` files is path strings only.
- G-SECRETS: copied files checked for keys (`grep` for env/key/secret files).
- G-LICENCE: no new dependency; lockfile versions equal to the source.

## Crypto rules covered
- None changed. C6/C7/C17 for the harness are M3.

## Evidence to collect
- `cargo test --workspace` at the root → 81 passed, 2 ignored, exit 0
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` → exit 0
- `cargo run -q -p sik-zkd-cli -- pins check` → exit 0, agreement line
- `bash scripts/check.sh` → exit 0 (adapter `cargo check --locked` included; if it cannot run offline, record why)
- `bash scripts/zk-diff-harness/check.sh` → exit 0
- sha256 manifest diff source vs target for recorded dirs → empty
- `git diff --stat` of `.rs` files vs source: path-string lines only
- Dependency versions: lockfile package list diff vs source → only root-package differences

## What these checks cannot catch
- A full matrix re-run (needs nargo/bb, the OZ checkout and built adapters). Byte-identical reports show the files moved, not that a re-run reproduces them; M3 re-runs.
- Whether every doc link resolves after the move (M6).
- That the adapters build to the same Wasm (`build-adapters.sh` full build is the weekly job).

## Out of scope
- `zk-diff-harness/web/` (merged in M14), doc link rewrites (M6), CI changes (M6), MIGRATION/MILESTONES status (the user sets done), any pin change (M3).
