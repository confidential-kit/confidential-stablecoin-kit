<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-004 part 1

Tree hash: `5cac9c27a177ffd2371f282ba1a0eb1d7351935f6f9cd55770cc1f06041fc4bf` (sha256 of the sha256 manifest of every tracked or untracked, not ignored file, excluding `work/CSK-004/`; script `logs/v-treehash.sh`, 202 files)
Git: HEAD `cbebb6718b09c6ef3c666bb11521a147c651bd95`, nothing committed; part 1 is modified and untracked files.
Last edit: 2026-12-01 16:53:33 (`MIGRATION.md`). The two files under `vectors/confidential-engine/` have later times only because `check.sh` and `test.sh` rewrite them with the same content.
Verifier run: 2026-12-01 18:34 to 18:55, then state re-checked 19:50 to 19:51 (all times +01:00). The run was interrupted by an API error; the manifest taken before the earliest run and the one taken at 19:50 are identical, so the earlier runs are reused.

Verdict: every command run exited 0. One acceptance criterion is not met as written ("harness versions unchanged", finding F1). The ticket is not marked done; part 2 is not started.

## Runs

All runs offline (`CARGO_NET_OFFLINE=true`, `RUSTUP_AUTO_INSTALL=0`), with `set -o pipefail`, no installs. rustc 1.97.1, stellar CLI 25.2.0. Logs are under `work/CSK-004/logs/`.

| # | Command | Exit | Start | Log |
|---|---|---|---|---|
| 1 | `bash scripts/check.sh` | 0 | 18:34:55 | `v-check.log` |
| 2 | `scripts/confidential-engine/lint.sh` | 0 | 18:35:27 | `v-ce-lint.log` |
| 3 | `scripts/confidential-engine/test.sh` | 0 | 18:35:35 | `v-ce-test.log` |
| 4 | `scripts/confidential-engine/build-wasm.sh` (incremental) | 0 | 18:35:52 | `v-build-wasm.log`, `v-wasm-sha.log` |
| 5 | `stellar contract build --package sik-ce-contract` in a scratch copy of the source | 0 | 18:36:11 | `v-wasm-source-copy.log` |
| 6 | Wasm variants V1 to V4, scratch copies, each with its own clean target (`v-wasm-variants.sh`) | 0 | 18:41:20 | `v-wasm-variants.log`, `v-V*.build.log` |
| 7 | Lockfile comparison (`v-lockcmp.py`) | 0 | 18:39 | `v-lockcmp.log`, `v-cryptocommon.log` |
| 8 | Byte-identity manifests (`v-manifests.sh`) | 0 | 18:39 | `v-manifests.log` |
| 9 | Code, script and manifest diffs (`v-codediff.sh`) | 0 | 18:39 | `v-codediff.log` |
| 10 | Secret patterns, gate wording, metadata (`v-secrets-gzk.sh`) | 0 | 18:39 | `v-secrets-gzk.log` |
| 11 | Recorded Wasm vs kit Wasm, by section (`v-wasmcmp.py`) | 0 | 18:40 | `v-wasmcmp-recorded-vs-kit.log` |
| 12 | Test counts from logs 1 and 3 (`v-counts.py`) | 0 | 18:41 | `v-counts.log` |
| 13 | `cargo metadata --offline --locked`; checker scope counts | 0 | 18:41 | `v-misc.log` |
| 14 | `cargo tree` feature comparison, source copy vs kit | 0 | 18:45 | `v-features.log` |
| 15 | Final state: manifest, git, config files, source untouched | 0 | 19:50 | `v-tree-after.manifest`, `v-final-state.log`, `v-extra.log` |

`sha256sum -c work/CSK-004/tests.lock`: not run, there is no lock (Tier B).

## Results

### check.sh, lint.sh, test.sh
- `check.sh` ended with "all checks passed": fmt check, clippy `--workspace --all-targets -D warnings`, `cargo test --workspace`, harness pins check, engine ticket-id check, claims check, vector regeneration diff, vector schema check, and `cargo check --locked` in the three adapters. TypeScript was skipped (no packages).
- `lint.sh`: "check-todos: ok", "check-claims: ok", "vector schema: ok".
- `test.sh`: engine 45 passed, 0 failed; "test: ok".
- The claims check had 19 documents and 38 code and manifest files in scope.

