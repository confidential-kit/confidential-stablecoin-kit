<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-003

Later steps append their own "Step Sn" sections below. This file holds steps S2 and S7. The S2 section describes the tree of its own date, not the current one.

## Step S2 (scratch defaults, AC1)

Tree: HEAD `cf212640c65075b0db4614d3559424c23c74ad45` plus uncommitted changes (no git commit by the Verifier).
`git status --porcelain` at verify time:
```
 M crates/zkd-cli/src/main.rs
 M crates/zkd-cli/src/runcmd.rs
 M crates/zkd-driver/tests/native.rs
 M docs/zk-diff-harness/DEPLOY.md
 M docs/zk-diff-harness/witness-source.md
 M work/CSK-003/CONTRACT.md
?? crates/zkd-cli/src/scratch_defaults_tests.rs
?? crates/zkd-cli/tests/scratch_defaults.rs
?? crates/zkd-driver/tests/scratch_paths.rs
?? work/CSK-003/REVIEW-S2.md
?? work/CSK-003/tests.lock
```
Content hashes (excluding `work/`): sha256 of `git diff HEAD -- . ':!work'` = `7c01018d1cd01e071060a6a47b801ce8edb9017b645109d71e91a40e35209cd9`; sha256 over the sorted sha256 list of modified and untracked files outside `work/` = `6d30b3cf8a92251d1b345d062b1cf640091f5cd1fdd2426ae506490a0684c704` (log: `work/CSK-003/logs/tree-S2.log`).

Last edit to any S2 source, test or doc file: 2026-12-01T23:16:47Z (`crates/zkd-driver/tests/native.rs`). Later edits are in `work/CSK-003/` only (CONTRACT.md, REVIEW-S2.md, 23:24Z). Verifier runs: 2026-12-01T23:28:54Z to 23:32:37Z. Every run below started after the last source edit. All times UTC.

The Verifier made no edit outside `work/CSK-003/`. All runs used `set -o pipefail`, `--offline` for cargo (check.sh with `CARGO_NET_OFFLINE=true`), no install, no network, no commit. Logs are in the git-ignored `work/CSK-003/logs/`.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Log |
|---|---|---|---|---|
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (3 files OK) | 23:28:54 | `work/CSK-003/logs/lock-S2.log` |
| 2 | `cargo test --workspace --offline` | 0 (137 passed, 0 failed, 2 ignored) | 23:29:01 | `work/CSK-003/logs/test-S2.log` |
| 3 | `cargo fmt --all -- --check` | 0 | 23:29:52 | `work/CSK-003/logs/fmt-S2.log` |
| 4 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 | 23:29:55 | `work/CSK-003/logs/clippy-S2.log` |
| 5 | `grep -rnE '"work/' crates/ --exclude-dir=target` | 1 (no hits) | 23:29:59 | `work/CSK-003/logs/grep-S2.log` |
| 6 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("all checks passed"; runs fmt, clippy, workspace tests, `pins check`, engine checks, `cargo check --locked` for the 3 adapters; 137 passed, 0 failed, 2 ignored again) | 23:30:07 | `work/CSK-003/logs/check-S2.log` |
| 7 | `git status --porcelain` and `--ignored` before and after runs 2 to 6; `git check-ignore -v` on the four new defaults and `private/` | status identical before and after; all five paths ignored by `.gitignore:12 .cache/` | 23:32:08 | `work/CSK-003/logs/status-before-S2.log`, `status-after-S2.log`, `post-S2.log` |
| 8 | extract `EVIDENCE_NOTICE` and `G_ZK_STATUS` from `crates/zkd-core/src/lib.rs` (worktree and `git show HEAD:`), `cmp`; `git diff HEAD -- crates/zkd-core`; `git diff HEAD -- Cargo.lock` | identical; both diffs empty | 23:32:19 | `work/CSK-003/logs/notice-S2.log` |
| 9 | `git diff --stat` of the five S2 files | n/a | 23:28 | quoted below |

Row 6 was not isolated from row 2: check.sh repeats the workspace test run, so the counts were recorded twice and agree.

### Per-crate test counts (`cargo test --workspace --offline`, log `test-S2.log`)

Zero-test targets are omitted. All 8 doc-test targets have 0 tests.

