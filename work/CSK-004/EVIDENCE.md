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