### Test counts (`cargo test --workspace`, 0 failed, 0 filtered out)

| Crate | Passed | Ignored | Source baseline in CONTRACT |
|---|---|---|---|
| sik-ce-bench | 1 | 0 | 1 |
| sik-ce-client | 15 | 0 | 15 |
| sik-ce-contract | 9 | 0 | 9 |
| sik-ce-crypto | 17 | 0 | 17 |
| sik-ce-testvectors | 3 | 0 | 3 |
| **Engine** | **45** | 0 | 45 |
| sik-zkd-cli | 7 | 0 | |
| sik-zkd-core | 17 | 0 | |
| sik-zkd-driver | 20 | 2 (need NARGO/BB and the OZ checkout) | |
| sik-zkd-harness | 23 | 0 | |
| sik-zkd-report | 5 | 0 | |
| sik-zkd-verifiers | 9 | 0 | |
| **Harness** | **81** | **2** | |

Source and kit both contain 45 `#[test]` attributes; the kit engine crates have no `#[ignore]`.

### Lockfile (finding F1, confirmed)
- Packages: kit 239, engine 219, harness at HEAD 47.
- Engine: every name and version is in the kit lock; sources, checksums and dependency edges are identical.
- Harness: **two versions moved**: `crypto-common` 0.1.7 to 0.1.6 (down) and `generic-array` 0.14.7 to 0.14.9 (up). Sources and checksums of all other harness packages are identical.
- Three harness packages have different dependency edges: `block-buffer` (now generic-array 0.14.9), `digest` (now crypto-common 0.1.6, plus `const-oid` and `subtle`), `hex` (plus `serde`). So harness crates are built from a somewhat different set than before, not only two other versions.
- `crypto-common` 0.1.7 declares `generic-array = "=0.14.7"`; 0.1.6 declares `0.14.4`. Both new versions are compiled in the contract Wasm build.
- The harness tests passed on this lock (81 passed, 2 ignored).
- REVIEW-spec records the Lead's acceptance. The user has not accepted it as far as this record shows; it is for sign-off.

### Byte identity
- Identical, source vs kit: `data` to `fixtures` (4 files), `vectors` (2), `schemas` (1), `adr` (2), top-level `*.md` (19).
- `tools` to `reference` differs (2 files), only in path strings.
- `docs/confidential-engine/` holds only the top-level documents and `adr/`. No `packages/engine-testnet`, no `package.json` under `packages/`.
- Crate file lists are the same (`test_snapshots/` excluded). 5 of 33 `.rs` files changed: path strings, plus rustfmt re-wrapping two statements in `ce-testvectors/src/lib.rs` made longer by the new paths.
- Script changes beyond path strings: `lint.sh` and `test.sh` select `-p sik-ce-*` instead of the workspace; `test.sh` uses a `mktemp` folder and puts the recorded provenance file back; `build-wasm.sh` takes `--profile release-wasm` and drops the plain-cargo fallback.
- `edition.workspace = true` became `edition = "2021"` and three crates now state the lint levels themselves. The claims word and qualifier lists are identical.
- Root config files: `clippy.toml` differs only in a comment; `rust-toolchain.toml` lacks a comment line; `rustfmt.toml` lacks the source's `edition = "2021"` line (`cargo fmt` takes the edition from each crate; direct `rustfmt` use was not checked).

### Gate wording and secrets
- The 8 source lines carrying the engine's G-ZK wording in code and manifests are identical in the kit. `[package.metadata.sik]`, name, description and keywords are identical for all five crates.
- 79 files scanned: no Stellar secret seed pattern, no PEM key block, no key-like file name.

### Contract Wasm