| Group | Target | Passed | Ignored |
|---|---|---|---|
| Harness | `sik-zkd-cli` bin `zkd` (unit) | 9 (4 new) | 0 |
| Harness | `sik-zkd-cli` `tests/notice.rs` | 2 | 0 |
| Harness | `sik-zkd-cli` `tests/scratch_defaults.rs` (new) | 4 | 0 |
| Harness | `sik-zkd-core` | 17 | 0 |
| Harness | `sik-zkd-driver` lib | 20 | 0 |
| Harness | `sik-zkd-driver` `tests/native.rs` | 0 | 2 |
| Harness | `sik-zkd-driver` `tests/scratch_paths.rs` (new) | 3 | 0 |
| Harness | `sik-zkd-harness` | 23 | 0 |
| Harness | `sik-zkd-report` | 5 | 0 |
| Harness | `sik-zkd-verifiers` | 9 | 0 |
| Harness total | | 92 | 2 |
| Engine | `sik-ce-bench` 1, `sik-ce-client` 15, `sik-ce-contract` 9, `sik-ce-crypto` 17, `sik-ce-testvectors` 3 | 45 | 0 |
| Workspace | | 137 | 2 |

Against the stated baseline: harness 81 + 2 ignored is now 92 + 2 ignored (+11 = the 4 + 4 + 3 new tests); engine 45 is unchanged. Failed: 0.

The 11 new tests (`logs/new-tests-S2.log`): 4 in `scratch_defaults_tests` (unit, parse each command with no flags), 4 in `tests/scratch_defaults.rs` (3 `--help` default checks, 1 wiring check), 3 in `tests/scratch_paths.rs` (native.rs scratch path, crates-wide `"work/` literal scan, scanner self-check).

### Red run (before implementation), from `work/CSK-003/logs/red-S2.log`
Recorded by the Test author, started 2026-12-01T23:14:07Z, finished 23:14:33Z. The Verifier did not re-run it; it read the log.
- The three test-file hashes in the log header equal the lines in `tests.lock` now, and `sha256sum -c` passes today (row 1). The test files' mtimes (23:12 to 23:13Z) precede the red run start. `tests.lock` was written 23:14:59Z.
- All failures are assertion failures on the stated reason, not compile errors. Each target compiled ("Finished `test` profile") and ran:
  - `scratch_defaults_tests` unit tests: 4 failed. Messages: defaults `work/run`, `work/witnesses`, `work/reproduce-vks` are "still under the tracked work/ tree"; and `zkd run --work` default "must be a subdirectory of .cache/zk-diff-harness/".
  - `tests/scratch_defaults.rs`: 3 failed (the `--help` output shows `[default: work/reproduce-vks]`, `work/run`, `work/witnesses`); 1 wiring test passed at red (`csk003_ac1_unit_tests_stay_wired_into_the_binary_crate`, which only checks the module is declared).
  - `tests/scratch_paths.rs`: 2 failed (`work/native-test` in native.rs; four `"work/` literals under `crates/`), 1 passed (`string_literal_scanner_self_check`).
  - Contract AC1 grep gave the four expected hits at red.
- The log header says "HEAD 8069cbd" at red time. HEAD is now `cf21264` (M4 part 2 commit, 2026-12-02 00:28 +0100 = 23:28Z, made after the red run). `git diff --stat 8069cbd cf21264` touches 7 files, none under `crates/zkd-*` or `docs/zk-diff-harness/`. The tests are the same files under a newer HEAD.
- Two tests passed at red by design (a wiring check and a scanner self-check). Neither guards a bug class on its own, so they are not evidence that S2 works; the 9 tests that failed at red and pass now are.
- Red-run limits: the Test author's own clippy at red ran only on the two crates (`-p sik-zkd-cli -p sik-zkd-driver`). The workspace-wide clippy is row 4 above.

