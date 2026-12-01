# Evidence: CSK-002 (zk-diff-harness moves in; Tier B, milestone M2)
Tree hash: HEAD `e9be053cfad2cb80e2d393780c32fa4134dba687` + working tree (30 `git status --porcelain` entries: 7 `.gitkeep` deletions, modified `Cargo.toml`, `MILESTONES.md`, `scripts/check.sh`, the rest untracked). sha256 over the 128 existing files from `git ls-files -co --exclude-standard` (sorted, excluding `work/CSK-002/logs/`), hashed with `sha256sum`, then sha256 of that listing: `ec26ecef89a3a4b8f3e2a0029bd7606823b2975e24e1f7a7fadc87b0b291daf2` (listing in `work/CSK-002/logs/verify-tree.sha256`, file names in `verify-tree-files.txt`).
Last edit: 2026-11-26 17:21:22 +01:00 (newest mtime among non-log tracked/untracked files: `Cargo.toml`, a comment-only change to the adapter soroban-sdk version comment plus the workspace edits; the next newest is `crates/zkd-driver/src/commands.rs` at 14:04:16). Last edit recomputed at 17:24:59: unchanged.
Verifier run: 2026-11-26 17:21:45 to 17:25 +01:00. Every run below starts after the last edit.

| # | Command (all run with `set -o pipefail`) | Exit | Start (+01:00) | Log |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | 0 | 17:21:45 | work/CSK-002/logs/verify-fmt.log (empty) |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 17:21:48 | work/CSK-002/logs/verify-clippy.log |
| 3 | `cargo test --workspace` | 0 | 17:22:23 | work/CSK-002/logs/verify-test.log |
| 4 | `cargo run -q -p sik-zkd-cli -- pins check` | 0 | 17:22:55 | work/CSK-002/logs/verify-pins.log |
| 5 | `bash scripts/zk-diff-harness/check.sh` | 0 | 17:22:56 | work/CSK-002/logs/verify-harness.log |
| 6 | `bash scripts/check.sh` (bash -n of all scripts, Rust fmt/clippy/test/pins, `cargo check --locked` in the 3 adapters) | 0 | 17:23:36 | work/CSK-002/logs/verify-check.log |
| 7 | sha256 manifest diff by relative path, source vs target: reports, fixtures, pins, schemas, drafts, adapters (excluding `target/`) | 0 (all 6 diffs empty) | 17:23:52 | work/CSK-002/logs/verify-man-<dir>.{src,dst,diff} |
| 8 | `cmp` of `../zk-diff-harness/Cargo.lock` and each adapter `Cargo.lock` against the target (run twice, 17:24:07 and after check.sh finished) | 0 (4 of 4 identical, both times) | 17:24:07 | work/CSK-002/logs/verify-lock.log |
| 9 | `cmp` of `crates/zkd-core/src/lib.rs` against source (EVIDENCE_NOTICE, G_ZK_STATUS) | 0 (identical) | 17:24:07 | printed in the report; re-run after check.sh also identical (no separate log) |
| 10 | Secrets scan of newly copied dirs: file names `.env*`, `*.key`, `*.pem`, `*secret*`; content `S[A-Z2-7]{55}` and `-----BEGIN ... PRIVATE KEY-----` | 0 (no matches; grep rc=1 on both patterns; 97 files scanned) | 17:24:31 | work/CSK-002/logs/verify-secrets.log |
| 11 | `diff -ru --exclude=target ../zk-diff-harness/crates crates` (the `.rs` diff for the contract) | 1 (differences exist, classified below) | 17:24 | work/CSK-002/logs/verify-crates.diff |
| 12 | `diff -ru ../zk-diff-harness/scripts scripts/zk-diff-harness` | 1 (differences, classified below) | 17:24 | work/CSK-002/logs/verify-scripts.diff |

The implementer's logs (`check.log`, `clippy.log`, `fmt.log`, `harness-check.log`, `lock.diff`, `manifest.diff`, `pins-check.log`, `rs.diff`, `test.log`) were left untouched and are not used as evidence here.