| Build | Folders | Profile | Bytes | sha256 |
|---|---|---|---|---|
| Recorded file in the source (2026-11-08) | `sik-ce-*` | `release` | 45,992 | `29da8c9a…40d816` |
| Scratch copy of source, unchanged | `sik-ce-*` | `release` | 45,992 | `29da8c9a…40d816` |
| V1: source copy, folders renamed | `ce-*` | `release` | 45,992 | `5748977e…fa4c72` |
| V2: source copy, profile added | `sik-ce-*` | `release-wasm` | 45,992 | `29da8c9a…40d816` |
| V3: source copy, both changes | `ce-*` | `release-wasm` | 45,992 | `5748977e…fa4c72` |
| V4: clean copy of the kit | `ce-*` | `release-wasm` | 45,992 | `5748977e…fa4c72` |
| Kit in place (`build-wasm.sh`) | `ce-*` | `release-wasm` | 45,992 | `5748977e…fa4c72` |

Full values:
- recorded: `29da8c9a6e1bbc5e6099e2f0f59f8cedc9f9ad26798c2a2d790b0d822f40d816`
- kit: `5748977e0bc6626a71db8fc01bf54e3c3ebb320bf09e1fc2f717c77946fa4c72`

Shown:
- The recorded hash reproduces today from the source, offline, at a different location on disk.
- Renaming the five crate folders from `sik-ce-*` to `ce-*` (with the matching `Cargo.toml` paths) in an otherwise unchanged source copy gives exactly the kit's hash. That rename accounts for the whole difference.
- Adding a `release-wasm` profile that inherits `release` unchanged does not change the hash.
- A clean build of a kit copy gives the same hash as the incremental build.
- Recorded vs kit: import, export, data, table, memory, global and all contract metadata and spec sections are identical. Type, function and code sections differ. 123 of 133 function bodies are byte-identical and the multiset of body sizes is equal.