### Diff of the S2 files (`git diff --stat`, then HEAD)
```
 crates/zkd-cli/src/main.rs             | 6 ++++--
 crates/zkd-cli/src/runcmd.rs           | 2 +-
 crates/zkd-driver/tests/native.rs      | 6 +++++-
 docs/zk-diff-harness/DEPLOY.md         | 2 +-
 docs/zk-diff-harness/witness-source.md | 2 +-
 5 files changed, 12 insertions(+), 6 deletions(-)
```
Content read by the Verifier: `main.rs` gains `#[cfg(test)] mod scratch_defaults_tests;` and two clap defaults moved to `.cache/zk-diff-harness/witnesses` and `.cache/zk-diff-harness/reproduce-vks`; `runcmd.rs` default `.cache/zk-diff-harness/run`; `native.rs` scratch dir `.cache/zk-diff-harness/native-test`; two doc lines reworded. This matches REVIEW-S2.md ("12 added, 6 removed"). The three new test files are untracked and not in the stat. No file outside the CONTRACT's "Files in scope" appears in the diff (scope of `main.rs`, `runcmd.rs`, `native.rs`, `witness-source.md` line 20, `DEPLOY.md` line 45 respected).

### Specific checks
- AC1 grep (`grep -rnE '"work/' crates/ --exclude-dir=target`): exit 1, no output.
- `git status --porcelain` after runs: nothing new under `work/` except `work/CSK-003/` (`CONTRACT.md` modified, `REVIEW-S2.md` and `tests.lock` untracked). `git status --ignored` listing before and after runs 2 to 6 is byte-identical. The test runs created no `work/run`, `work/witnesses`, `work/reproduce-vks` or `work/native-test`; none exists. `work/` holds only `CSK-001` to `CSK-004`.
- `.cache/zk-diff-harness/` is ignored (`.gitignore:12:.cache/`), and no file under `.cache` is tracked (0).
- `EVIDENCE_NOTICE` and `G_ZK_STATUS`: extracted text is byte-identical to HEAD (`cmp` exit 0); `crates/zkd-core` has no diff against HEAD at all; root `Cargo.lock` has no diff.
- `pins check` ran as part of check.sh: "pins: adapters agree with pins/zk-diff-harness/verifiers.json".

### Hand-off claims compared with runs
There is no separate Implementer hand-off file under `work/CSK-003/`. The claims in `REVIEW-S2.md` were compared:
- "`sha256sum -c tests.lock` OK (3 files)": matches row 1.
- "12 lines added, 6 removed, only files in scope": matches row 9.
- "No leftover old scratch directories; `.cache/` ignored at any depth for all four new defaults; no tracked files under `.cache/`": matches row 7 and `post-S2.log`.
- "Neither reviewer ran builds or tests": consistent. The first test run of the final tree is this one. The reviews cover the same files, with no edit to S2 source after 23:16:47Z.
- No claim of a run without a matching record was found. If the Implementer made verbal claims in a hand-off to the Lead that are not in a file, they were not available to the Verifier and are not checked.

### Findings
None blocking. Open items carried from REVIEW-S2.md, not S2 failures:
- SPEC section 9 still says `zkd circuits witness --out`; the real flag is `--out-dir` (S-F1, for the Spec owner).
- `docs/zk-diff-harness/TASKS.md` still names `work/` and `--out work/m1` (X-F1, out of scope, user decision).
- `witness-source.md:20` names only `witnesses/`, not the `run/circuits/<stem>/` Prover.toml files (X-F2).
- The private directory must be created mode 0700, with a test, in S8c (X-F3).
- This run did not look at `drafts/` or `PITCH.md`/`README.md`; they are not in S2 scope. (AC13 wording belongs to S10.)