## Results quoted from the logs
- Test count (`verify-test.log`), per binary: zkd unit 5 passed; notice 2 passed; sik_zkd_core 17 passed; sik_zkd_driver 20 passed; native 0 passed, 2 ignored; sik_zkd_harness 23 passed; sik_zkd_report 5 passed; sik_zkd_verifiers 9 passed; five doc-test binaries 0. Total 81 passed, 0 failed, 2 ignored, which matches the contract baseline.
- `pins check`: `pins: adapters agree with pins/zk-diff-harness/verifiers.json`. The `zkd` banner also printed `G-ZK: CLOSED (OZ verifier is non-ZK; no ZK verifier merged upstream)`.
- `scripts/check.sh` ended `== all checks passed`. The three adapters each printed `cargo check only` and finished (1.0 to 4.1 s; caches were warm, so this was not a cold build). The TypeScript part was skipped (no packages).
- Manifests (files compared): reports 6, fixtures 10, pins 3, schemas 1, drafts 4, adapters 16. All diffs empty. `docs/zk-diff-harness/` top-level `*.md` plus `metering.md` and `witness-source.md`: all 17 byte-identical to source (extra check, no log).
- Root `Cargo.lock` and all three adapter lockfiles are byte-identical to the source's, so the package list diff vs source is empty (the root package list is the same six crates). `cargo` added nothing, and the lockfiles were still identical after the cargo runs.
- `.rs` and manifest diff vs source (`verify-crates.diff`; 21 files differ, all under `crates/`): every changed `.rs` line is a path string or doc comment naming a moved path (`pins/` -> `pins/zk-diff-harness/`, `schemas/`, `scripts/` -> `scripts/zk-diff-harness/`, `fixtures/` -> `fixtures/zk-diff-harness/`, `reports/latest` -> `reports/zk-diff-harness/latest`). One further change is a rustfmt line wrap of the `CARGO_MANIFEST_DIR` `.join(...)`. A filter for changed lines that are none of these returned only the removed halves of those same path edits. Each crate `Cargo.toml` swaps `edition.workspace = true` and `[lints] workspace = true` for `edition = "2024"`, `[lints.rust] unsafe_code = "forbid"`, `missing_docs = "warn"` and `[lints.clippy] todo = "deny"`, as the contract requires. The trailing comment on the source's workspace `todo = "deny"` line was not carried over; this has no effect on behaviour. `zkd-harness` has no `.rs` diff. `crates/zkd-core/src/lib.rs` has no diff at all.
- Scripts diff (`verify-scripts.diff`): six scripts changed, 167 diff lines. They are path rewrites (`pins/`, `fixtures/`, `scripts/` prefixes), the repo-root line `/..` -> `/../..`, and the rewritten `check.sh`, which is now scoped to `-p sik-zkd-*`. `capture-toolchain-help.sh` also changes the `"script"` string it writes into future provenance output. The recorded files under `fixtures/` and `reports/` are unchanged (byte-identical, row 7).
- Root `scripts/check.sh` is the version in the working tree (`git status` shows it modified); it runs `bash -n` on `scripts/*.sh scripts/*/*.sh` and `zkd pins check`, as the contract asks.

## Red run (before implementation)
Not applicable. No `tests.lock` exists for CSK-002 (Tier B, no red phase), so `sha256sum -c work/CSK-002/tests.lock` was not run. The tests moved with the code and the baseline of 81 passed, 0 failed, 2 ignored was measured by the Lead in the source project.

## Hand-off claims
No Implementer hand-off text was given to the Verifier in this task. Only the contract's acceptance criteria were checked, and each has a run above. Items with no run (not claimed as verified): see below.

## Not run, and why
- Full matrix re-run (`zkd run` with nargo/bb, the OZ checkout and built adapters): needs tools and checkouts not present here; planned for M3. The recorded reports are byte-identical to the source only.
- Adapter Wasm build (`build-adapters.sh` full build): the weekly job. Only `cargo check --locked` ran.
- Doc link check after the move: M6.
- `web/` (not moved; M14).
- Per-file reading of the contract's "Shared locations stay at the repo root" (`.cache/oz-stellar-contracts`, `.cache/bb-crs`, `.toolchain/`, `target/adapters`, `third_party/`): not exercised, because the fetch/build scripts need the network or toolchains. Only the diff of path lines in `verify-scripts.diff` was read.
- `sha256sum -c tests.lock`: no lock for this ticket.
- Offline mode: the runs were not forced offline (`--offline`), so I cannot say whether the adapter `cargo check --locked` would pass without network; the caches were warm and it passed.
- No testnet run; none is in the contract.

## What a green result here does not establish
- A full matrix re-run (needs nargo/bb, the OZ checkout and built adapters). Byte-identical reports show the files moved, not that a re-run reproduces them; M3 re-runs.
- Whether every doc link resolves after the move (M6).
- That the adapters build to the same Wasm (`build-adapters.sh` full build is the weekly job).
- Also: the 81 tests are the harness's own unit and fake-verifier tests; the 2 ignored tests need nargo/bb and did not run. A green run says nothing about whether any verifier is sound, and the G-ZK status stays CLOSED.