Not shown: why a folder name changes the output (likely cargo's per-package metadata hash, not tested); which single folder is responsible; that the two builds behave the same (no Wasm-level test or deployment was run).

Consequence: the copied `testnet-run/*.json` and `DEPLOY.md` cite `29da8c9a…`. A build from the kit does not reproduce that hash, so the recorded testnet run is evidence about the source build, not about the kit's Wasm. Nothing was adjusted to force a match.

The scratch builds ran under the session scratchpad. Nothing was built inside `../confidential-engine`; no file there (including `target/`; `node_modules` was not checked) is newer than 18:34, and the recorded Wasm still has its hash. The scratch lockfiles stayed identical to the source's.

## Acceptance criteria, part 1

| Criterion | Result |
|---|---|
| Five crates copied, names, edition, lint levels | met |
| Root `Cargo.toml` members, versions, profiles | met; `default-features = false` on `serde` and `sha2` not carried over (F2) |
| Lock: engine versions kept; harness versions unchanged | engine met; **harness not met for 2 packages** (F1, reported not silent) |
| Moves and not-copied list | met |
| Only path strings change in `.rs`, `.py`, `.sh` | met with the exceptions listed under "Byte identity" |
| Byte-identical copies | met |
| Five engine scripts run from root, scoped | `lint`, `test`, `build-wasm` run directly; `check-todos`, `check-claims` run inside `check.sh` and `lint.sh` |
| `check.sh` runs the four engine checks | met |
| Tests 45 and 81+2; fmt and clippy clean | met |
| Wasm 45,992 B; hash reported and explained | met; hash differs, explained above |
| G-ZK sentence and DEMO-ONLY metadata identical | met |
| `MIGRATION.md` engine rows | met (6 rows `done (M4)`; `testnet/` and `web/` stay `planned`) |

## Other findings
- F2 confirmed: the contract Wasm dependency and feature tree is identical (83 lines); `-p sik-ce-client` alone gains `std`/`default` features on `crypto-common`, `digest`, `serde`, `sha2`.
- F5 confirmed: five snapshot files under `../confidential-engine/crates/sik-ce-contract/test_snapshots/` are dated 2026-12-01 16:39, so the source was written to during the Lead's baseline run, against the contract's read-only rule. The Verifier did not change them.
- F4 (checks that could pass on a renamed or unreadable folder) was not re-tested.
- `MIGRATION.md` still shows the harness (M2) rows as `planned`. Outside this ticket.
- `work/CSK-003/CONTRACT.md` is also untracked in this tree; it is not part of this ticket.

## Claims check
No Implementer hand-off text was given to the Verifier, so claims in it could not be compared. Compared instead:
- Implementer logs: exit codes 0, Wasm 45,992 B and `5748977e…`, empty lock difference for the engine and two harness packages: all match the runs above.
- Implementer `wasm-compare.log`: identical imports and equal body-size multiset are consistent with run 11; its type-multiset and signature-order statements were not re-checked.
- REVIEW-spec "all other harness entries match": true for versions and checksums; three dependency edge lists differ (see Lockfile).

## Red run (before implementation)
None. Tier B move: no new tests, no `tests.lock`.

## Not run, and why
- `sha256sum -c tests.lock`: no lock (Tier B).
- Contract "Evidence to collect": CONTRACT.md has no such section; the acceptance criteria and the Lead's instructions were used.
- Testnet run: not part of part 1; the recorded run is copied, not repeated.
- `packages/engine-testnet`, TypeScript, `pnpm`: part 2, needs the user's approval to install.
- Tests, clippy and adapter checks from a clean target: they reused the existing `target/`. Only the Wasm was rebuilt clean.
- The two ignored harness tests: need NARGO/BB and the OZ checkout.
- Adapter full builds and tests: `check.sh` only runs `cargo check`.
- `release-with-logs` build: no criterion asks for a build; only the profile definition was read.
- Wasm experiments beyond V1 to V4 (single-folder renames, cause inside cargo, kit with old folder names).
- Source test suite: not run again (it writes into the source folder).
- Claims audit and security review: other roles.

## What a green result here does not establish
- It says nothing about whether the engine's proofs are sound; C1 to C8 work is M12. The 45 tests are the ones that moved; none were added.
- Amounts hidden from the public; issuer-visible; not zero-knowledge. DEMO-ONLY, TESTNET-ONLY, unaudited. Moving the code changes none of this.
- No on-chain behaviour of the kit's Wasm was exercised. Host-side contract tests do not run the built Wasm file as a deployed contract.
- `stellar contract build` is not part of `scripts/check.sh`, so a later break of the Wasm build or a hash change would not be caught there.
- The claims check is a word-list filter; it does not read meaning.
- The secret scan is a pattern scan of 79 files, not proof that no secret is present.
- Reproducibility was shown on one machine with one toolchain and a local crate cache.
- Logs and scripts under `work/*/logs/` are git-ignored; only this file would be committed. Scratch builds can disappear on cleanup.

---

# Evidence: CSK-004 part 2 (testnet runner in `packages/engine-testnet`)

Part 1 above is unchanged. Everything in this section was run by the Verifier on 2026-12-02, from about 00:10 to 00:26 (+01:00), offline, with `set -o pipefail`, no install, no network, no commit. Logs are under `work/CSK-004/logs/` with the prefix `v2-`.

Tree: HEAD `8069cbd9ea72f3899c2986e886719bd91a7f3645` (the part 1 files are now committed in earlier commits). Uncommitted at run time: `MIGRATION.md`, `tsconfig.json`, `packages/engine-testnet/` (new), `pnpm-lock.yaml` (new), and the files that belong to CSK-003 step S2 (`crates/zkd-cli/*`, `crates/zkd-driver/tests/*`, `docs/zk-diff-harness/{DEPLOY,witness-source}.md`, `work/CSK-003/*`). **The tree under test includes those CSK-003 files, and the Rust run in `check.sh` therefore compiles and tests them.**
Tree hash: sha256 of the sha256 manifest of every tracked or untracked, not ignored file (script `logs/v-treehash.sh`), excluding `work/CSK-004/` and `work/CSK-003/`: `923e88673f2b43d8d725b288e86a393e4ecfbd73d3d69f8f7093523757587128` (208 files). The manifest taken before the runs and the one taken after are identical on that basis (`v2-tree-before.excl003.manifest`, `v2-tree-after.excl003.manifest`). With `work/CSK-003/` included the two manifests differ, because `work/CSK-003/CONTRACT.md` was edited and `work/CSK-003/REVIEW-S2.md` was added while the Verifier was running; no CSK-004 part 2 file changed.
Last edit of the files under test: `MIGRATION.md` 2026-12-02 00:07:51, `pnpm-lock.yaml` 00:06:25, `tsconfig.json` 2026-12-01 23:41:48, `packages/engine-testnet/{package.json,run.ts}` 2026-12-01 23:36.

Verdict: every command run exited 0 and every part 2 criterion that can be checked offline is met. Two points need the Lead's or user's attention: the `follow-redirects` version difference in the lockfile (F6) and that `run.ts` runs `main()` as soon as it is loaded (F7). The ticket is not marked done.

## The install was not run by the Verifier
`pnpm install` ran twice, by the Lead and the implementer, with network access the user approved on 2026-12-01. The Verifier did not run it and did not use the network. Their logs:
- `p2-install.log`, exit file `p2-install.exit` = `exit=143`, started 23:37:11. This attempt did not finish: the log ends at registry timeouts (`ETIMEDOUT` on `@types/node` and `typescript`, retries left 2). Exit 143 means it was terminated. It produced no lockfile.
- `p2-install2.log`, `p2-install2.exit` = `exit=0`, started 23:50:35, "Done in 15m 48.3s using pnpm v10.22.0", `Packages: +45`, `@types/node 24.19.2`, `typescript 7.0.2`. This is the install behind the current `pnpm-lock.yaml` (written 00:06:25).
The log shows several registry timeouts and retries during the second run as well. Whether anything other than the registry was contacted was not checked by the Verifier.
Earlier checks `p2-pnpm-check.log` and `p2-check.log` (exit 2, "Cannot find type definition file for 'node'") ran before the install finished and are superseded by the runs below; `p2-pnpm-check2.log` (exit 0) is the Lead's rerun after it.

## Runs (Verifier)

| # | Command | Exit | Log |
|---|---|---|---|
| 16 | `diff -u ../confidential-engine/testnet/{run.ts,package.json,tsconfig.json}` against `packages/engine-testnet/` | diff exit 1, 1, 0 (differences expected) | `v2-run.ts.diff`, `v2-package.json.diff`; hunks listed below |
| 17 | `python3 -I v2-lockcmp.py` and `diff` of the two lockfiles | 0 / 1 (differences expected) | `v2-lockcmp.log`, `v2-lock.diff` |
| 18 | `pnpm check` (root) | 0 | `v2-pnpm-check.log`, `v2-pnpm-check.exit` |
| 19 | `pnpm exec tsc --noEmit -p tsconfig.json --listFilesOnly` | 0 | `v2-tsc-files.log` |
| 20 | `pnpm --filter @sik/engine-testnet check` (`tsc --noEmit -p .`) | 0 | `v2-pkg-check.log` |
| 21 | `CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0 bash scripts/check.sh` | 0 | `v2-check.log`, `v2-check.exit` |
| 22 | Secret patterns over the new files | 0 hits for key patterns | `v2-secrets.log` |
| 23 | Manifests before and after, git status before and after | see tree line above | `v2-tree-*.manifest`, `v2-git-status-*.txt` |

pnpm 10.22.0, node v24.18.0, rustc and stellar as in part 1.

## Diff against `../confidential-engine/testnet`, every hunk

`tsconfig.json` in the package: byte-identical to the source (diff exit 0).

`package.json`: one hunk.
1. `"name": "@sik/confidential-engine-testnet"` becomes `"@sik/engine-testnet"`. Allowed (name change). Dependency versions are identical: `@stellar/stellar-sdk` 17.4.0, `@types/node` 24.19.2, `typescript` 7.0.2, the same `run` and `check` scripts, same description (the G-ZK sentence is unchanged), same `engines`.

`run.ts`: six hunks, all path strings, no logic change.

| # | Line (kit) | Change | Class |
|---|---|---|---|
| 1 | 14 | comment: `data/testnet-run/run-<date>.json` becomes `fixtures/confidential-engine/testnet-run/run-<date>.json` | path string, in a comment |
| 2 | 19 | comment "Usage": `(cd testnet && pnpm install && node run.ts)  [needs ../target/debug/ce ...]` becomes `(pnpm install at the repo root; cd packages/engine-testnet && node run.ts)  [needs ../../target/debug/ce ...]` | path string and a few words of instruction, in a comment |
| 3 | 44 | `const ROOT = join(HERE, '..')` becomes `join(HERE, '..', '..')` | path (repo root two levels up, as the contract states) |
| 4 | 46 | `WASM` default: `target/wasm32v1-none/release/sik_ce_contract.wasm` becomes `target/wasm32v1-none/release-wasm/sik_ce_contract.wasm` | path string |
| 5 | 693 | provenance `script: 'testnet/run.ts'` becomes `'packages/engine-testnet/run.ts'` | path string |
| 6 | 724 | `join(ROOT, 'data/testnet-run')` becomes `join(ROOT, 'fixtures/confidential-engine/testnet-run')` | path string |

No other hunk. In particular: the testnet allow-list and passphrase guards, friendbot, RPC URL default, `ce_binary` string (`target/debug/ce (sik-ce-client)`, still right: crate `sik-ce-client`, bin `ce`), the G-ZK sentence in the file header and the `secrets:` provenance sentence are unchanged. Hunks 3 and 4 are the only ones that change a value the program uses at run time; both equal the contract text. Verified separately: with the new `ROOT` the Wasm path resolves to this repo's `target/wasm32v1-none/release-wasm/sik_ce_contract.wasm` (exists, 45,992 B, from the part 1 build) and the output folder to `fixtures/confidential-engine/testnet-run/` (exists, holds the two copied recorded files, dated 2026-11-08).

## Lockfile: `pnpm-lock.yaml` against `../confidential-engine/testnet/pnpm-lock.yaml`

Parsed with PyYAML and compared entry by entry (`v2-lockcmp.log`); plain `diff` in `v2-lock.diff`.
- `lockfileVersion` 9.0 both; `settings` equal.
- `packages:` 64 entries in each; `snapshots:` 64 in each. **63 entries are identical** in both sections (version, resolution integrity, engines, peer dependencies, dependency edges).
- **Exactly one package differs: `follow-redirects` 1.16.2 (source) to 1.16.3 (kit).** Confirmed, same as the Lead found. Its integrity hash differs, as it must for a different version (source `sha512-/kVP2U8z...`, kit `sha512-toOSoqN6...`). Because `axios@1.20.0` depends on it, the `axios@1.20.0` snapshot entry changes its `follow-redirects:` line to 1.16.3. This is a consequence of the same difference, not a second one. No other entry differs.
- The source pins `follow-redirects` only through `axios` (a transitive dependency of `@stellar/stellar-sdk`); nothing in the package's `package.json` asks for it, so the cause is most likely a fresh resolution taking a newer release (inferred; the install's resolution log was not examined).
- Importers: source has one importer `.`; the kit has `.` (root, devDependencies `@types/node ^24.0.0` and `typescript ^7.0.2`, resolved to 24.19.2 and 7.0.2) and `packages/engine-testnet`. The kit's `packages/engine-testnet` importer is equal to the source's `.` importer (specifiers and resolved versions: sdk 17.4.0, `@types/node` 24.19.2, `typescript` 7.0.2).
- The contract asked for "resolved versions of the engine's dependencies equal the source lock; list any that differ". Result: all equal except `follow-redirects`. That is a finding, not a silent upgrade; `MIGRATION.md` row 46 states it. Not checked: what 1.16.3 changes compared with 1.16.2 (no network, no changelog read); G-LICENCE for the new version was not checked (the Verifier did not read its licence).