## Not run, and why
- The two `#[ignore]`d tests in `crates/zkd-driver/tests/native.rs` (`cargo test -p sik-zkd-driver --test native -- --ignored`): they need `NARGO`, `BB`, the OZ circuits checkout and the CRS. None is in the kit (no `.toolchain/`, no `.cache/oz-stellar-contracts`), and S2 must not install or download (contract table, D4). They are listed as ignored in the workspace run (2 ignored). This leaves the changed `native.rs` scratch path unexecuted (see below).
- Every S11 check: `zkd run`, `zkd circuits reproduce-vks`, `zkd circuits witness` against the real toolchain; `git status --porcelain` after those runs (the second half of AC1); private Perch replay. They wait for the toolchain decision D4 and for all prior steps.
- Other contract "Evidence to collect" items that belong to later steps and do not exist yet: `build-adapters.sh --check` and the full adapter build, `fetch-forgery.sh`, `"$BB" --version` per profile, `jq '.regressions'`, `zkd forgery replay --private`, the 2026-11-08 manifest comparison, `cargo mutants` (S12, if approved). `pins check` with four active verifiers is not applicable until S3 (it currently has three; run once inside check.sh).
- `scripts/check-claims.sh` at the repo root does not exist (contract: the Claims auditor reads by hand). The engine's own `scripts/confidential-engine/check-claims.sh` ran inside check.sh, but it covers the engine, not these S2 docs. The Claims audit (step 8) of the two changed doc lines was not done by the Verifier.
- No testnet run: S2 has none and the contract names none for this ticket.
- The two reviews were not repeated or checked beyond reading `REVIEW-S2.md`.
- No clean-checkout run and no second machine. The run reused the existing `target/` build cache and was offline.

## What a green result here does not establish
- That the harness writes scratch output to the new places. The tests parse clap defaults and `--help` output, and scan source text. They do not run `zkd run`, `zkd circuits witness` or `zkd circuits reproduce-vks`, so nothing here observes a file being written under `.cache/zk-diff-harness/` or an absence of writes under `work/`. The S11 runs plus `git status --porcelain` are the real check for that part of AC1.
- That `native.rs` uses the new path at run time. `scratch_paths.rs` reads `native.rs` as text, and the two native tests are ignored and were not run. A dead literal next to a different real path would pass (REVIEW-S2 S-F2; CONTRACT "What these checks cannot catch").
- That nothing else writes into `work/`. The AC1 grep only matches a double quote directly before `work/` in `crates/`. It does not see paths built another way (`Path::new("work").join(..)`, `format!`, scripts under `scripts/`, docs such as `TASKS.md`, or `--out work/..` typed by a user). It also follows symlinks (REVIEW-S2 X-F5).
- That the scratch directories are safe for private data. They are created with default permissions. The D7 `private/` directory (mode 0700) is S8c work and is not tested.
- That `.cache` is a real directory. A symlinked `.cache` would defeat the ignore rule (X-F4, accepted).
- Anything about the harness's verdicts, the verifiers, the PR #38 forgery, the pins, the prover profiles, regressions, schema `/3`, or the report wording. S2 touches none of them. This step adds no soundness, zero-knowledge, audit or "no forgery found" evidence. G-ZK stays closed. `EVIDENCE_NOTICE` and `G_ZK_STATUS` are unchanged, which says nothing about the correctness of those statements.
- The 137-passed count is not an S2-specific count. 126 of those tests existed before; only 11 are new, and 2 of them (a wiring check and a scanner self-check) passed at red.
- Reproducibility. One run on one machine, warm build cache, offline. Not run in CI and not on a clean checkout.
- That the final ticket (CSK-003) is complete: only S2 of S0 to S12 is covered here, and the ticket is not marked done.

## Step S7 and its fix round (forgery pins and `fetch-forgery.sh`, AC7 first half)

This section was written by the Verifier and describes one tree, the final one below. It replaces the earlier S7 text. Logs named `*-S7.log` come from an earlier tree and are not current evidence; the current runs are the `*-S7f.log` files (the red-run logs are the exception, see below). There are no S3 to S6 sections in this file.

### Tree and times
- HEAD `88b6d21998e9dc6a232470f58f1c24eb2c9bbb0f` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain` (same before and after the runs):
```
 M docs/zk-diff-harness/SPEC.md
 M work/CSK-003/EVIDENCE.md
 M work/CSK-003/UPSTREAM-FACTS.md
 M work/CSK-003/tests.lock