## `pnpm check` and `scripts/check.sh`

- `pnpm check` (run 18): exit 0. `tsc --noEmit -p tsconfig.json` clean, then `node --test "packages/*/test/*.test.ts"` printed `tests 0, suites 0, pass 0, fail 0`. **There are no test files; the zero-test pass is the "no test files" pass the contract allows.** So the TypeScript gate for this package is the type check only.
- The typecheck does reach `run.ts`: `tsc --listFilesOnly` (run 19) lists exactly one project file outside `node_modules`, `packages/engine-testnet/run.ts`, plus 780 files from `node_modules` (597 under `@stellar/stellar-sdk`). So the root `include` entry `packages/engine-testnet/*.ts` works and the SDK types resolve from the install. A deliberate type error was not introduced to show the check fails when it should.
- `pnpm --filter @sik/engine-testnet check` (run 20): exit 0.
- `bash scripts/check.sh` (run 21): exit 0, ends "== all checks passed". Compared with part 1, the "TypeScript" step no longer skips; it ran `pnpm check` (exit 0, 0 tests). Then fmt check, clippy `-D warnings`, `cargo test --workspace`, harness pins check, engine ticket-id check, claims check ("check-todos: ok", "check-claims: ok"), vector regeneration diff, "vector schema: ok", and `cargo check --locked` in the three adapters.
- Rust test totals in this run: 137 passed, 0 failed, 2 ignored. Engine: 1 + 15 + 9 + 17 + 3 = **45 passed**, same as part 1. The harness count is higher than part 1's 81 because the tree includes the CSK-003 S2 test files (`crates/zkd-cli/tests/scratch_defaults.rs`, `crates/zkd-driver/tests/scratch_paths.rs` and the cli unit tests); those are not CSK-004's and were not reviewed here. The 2 ignored are the same two as in part 1.
- `node_modules/` is ignored: `git check-ignore` matches `.gitignore:2:node_modules/` for both `node_modules` and `packages/engine-testnet/node_modules`; neither appears in `git status`.
- `sha256sum -c work/CSK-004/tests.lock`: no lock exists (Tier B), as in part 1.