?? crates/zkd-cli/tests/fetch_forgery_scratch_kit.rs
?? crates/zkd-cli/tests/fetch_forgery_script.rs
?? crates/zkd-core/tests/forgery_pins.rs
?? pins/zk-diff-harness/forgeries.json
?? scripts/zk-diff-harness/fetch-forgery.sh
?? work/CSK-003/REVIEW-S7.md
?? work/CSK-003/REVIEW-claims.md
```
- Content hash over tracked plus untracked-unignored files, excluding this file: `8b3c50041638e871f3a0b799a0fa5386407cfc043ddac4030e5a0c87d3c2e227`; excluding all of `work/`: `2e35ffb11aec5192eaab069e0a662ea1548635b33a646814410e5f4939e6b6b1`. Same in `tree-before-S7f.log`, `tree-after-S7f.log` and `status-final-S7f.log`.
- SHA-256 of the changed files:

| File | SHA-256 |
|---|---|
| `scripts/zk-diff-harness/fetch-forgery.sh` | `e24a1bd92f4a0b117a9dc2ee0d3b322409425cf2dec50aa8a8a612376ed5517c` |
| `pins/zk-diff-harness/forgeries.json` | `dd2c1c94e614ed1df5e39cfca6d2ae71452fa08e9dc56547553c56e1fe8cbcaa` |
| `docs/zk-diff-harness/SPEC.md` | `beb115c11dff954ffe60262567a1f8920f53c67ed42b9fb732788ba31bad8df5` |
| other changed files | listed in `tree-after-S7f.log` |

- Last edit before the runs: outside `work/`, 2026-12-05T22:39:58Z (`SPEC.md`); inside `work/` (this file aside), 22:40:22Z (`UPSTREAM-FACTS.md`). `check.sh` rewrote the engine vector files during its run with unchanged content (mtime only; the content hashes above did not change).
- Verifier runs: 2026-12-05T22:41:01Z to 22:46:18Z (the last is row 5, repeated so that its log records the id list). All times UTC.

All runs used `set -o pipefail`. Logs are in `work/CSK-003/logs/` (git-ignored); each starts with its start time, HEAD and command and ends with its exit code. No new target directory was created.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Log |
|---|---|---|---|---|
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (13 files OK) | 22:41:01 | `lock-S7f.log` |
| 2 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("all checks passed"; workspace tests inside it: 188 passed, 0 failed, 7 ignored) | 22:41:01 | `check-S7f.log` |
| 3 | `cargo test --offline --workspace` | 0 (188 passed, 0 failed, 7 ignored) | 22:41:56 | `test-S7f.log` |
| 4 | `cargo test --offline -p sik-zkd-cli --test fetch_forgery_script -- --include-ignored` | 0 (10 passed, 0 failed, 0 ignored) | 22:42:27 | `fetch-tests-S7f.log` |
| 5 | `cargo run -q -p sik-zkd-cli -- pins check`, then a listing of the active ids | 0 ("adapters agree with pins/zk-diff-harness/verifiers.json") | 22:46:18 | `pins-check-S7f.log` |
| 6 | `git diff --quiet -- Cargo.lock`; also against HEAD with `adapters` | 0 (unchanged) | 22:42:40 | `cargo-lock-S7f.log` |
| 7 | `fetch-forgery.sh --cache <new scratch dir>` (real network, no `--source`) | 0 (3 of 3 SHA-256 match) | 22:42:47 | `fetch-net-S7f.log` |
| 8 | Tampered copy: one control run, then one run per file with one bit flipped, each with `--source` and `--cache` in scratch | control 0; proof 1; public_inputs 1; vk 1 | 22:42:52 | `fetch-tamper-S7f.log` |
| 9 | `bash scripts/zk-diff-harness/fetch-forgery.sh` (the contract's command as written; all three already cached, so no download) | 0 | 22:45:20 | `fetch-default-S7f.log` |
| 10 | `CARGO_NET_OFFLINE=true bash scripts/zk-diff-harness/build-adapters.sh --check` | 0 (4 adapters) | 22:43:13 | `build-adapters-check-S7f.log` |
| 11 | `EVIDENCE_NOTICE` and `G_ZK_STATUS` extracted and `cmp`'d with HEAD; `git diff HEAD -- reports` | 0 (identical; `reports/` unchanged) | 22:43:22 | `notice-S7f.log` |
| 12 | `cargo audit --no-fetch --stale` on the 4 adapter lockfiles | **1** (see below) | 22:43:18 | `audit-S7f.log` |
| 13 | Local git reads in cargo's git database for `UPSTREAM-FACTS.md` and SPEC 2.4, including `merge-base --is-ancestor d9de33cf 5c0329ce` | 0 | 22:43:13 | `upstream-facts-recheck-S7f.log` |
| 14 | Commit message of `2b6a8eb9` and the test function name in it | 0 | 22:44:38 | `commit-msg-S7f.log` |
| 15 | Extra: the R1 tests against three mutants of the final script (scratch copies; a SHA-256 comparison removed) | wrapper 0; each mutant's `cargo test` 101 | 22:43:39 | `mutant-S7f.log` |
| 16 | Extra: stale temp file in the cache, `CDPATH=.`, relative invocation | 0 | 22:44:36 | `r9-adhoc-S7f.log` |
| 17 | Extra: made-up bytes in a scratch kit root: a pinned file named `.fetch-forgery.*` (re-review N1); a directory at a pinned path (N4) | 0 (N1: all three files present; N4: script exit 1, directory kept) | 22:44:36 | `n1-adhoc-S7f.log` |
| 18 | `git status --porcelain` plus a scan for fetched bytes in the repo | 0 | 22:44:37 | `status-after-S7f.log` |
| 19 | `sha256sum -c` again; `git diff --quiet -- Cargo.lock` | 0 | 22:44:53 | `lock-after-S7f.log` |
| 20 | Scan of the session scratchpad for files with a pinned SHA-256, after the Verifier removed its own copies of this run | 0 ("none") | 22:45:21 | `scratch-scan-S7f.log` |

### Test counts (row 3)
- Engine (`sik-ce-*`): 45 passed.
- Harness (`sik-zkd-*`): 143 passed, 7 ignored.
- Total 188 passed, 0 failed, 7 ignored.
- New with S7 and run by default: `forgery_pins` 7, `fetch_forgery_script` 5, `fetch_forgery_scratch_kit` 10.
- Ignored in rows 2 and 3:
  - `fetch_forgery_script`: `..._genuine_copy_exits_0`, `..._one_missing_file_exits_1`, `..._swapped_files_exit_1`, `..._tampered_cache_is_rechecked`, `..._tampered_copy_exits_1_and_is_never_left_usable` (need the genuine artefact). All 5 passed in row 4.
  - `zkd-driver` `tests/native.rs`: `native_all_prove_and_verify_both_flavours`, `native_all_vks_reproduce_the_committed_keys` (need NARGO, BB and the OZ checkout). **Not run.**
- Row 4 took its genuine bytes from the repo's default cache (`.cache/.../forgery/forged/`, written by an earlier Verifier fetch with an earlier version of the script); the test checks each against the pinned SHA-256 before use.
- `pins check` (row 5): the pins file lists 4 active ids (`nethermind_main`, `nethermind_pr38`, `nethermind_pr38_vulnerable`, `perch_zk`).

### Network fetch and tamper check (rows 7 to 9, 18, 20)
- Run under approvals A2 and A3 as recorded in `CONTRACT.md`. The script printed three source URLs, all `https://raw.githubusercontent.com/indextree/rs-soroban-ultrahonk/5c0329ce09da3ff72efc86c5b3b6599d7ae4745a/forgery/forged/{proof,public_inputs,vk}`. No separate network capture was made.
- SHA-256 of the three downloaded files (full values in the log): proof `23663f19...96c5`, public_inputs `9267d3db...6ed2`, vk `d3acde72...7fc1`, equal to the pins.
- Tamper: in each case the script exited 1, named the failing path, the tampered hash was not in that scratch cache, and the two good files were placed. The final message is "one or more pinned files could not be placed and verified (see the messages above); do not use this cache until a run exits 0".
- Repo scan (row 18): none of 239 tracked or untracked-unignored files has a pinned SHA-256; the three pinned git blob ids are absent from this repository's object database; no match among files of the three exact sizes outside `.cache` (`.git` and `node_modules` skipped); the 6 files under `.cache` are ignored and none is tracked. The 6 are two copies in two layouts (`forgery/forged/` and `forged/`, REVIEW-S7 R13).
- The commands run hashed and copied the artefact bytes; none of them executes or verifies them.

### `cargo audit` (row 12)
Exit 1 on all four adapter lockfiles: RUSTSEC-2026-0387 (`crypto-bigint` 0.5.5, vulnerability), RUSTSEC-2024-0436 (`paste`, unmaintained), `pin-project-lite` 0.2.17 yanked. `Cargo.lock` and `adapters/` are unchanged against HEAD (row 6). The advisory database was not refreshed.

### Red runs (before implementation); read from the logs, not re-run
S7 (`red-S7.log`, started 2026-12-04T09:15:27Z, SHA-256 `155bb779...3e00`):
- `forgery_pins`: 0 passed, 7 failed (exit 101): the pins file did not exist, and SPEC 2.4 "demonstrated against" was still PROVISIONAL.
- `fetch_forgery_script --include-ignored`: 0 passed, 10 failed (exit 101): the script did not exist. Default run: 5 failed, 5 ignored.
- The targets compiled; the failures are assertion panics. The two test-file hashes in the log equal `tests.lock`.
- The log's "Test validation" block (a throwaway reference script passes; weakened variants fail) has **no recorded command output**. It is a statement, not a run on record.

S7 fix round (`red-S7fix.log`, 2026-12-05T22:04:54Z, SHA-256 `f13e8cbd...781a`):
- `fetch_forgery_scratch_kit` against the script before the fix (SHA-256 `2222fa37...78ed`): 7 passed, 3 failed (exit 101).
- Failed: `r4_symlinked_directory_below_cache_root_exit_1`, `r5_symlink_at_pinned_path_is_replaced_by_a_verified_file`, `r5_symlink_at_pinned_path_is_not_accepted_as_cached` (symlinks followed or accepted). The target compiled.
- Passed at red: the R1, R2, R3 tests and `r4_cache_root_through_a_symlink_is_allowed`. They are added coverage, not evidence of a fix.
- The log does not record the hash of the new test file. Its mtime (22:04:42Z) is before the red start and its hash is in `tests.lock`.
- The 3 red tests pass in rows 2 and 3.