## Secrets and network at load time

Scan of `packages/engine-testnet/{run.ts,package.json,tsconfig.json}`, `pnpm-lock.yaml`, `tsconfig.json` (`v2-secrets.log`):
- No Stellar secret seed pattern (`S` plus 55 base32 characters), no PEM or private-key block, no Stellar public key literal, no 64-hex literal, in any of the five files. Only matches for the words secret/seed/token are identifiers and comments in `run.ts` (for example `enc.secret`, the G-SECRETS comments, the `secrets:` provenance sentence). The only files in the package folder are the three source files and the ignored `node_modules/`; no `.env` or key file.
- Keys in `run.ts` come from `Keypair.random()` inside `main()` (five throwaway keypairs), never written to disk; unchanged from the source.

Network at import time:
- Top-level code before `main()` makes no network call: it reads env vars, builds the paths, checks the passphrase and the RPC host allow-list (testnet host or localhost; a non-testnet host throws), and constructs `new rpc.Server(RPC_URL)` (an object, no request). `fetch` is used only inside `friendbot()`, and the RPC requests (`getVersionInfo`, `getNetwork`, ...) are inside `main()`.
- **F7: but `main()` is called unconditionally at the bottom of the file (line 733, `main().catch(...)`), exactly as in the source (line 733 there too). `run.ts` is a script, not a module that can be imported safely: loading it, by `node run.ts` or `import`, starts the run, which contacts the testnet RPC and friendbot and writes to `fixtures/confidential-engine/testnet-run/`.** Nothing loads it today: `tsc` only parses it, and the `pnpm test` glob (`packages/*/test/*.test.ts`) matches nothing. Any future test that imports it would trigger a testnet run. Not changed (the contract forbids logic changes); noted for the Lead.
- The Verifier did not run `run.ts` and made no network call.