`tests.lock`: the diff against HEAD adds 3 lines and changes none.

### Reviews and claims audit: what is on record
- `REVIEW-S7.md` holds the S7 spec and security reviews and, appended, the fix-round re-review. That re-review is labelled **security** only; no spec re-review of the fix round is recorded.
- `REVIEW-claims.md` holds the claims audit (K1 to K8). It records the Lead handling K2, K3, K5, K6 and K8. It records no disposition for K1 or K4. K7 is handled by this rewrite.
- Both files were last saved 2026-12-05T22:35:26Z. The script (22:37:26Z), the pins file (22:37:05Z), `SPEC.md` (22:39:58Z) and `UPSTREAM-FACTS.md` (22:40:22Z) were edited after that. **Those edits were not re-reviewed and not re-audited.**
- K7 names no sentences. In this rewrite the Verifier removed or narrowed: statements with no recorded run (that nothing fetched was printed or opened, that scratch copies were removed), "the log shows exactly three requests" (it shows what the script printed), the unrecorded verifier count, and the earlier tree's runs.

### Hand-off claims compared with runs
There is no separate Implementer hand-off file.

| Claim | Recorded run | Result |
|---|---|---|
| `forgery_pins` 7 passed, `fetch_forgery_script` 10 passed with ignored, `tests.lock` OK | rows 1, 3, 4 | matches |
| REVIEW-S7 re-review: "10 + 5 passed (5 ignored)" | row 3 | counts match on this tree; the reviewer's own run is not on record |
| R1 to R3 tests added; the R1 tests fail without the SHA-256 check | rows 3, 15 | matches for the three mutants |
| R4, R5 fixed | `red-S7fix.log`, rows 2 and 3 | the three formerly red tests pass |
| R8: `curl -q`, timeouts, no redirects | none beyond row 7 | present in the code as read; **no run covers a redirect, non-200 reply, timeout, size cap or curlrc** |
| R9: stale temp files removed, `CDPATH` handled; N1, N4 fixed | rows 16, 17 | current behaviour as claimed in those cases; **no locked test**, and not run against the earlier script |
| SPEC 2.4 and `UPSTREAM-FACTS.md` git facts: three blobs, only `2b6a8eb9` in the path history, parent of `d9de33cf`, `f52bb4eb` subject, ancestry, 57 files, source diff stat, `REPORT.md` and `FORGERY.md` hashes, `REPORT.md` names `de1dfa7` | row 13 | matches; no path under `forgery/` is changed by `f52bb4eb` |
| Upstream's commit message says `UltraHonkVerifier::verify` accepts the proof and that `forgery_test` asserts it; test `forged_zk_proof_verifies` | row 14 | the message and function name match; the test was not run |
| `FORGERY.md` "names no hash"; the listed tail of `f52bb4eb`'s files | none | **not checked** by the Verifier |
| Test author's S7 validation against a reference script | none | **unbacked** |