## Acceptance criteria, part 2

| Criterion | Result |
|---|---|
| Package holds the three source files, same dependency versions; only path strings change in `run.ts` | met: 6 path-string hunks, `package.json` name only, `tsconfig.json` identical; versions 17.4.0 / 7.0.2 / 24.19.2 |
| Root `pnpm-lock.yaml` from one `pnpm install`; engine versions equal source, differences listed | lock exists; **one difference, `follow-redirects` 1.16.2 to 1.16.3** (63 of 64 equal). "One install": the logs show two attempts, the first terminated by a timeout (exit 143, no lock written), the second exit 0. The Verifier cannot show from logs that only one lock-writing install happened, but only the second finished |
| Root `tsconfig.json` covers `packages/engine-testnet/*.ts`; `pnpm check` exits 0; no-test pass stated | met; no test files (0 tests) |
| `scripts/check.sh` exits 0; `node_modules/` ignored | met |
| `MIGRATION.md` testnet row `done (M4)` | met, with an added note in the row: `done (M4; install resolved follow-redirects 1.16.3 where the source lock has 1.16.2, all other 63 packages equal)`. The note is accurate (64 packages, 63 equal) |
| No testnet run, no key generation, no network call other than the install | no run by the Verifier; I did not audit the Lead's and implementer's shell history; the `p2-*` logs show only the install and pnpm check runs. No `run-2026-12-*.json` exists in `fixtures/confidential-engine/testnet-run/` (only the two copies dated 2026-11-08). `../confidential-engine/testnet` files and `node_modules` are dated 2026-11-08 (unchanged); see the source note below |