### Findings for the Lead (no code or test changed)
1. **Review and audit do not cover the final tree.** The edits listed above came after them, and the fix round has no recorded spec re-review. ENGINEERING section 5 asks for both reviews closed and a clean claims audit.
2. **SPEC 2.4 and `UPSTREAM-FACTS.md` disagree about `f52bb4eb`.** SPEC 2.4 says "The commit's file list was not recorded", and so does one bullet of the addendum; a later bullet of the same addendum records the file count (57) and part of the list.
3. **AC8's later grep will hit locked test files.** `git grep --untracked` finds the artefact SHA-256 values in `crates/zkd-cli/tests/fetch_forgery_script.rs` and `crates/zkd-core/tests/forgery_pins.rs`, which AC8 does not list as allowed places. Needs a contract clarification before S8c.

### Not run, and why
- Full adapter build and probe Wasm SHA-256s (`build-adapters.sh` without `--check`): `adapters/` is unchanged, and the disk is nearly full (7.4 GB free).
- `"$BB" --version`, `zkd circuits reproduce-vks`, `cargo test -p sik-zkd-driver -- --ignored`: need the toolchain, OZ checkout and CRS (D4, step S11). The patched profile moved to M3b.
- `zkd run`, `jq '.regressions'`: the regression family does not exist yet (S8a, S8b); runs are S11. **Nothing has verified the artefact against any verifier.**
- `zkd forgery replay --private`: the command does not exist yet (S8c).
- `zkd forgery fetch` (SPEC section 9): not implemented and no step owns it (R10).
- `cargo mutants`: step S12.
- The 2026-11-08 sha256 manifest before and after, as an S10/S11 step: only `git diff HEAD -- reports` was checked.
- `scripts/check-claims.sh` does not exist; the Verifier did not repeat the claims audit.
- A real network download into the repo's default cache with the final script: row 7 downloaded into scratch, row 9 only re-hashed cached files.
- Network failure paths of the script (404, redirect, timeout, oversize, TLS failure): no server to provoke them and no test seam.
- macOS or BSD tools; a clean checkout; a second machine; CI.
- Upstream licence re-read; the state of the fork on GitHub beyond the three downloads.
- The red runs and the reviews were not repeated.

### What a green result here does not establish
- Anything about any verifier. No proof was verified. This is no soundness, zero-knowledge, audit or "no forgery found" evidence. G-ZK stays closed.
- That the pinned bytes are a forgery, or accepted by `de1dfa75`. That they are upstream's forged proof rests on upstream's statements; acceptance is left to S11.
- That the pins are right in themselves. A SHA-256 match shows the bytes served at that rev today equal the recorded values, not what they contain.
- That the fetch will keep working: one download on one day. The upstream PR is closed and the fork can change or disappear.
- That the script is safe against a hostile local user. `--source` has no size cap, `--cache` accepts a tracked folder, deep JSON gives a traceback (R12), and concurrent changes to the cache are not handled or tested (N2).
- That the pins cannot be changed: the script trusts the committed `forgeries.json`.
- That later Rust code reads `forgeries.json` as strictly, hands verifiers the same bytes that were hashed (R11), or fails on a missing cached file (N1b). All carried to S8b.
- That the kit as a whole never reads or runs upstream's forging material. Cargo's git checkout holds it; the byte scan looks only for the three pinned files, and the rest of SPEC 2.4's statement rests on review.
- That curl flags, the status check, stale cleanup, `CDPATH` handling and the owner/rev/repo parser rules are protected against regression: no locked test (N5).
- That the mutation check is complete: three hand-made mutants of the two hash comparisons only.
- That the ticket is complete: S2 and S7 have sections here; S8a to S12 remain. The ticket is not marked done.