## Claims check
No implementer hand-off text was given to the Verifier. Compared the Lead's statements instead: "one difference, follow-redirects 1.16.2 to 1.16.3": confirmed by run 17. `MIGRATION.md` "all other 63 packages equal": confirmed. `pnpm check` exit 0 and "0 tests": confirmed by run 18 (the Lead's `p2-pnpm-check2.log` agrees). The install by Lead and implementer: confirmed by the `p2-install*` logs as described above. Not compared: any other claim.

## Other observations
- The source folder `../confidential-engine` has a top-level directory modification time of 2026-12-01 23:33:15, after the part 1 evidence. The `testnet/` files and `node_modules` in the source are still dated 2026-11-08, and no file outside `target/` and `node_modules/` is newer than 2026-12-01 18:00 at its top level except the folder itself. The Verifier cannot tell what entry was added or removed there at 23:33 (a directory time changes when an entry is added or removed, with no trace left). Not investigated further.
- Docs copied byte-identical in part 1 still say `cd testnet && pnpm install --frozen-lockfile && pnpm run run` (`docs/confidential-engine/{DEMO,DEPLOY,README}.md`) and the recorded run files say `"script": "testnet/run.ts"`. By the contract they are not rewritten. Those commands do not work from the kit; the right command is in the `run.ts` header. A new run would record `packages/engine-testnet/run.ts`. Also, `pnpm install --frozen-lockfile` from the old docs would use a different lock than the source's; moot, as the path no longer exists.
- Running the runner needs `target/debug/ce` (`cargo build -p sik-ce-client`); it does not exist in this tree today. Not built, as no run is in scope.
- The kit's Wasm hash is `5748977e...` and not `29da8c9a...` (part 1). The runner's recorded run therefore does not describe the kit build; a new testnet run from the kit would be needed for that, and has not been done.

## Not run, and why (part 2)
- `pnpm install`: run by the Lead and implementer, not by the Verifier (no network, no installs).
- Testnet run (`node run.ts`), friendbot, key generation: out of scope for this ticket; no network allowed.
- A negative control for the type check (introduce an error, see it fail): not done, the Verifier does not edit files.
- `pnpm install --frozen-lockfile` against the new lock (does the lock reproduce offline): not run.
- Licence and advisories of `follow-redirects` 1.16.3, and any audit of the 45 installed packages: not run.
- `tests.lock`: none (Tier B).
- Review of the CSK-003 S2 files that are in the tree: not part of this ticket.

## What a green result here does not establish
- Only that the TypeScript compiles against the installed types and that the Rust checks and the engine's 45 host tests pass. `pnpm check` runs zero tests; no test exercises `run.ts`.
- `run.ts` has not been run from its new location. That the paths resolve at run time (the `ce` binary, the Wasm, the output folder, the SDK import) is shown only by file existence for the Wasm and the output folder and by the type check for the SDK import; the `ce` binary does not exist yet.
- Nothing here shows the runner still works against the live testnet, or that testnet protocol or SDK behaviour is unchanged since 2026-11-08.
- The `follow-redirects` change means the installed tree is not exactly the one the recorded run used. Whether it matters was not examined.
- Amounts hidden from the public; issuer-visible; not zero-knowledge. DEMO-ONLY, TESTNET-ONLY, unaudited. Nothing here speaks to the soundness of the engine's proofs (M12).
- The secret scan is a pattern scan of five files, not proof that no secret is present. No mainnet key or transaction was involved.
- Logs under `work/*/logs/` are git-ignored; only this file would be committed.
