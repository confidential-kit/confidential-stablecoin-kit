<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-003

Later steps append their own "Step Sn" sections below. This file holds four sections: "Step S2", "Step S7 and its fix round", "Step S8a and its fix round" and "Step S8a, fix round 2 (re-verify)". Each section describes the tree of its own date, not the current one.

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

## Step S8a and its fix round (schema /3, AC9)

Written by the Verifier. It describes one tree, the one below. The runs are the `*-S8af.log` files in `work/CSK-003/logs/` (git-ignored). The older `check-S8a.log`, `test-S8a.log`, `lock-S8a.log` and `tree-before-S8a.log` (2026-12-06, about 01:00Z) come from an earlier tree and are not used as evidence here. Their code outside `work/` has the same content hash as this tree (`a5ac9213...45df`); `work/CSK-003/REVIEW-claims.md` changed after them. `red-S8a.log` and `red-S8afix.log` are the Test author's red runs; they are read below, not re-run. The glob `*S8af*` also matches `red-S8afix.log`, which is not a Verifier run. The helper scripts used are copied to `work/CSK-003/logs/s8af-scripts/`. The note at the top of this file ("This file holds steps S2 and S7") predates this section; the Verifier only appended.

### Tree and times
- HEAD `176067ccd8236c17982a6e3b7b20163a4f1a60a6` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain`, the same before and after the runs:
```
 M crates/zkd-cli/src/runcmd.rs
 M crates/zkd-core/src/matrix.rs
 M crates/zkd-core/src/profile.rs
 M crates/zkd-core/src/verifier.rs
 M crates/zkd-report/src/lib.rs
 M schemas/zk-diff-harness/result-matrix.schema.json
 M work/CSK-003/CONTRACT.md
 M work/CSK-003/REVIEW-claims.md
 M work/CSK-003/tests.lock
?? crates/zkd-core/tests/strict_id_parsing.rs
?? crates/zkd-report/tests/
?? work/CSK-003/REVIEW-S8a.md
```
- Content hash: sha256 over the sorted `sha256sum` list of tracked plus untracked-unignored files, excluding this file: `3e24049be82957d75b2bb45443fb593461f50eeacc9a9ed452ab32a0eca23a53`; excluding all of `work/`: `a5ac9213031795f9befb5f1c888db46f73adbb0f1703e57e0c46ef55dc3845df`. Same values in `tree-before-S8af.log` and `tree-after-S8af.log`, and the per-file hashes of the changed files are identical in both. `EVIDENCE.md` itself was `d39a0033...78b4` before this section was appended.
- SHA-256 of the changed code and test files:

| File | SHA-256 |
|---|---|
| `crates/zkd-cli/src/runcmd.rs` | `725415e977b3805831a44cd7a779366ee15c66b3e4a72b1e8623e767ef2de0a8` |
| `crates/zkd-core/src/matrix.rs` | `221455b52a1b99f570d00f851b310d8f4b473047c3520236a62938914476927b` |
| `crates/zkd-core/src/profile.rs` | `31e03e1ed9d8bd069fd43117dfd1a70b15054b739ff645c8de963bdda3595330` |
| `crates/zkd-core/src/verifier.rs` | `22f3d94122ba6294a482ef1dd828bed0aeb7355b3f73a0ee4f51ba02dbba6b31` |
| `crates/zkd-report/src/lib.rs` | `1a97c01475df1781163dfd7f381df8e60c50b2ac89339b256e6b6047b1df0ed9` |
| `schemas/zk-diff-harness/result-matrix.schema.json` | `41562528e350bb63d907d9993074e334aeb227f402b4b6e29f22b8a3f9047143` |
| `crates/zkd-report/tests/matrix_v3.rs` (locked) | `12768f108c8b824d4dd38b4dbf4d513d7866fcaa48876d5eaccd60f73880687c` |
| `crates/zkd-report/tests/matrix_v3_refusals.rs` (locked) | `6e0a4a3236fad7d5856e0aae6603c0b6002f94704a385e21eacdbe4b70072afe` |
| `crates/zkd-core/tests/strict_id_parsing.rs` (locked) | `65d60bc25d786b174ae159003ece034b39f9b8ccb5fa4143b69fe50f8a69a34f` |
| `work/CSK-003/tests.lock` | `5ed94c97023a94119d9c60d1c584cf2e0a517787252321bdee1c3b20ab74bfc1` |

- Last edit before the runs: outside `work/`, 2026-12-06T00:56:08Z (`crates/zkd-report/src/lib.rs`); inside `work/` (this file aside), 2026-12-06T01:01:19Z (`REVIEW-claims.md`). `check.sh` rewrote the two engine vector files during row 2 (mtime 2026-12-07T13:16:55Z) with unchanged content; the content hashes above did not change.
- Verifier runs: 2026-12-07T13:15:49Z to 13:21:54Z, then `status-final-S8af.log` after this section was written. All times UTC.

All runs used `set -o pipefail`. Each log starts with its start time, HEAD and command and ends with its exit code.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Log |
|---|---|---|---|---|
| 0 | Tree identity before the runs (`s8af-scripts/tree.sh`) | 0 | 13:15:49 | `tree-before-S8af.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (16 files OK) | 13:16:00 | `lock-S8af.log` |
| 2 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed"; fmt, clippy `-D warnings`, workspace tests 209 passed, 0 failed, 7 ignored; pins check; engine ticket ids, claims, vector regeneration and schema; `cargo check --locked` on 4 adapters) | 13:16:00 | `check-S8af.log` |
| 3 | `cargo test --offline --workspace` | 0 (209 passed, 0 failed, 7 ignored) | 13:17:05 | `test-S8af.log` |
| 4a | `cargo test --offline -p sik-zkd-report` (the AC9 check) | 0 (23 passed: 5 in-crate, 11 `matrix_v3`, 7 `matrix_v3_refusals`; 0 failed, 0 ignored) | 13:17:44 | `report-tests-S8af.log` |
| 4b | `cargo test --offline -p sik-zkd-core --test strict_id_parsing` | 0 (3 passed, 0 failed) | 13:17:48 | `strict-id-S8af.log` |
| 5 | `cargo run -q -p sik-zkd-cli -- pins check`, then a listing of the active ids | 0 ("pins: adapters agree with pins/zk-diff-harness/verifiers.json"; 4 active ids: `nethermind_main`, `nethermind_pr38`, `nethermind_pr38_vulnerable`, `perch_zk`) | 13:17:56 | `pins-check-S8af.log` |
| 6 | `git diff --exit-code HEAD -- Cargo.lock`; same for `adapters` and every `Cargo.toml`; sha256 of `Cargo.lock` at HEAD and in the tree | 0 (unchanged; both `c7cb9e31...dbd4a`) | 13:19:39 | `cargo-lock-S8af.log` |
| 7 | `git diff --exit-code HEAD -- crates/zkd-core/src/lib.rs`; `EVIDENCE_NOTICE` and `G_ZK_STATUS` extracted from HEAD and from the tree and `cmp`'d; `git diff --exit-code HEAD -- reports` | 0 (lib.rs unchanged; extracts identical, both `80cf06ab...7df1`; constants defined only in `zkd-core/src/lib.rs`; `reports/` unchanged) | 13:19:40 | `notice-S8af.log` |
| 8 | Extra: `zkd report` (not `zkd run`) on the historical `/2` file and on 7 synthetic matrices built from it, output under the session scratchpad | wrapper 0; per-input exits listed below | 13:19:08 | `report-cli-S8af.log` (first attempt with a Verifier input error: `report-cli-attempt1-S8af.log`) |
| 9 | Extra: the schema file checked as Draft 2020-12 with `jsonschema`, and the row-8 inputs validated against it | 0 | 13:21:33 | `schema-S8af.log` |
| 10 | `CARGO_NET_OFFLINE=true bash scripts/zk-diff-harness/build-adapters.sh --check` (contract evidence list) | 0 (4 adapters) | 13:20:06 | `build-adapters-check-S8af.log` |
| 11 | `cargo audit --no-fetch --stale` on the 4 adapter lockfiles (contract "Carried from reviews") | **1** (see below) | 13:20:46 | `audit-S8af.log` |
| 12 | Extra: `cargo audit --no-fetch --stale --file Cargo.lock` (root) | **1** (see below) | 13:21:06 | `audit-root-S8af.log` |
| 13 | Tree identity after the runs, plus `git status --porcelain --ignored -- work/` | 0 (identical to row 0 apart from the vector-file mtimes) | 13:21:14 | `tree-after-S8af.log` |

`pins-check-S8af.log` was written twice: the first run (13:17:49Z, exit 0) listed the top-level keys of the pins file instead of the active ids because of a Verifier script error; the log on disk is the second run. Row 9 ran after row 13; it only reads files and wrote nothing outside the scratchpad and its log, and `status-final-S8af.log` repeats the tree check after it.

### Test counts (row 3; row 2's run inside `check.sh` gives the same per-target counts)
- Engine (`sik-ce-*`): 45 passed (`sik_ce_bench` 1, `sik_ce_client` 15, `sik_ce_contract` 9, `sik_ce_crypto` 17, `sik_ce_testvectors` 3).
- Harness (`sik-zkd-*`): 164 passed, 7 ignored.
  - `sik-zkd-cli`: `zkd` unit 9, `fetch_forgery_scratch_kit` 10, `fetch_forgery_script` 5 (5 ignored), `notice` 2, `run_default_verifiers` 4, `scratch_defaults` 4, `vulnerable_control_cli` 5.
  - `sik-zkd-core`: unit 17, `expectation_table_spec` 3, `forgery_pins` 7, `prover_profile` 9, **`strict_id_parsing` 3 (new)**, `vulnerable_control_id` 6.
  - `sik-zkd-driver`: unit 20, `native` 0 (2 ignored), `scratch_paths` 3.
  - `sik-zkd-harness`: unit 23, `vulnerable_control_plan` 2.
  - `sik-zkd-report`: unit 5, **`matrix_v3` 11 (new)**, **`matrix_v3_refusals` 7 (new)**.
  - `sik-zkd-verifiers`: unit 9.
- Total 209 passed, 0 failed, 7 ignored. AC15 floor (81 passed, 0 failed): met. Against S7f (188 passed): +21, exactly the three new test files (3 + 11 + 7); the unit counts of `sik-zkd-core` (17) and `sik-zkd-report` (5) are the same as in `test-S7f.log`.
- Ignored, not run: `fetch_forgery_script` `..._genuine_copy_exits_0`, `..._one_missing_file_exits_1`, `..._swapped_files_exit_1`, `..._tampered_cache_is_rechecked`, `..._tampered_copy_exits_1_and_is_never_left_usable` (need the genuine artefact; last run in S7f row 4); `zkd-driver` `native.rs` `native_all_prove_and_verify_both_flavours`, `native_all_vks_reproduce_the_committed_keys` (need nargo, bb and the OZ checkout).

### New tests in this step and what each guards
All three files are in `tests.lock` (diff against HEAD: 3 lines appended, none changed). None of them runs a verifier, an adapter or `zkd run`; they call the library (`serde_json` into `ResultMatrix`, `to_markdown`, `to_json`) and `sha256sum`. Regression-row values are synthetic; `artefact_sha256` is a placeholder (`5a` x 32), not the artefact hash.

`crates/zkd-report/tests/matrix_v3.rs` (S8a, AC9):
- `..._schema_title_const_and_code_version_are_v3`: schema title, `schema` const and `MATRIX_SCHEMA_VERSION` all say `/3` (C15, C9).
- `..._schema_required_lists_match_serialised_v3_keys`: every `required` list equals the keys `to_json` writes; the regression row is exactly the 10 SPEC 3.4 fields, closed, no `oracle_verdict` (C9). This is AC9's "schema `required` sync test".
- `..._schema_prover_profile_is_the_stock_profile_enum`: `prover_profile` enum is `oz`, `nethermind` only (M3b value absent).
- `..._schema_verifier_enum_is_known_ids_in_every_row_type`: the verifier enum in every row type equals the known ids, including `nethermind_pr38_vulnerable`.
- `..._v3_round_trips_profile_and_regression_rows`: profile and rows survive `matrix.json` to `report.json` unchanged (C7).
- `..._v3_header_prover_profile_parses_from_a_string_only` and `..._row_verifier_ids_parse_from_strings_only`: `{"oz":null}` and similar shapes refused in the header and rows (C10).
- `..._v3_requires_a_regressions_array`: a `/3` file without `regressions` is refused, not read as `[]`.
- `..._v3_report_names_its_prover_profile`, `..._v3_report_lists_each_regression_row`: `report.md` names the profile and shows one line per row (C15, C7).
- `..._historical_v2_run_is_unchanged_and_still_renders`: the 2026-11-08 run's four files keep their SHA-256s; its `/2` matrix renders, keeps every value, invents no profile or rows. This is AC9's "`/2` render test".

`crates/zkd-core/tests/strict_id_parsing.rs` (S8a, carried line "parse profile and verifier ids from strings only"):
- `..._prover_profile_deserialises_from_a_json_string_only`, `..._verifier_id_deserialises_from_a_json_string_only`, `..._ids_from_text_refuse_the_one_key_object_form`: every id against null, bool, number, array, objects and near-miss strings, at the type level, so the adapter `info.verifier` and pins paths are covered too (C10, C15).

`crates/zkd-report/tests/matrix_v3_refusals.rs` (fix round, REVIEW-S8a A1 to A4):
- `..._a1_regression_row_strings_cannot_change_report_md_structure` (A1): payloads in `artefact_id`, `artefact_sha256`, `source_rev`, `detail` (LF, CRLF, CR, heading, list, quote, rule, `|`, `<!--`, backticks) do not add lines, cells, comments or code-span changes to `report.md`; `report.json` keeps the value (C10, C7).
- `..._a2_regression_row_expected_none_is_refused` (A2): `expected: "none"` refused in a row; a cell may still expect `none`.
- `..._a2_regression_row_missing_a_field_is_refused_explicit_null_is_not` (A2): each of the 10 fields missing is refused, including the nullable three; explicit `null` stays valid and is written back as `null`.
- `..._a3_empty_regressions_says_no_rows_without_claiming_a_run` (A3): with `regressions: []` the added lines say the file has no rows and use none of "run", "passed", "clean", "found", etc.
- `..._a4_v2_file_with_v3_only_values_is_refused`, `..._a4_unknown_schema_is_refused`, `..._a4_changed_notice_or_gate_status_is_refused_by_both_renderers` (A4): coverage of refusal branches. These three passed at red (see below), so they are added coverage, not evidence of a fix.

### `zkd report` on real and synthetic files (rows 8, 9)
Inputs are made by `s8af-scripts/mk_inputs.py` from `reports/zk-diff-harness/latest/matrix.json`; outputs go to the session scratchpad. Nothing was written under `reports/` (`git status --porcelain -- reports` empty).

| Input | `zkd report` exit | What the output shows | Schema (row 9) |
|---|---|---|---|
| historical `/2` file | 0 | `report.json` byte-identical to the committed `report.json`; `report.md` differs from the committed one in 5 lines (it was made by older code), says "Prover profile: not recorded (a `zkd-result-matrix/2` file predates prover profiles)" and "No regression rows: a `zkd-result-matrix/2` file predates the regression family." | invalid against `/3` (no `/2` schema is kept; expected) |
| `/3`, profile `oz`, 2 rows, one `detail` holding a newline, `# `, `|`, `<!--` and a backtick | 0 | profile line "`oz`"; each row on one table line; the detail is rendered with `\#`, `\|`, `\<\!--` and an escaped backtick; no line starts with `# INJHEAD`; `report.json` keeps the detail unchanged | valid |
| `/3` with `regressions: []` | 0 | "This matrix file has no regression rows." | valid |
| row with `expected: "none"` | 1 | "a regression row expects `accept` or `reject`, not `none`" | invalid |
| row without `memory_bytes` | 1 | "missing field `memory_bytes`" | invalid |
| `schema: zkd-result-matrix/9` | 1 | "invalid input: unknown schema zkd-result-matrix/9" | invalid |
| `/2` with `regressions: []` | 1 | "invalid input: zkd-result-matrix/2: has no prover_profile or regressions" | invalid |
| `/3`, a violating cell whose `detail` is `A14X` + newline + `# A14HEAD` | 0 | **the Violations table line breaks and `report.md` gains the line `# A14HEAD \|`** (REVIEW-S8a A14, owned by S10) | valid |

The first attempt (`report-cli-attempt1-S8af.log`) used `"InvalidInput"` and `"Other"` for `reject_kind`; the reader refused them ("unknown variant ... expected one of `vk_load`, `invalid_input`, ..."). That was the Verifier's input error, corrected to snake case in the second run.

### `cargo audit` (rows 11, 12)
Exit 1 on all four adapter lockfiles and on the root `Cargo.lock`. All lockfiles are unchanged against HEAD (row 6). The local advisory database was refreshed since S7f by something other than this Verifier (git head `c3bc49d6`, 2026-12-07T10:18:22+01:00; 1,626 advisories); the Verifier used `--no-fetch`. Found in each of the five lockfiles:
- vulnerabilities (5): RUSTSEC-2026-0387 `crypto-bigint` 0.5.5 (timing); RUSTSEC-2026-0620 `curve25519-dalek` 4.1.3 and 5.0.0 (AVX-512 scalar multiplication bug); RUSTSEC-2026-0649 and RUSTSEC-2026-0650 `serde_json` 1.0.154 ("Deserializing RawValue from Map skips JSON validation"; "Parsing Value from untrusted input can overflow stack");
- warnings: `chrono` 0.4.45 and `paste` 1.0.15 unmaintained; `heapless` 0.8.0 unsound (RUSTSEC-2026-0574 to 0582); `pin-project-lite` 0.2.17 yanked.

S7f recorded only `crypto-bigint`, `paste` and the yank. The new entries come from the database refresh, not from this step. The root `serde_json` is the parser `zkd report` uses on matrix files.

### Red runs (before implementation); read from the logs, not re-run
S8a (`red-S8a.log`, started 2026-12-05T23:30:31Z, SHA-256 `d95e26e2...7ae3`):
- `cargo test -p sik-zkd-report`: in-crate 5 passed; `matrix_v3` 0 passed, 11 failed (exit 101). `strict_id_parsing`: 0 passed, 3 failed (exit 101).
- The targets compiled; the failures are assertion panics (for example "schema title, left: `zkd-result-matrix/2`").
- The log records no SHA-256 of the two test files; their hashes are in `tests.lock`.
- The log's clippy section says its output was "copied from a run on the same, already formatted files about one minute before this log was rewritten". That section is a copy, not a run recorded in place.

Fix round (`red-S8afix.log`, started 2026-12-06T00:42:53Z, SHA-256 `fdd21b7b...057a`):
- Records the new file's SHA-256 `6e0a4a32...afe`, equal to `tests.lock`. fmt and clippy exit 0.
- In-crate 5 and `matrix_v3` 11 passed (on the pre-fix S8a code). `matrix_v3_refusals`: 3 passed, 4 failed. Failed: A1, both A2 tests, A3 (assertion panics; for example a `\|` payload adding a twelfth table cell, `<!--` left unescaped). Passed at red: the three A4 tests.
- All 7 pass in rows 2, 3 and 4a.

### Reviews and claims audit: what is on record
- `REVIEW-S8a.md` (Lead's condensed record of the spec and security reviews, saved 2026-12-06T00:59:35Z) ends: "The fix-round code was not re-reviewed by a fresh reviewer."
- `REVIEW-claims.md` holds an S8a claims audit (C1 to C7), all deferred to S8b, S9 or S10. It says no tests were run by the auditor.

### Hand-off claims compared with runs
There is no separate Implementer hand-off file. The claims are taken from the Lead's request, `REVIEW-S8a.md` and the code comments.

| Claim | Recorded run | Result |
|---|---|---|
| Schema moves to `zkd-result-matrix/3` with `prover_profile` and `regressions[]` rows; required lists match the serialised keys | rows 3, 4a (`matrix_v3` schema tests), 9 | matches |
| `zkd report` still renders the historical `/2` file (AC9) | 4a (`..._historical_v2_...`), 8 | matches; the CLI's `report.json` equals the committed one; `report.md` differs in 5 lines from the committed one made by older code |
| `zkd report` reads `/3` | 4a, 8 | matches |
| Ids parse from strings only (`{"oz":null}` refused) | 4a, 4b | matches for `ProverProfile` and `VerifierId`; other enums are A10, not claimed |
| A1: regression row strings escaped in `report.md` | 4a (a1), 8 | matches for the tested payloads |
| A2: `expected` refuses `none`; rows need `reject_kind`, `cpu_instructions`, `memory_bytes`; explicit `null` accepted | 4a (two a2 tests), 8, 9 | matches |
| A3: empty-regressions wording | 4a (a3), 8 | matches ("This matrix file has no regression rows.") |
| A4: rejection tests for the `/2` refusal branch, unknown schema, changed notice or gate status | 4a (three a4 tests), 8 | tests exist and pass; they passed at red too |
| Only one constructor line in the unlocked in-crate `schema_sync` test changed, no assertion weakened | `git diff HEAD -- crates/zkd-report/src/lib.rs` (read, hunk `@@ -514 +628,6`) | matches: `ResultMatrix::new(...)` became `ResultMatrix::for_profile(..., ProverProfile::Oz)`; `new` now builds a `/2` document, so the change is needed for a `/3` sync check. `schema_sync` no longer exercises a `/2` document; `matrix_v3` covers `/2` rendering |
| `tests.lock` grows by 3 lines, none changed | `git diff HEAD -- work/CSK-003/tests.lock`, row 1 | matches |
| `EVIDENCE_NOTICE`, `G_ZK_STATUS`, `reports/`, root `Cargo.lock` unchanged | rows 6, 7 | matches |
| A14 (fix-round implementer): the same injection exists in the Violations table | row 8 | **confirmed**: a cell `detail` with a newline produces a heading line in `report.md` |
| A15: a backslash in a code-span field shows doubled on GitHub; `report.json` keeps the exact value | 4a (a1 checks `report.json`) | `report.json` part matches; GitHub rendering **not checked** |
| A5: `runcmd.rs` profile wiring is correct as read | none | **unbacked by any run**: no test covers it and `zkd run` is forbidden before S9 |
| REVIEW-S8a "No scope breach found" | none | not re-checked by the Verifier beyond the file list above |

### Findings for the Lead (no code or test changed)
1. **The fix round has no fresh review** (`REVIEW-S8a.md`, last line). ENGINEERING section 5 asks for both reviews closed. The claims audit lists 7 open items, none fixed in S8a.
2. **A14 is real on this tree** (row 8): a cell `detail` containing a newline breaks the Violations table and adds a Markdown heading to `report.md`. Owned by S10 per `REVIEW-S8a.md`; it matters as soon as any adapter `detail` reaches a report.
3. **New advisories against unchanged lockfiles** (rows 11, 12): `serde_json` 1.0.154 (RUSTSEC-2026-0649, -0650) in the root lockfile used by `zkd report`, and `curve25519-dalek` (RUSTSEC-2026-0620) in the root and adapter lockfiles. Not introduced by S8a; a dependency change needs a contract line and the user's approval (ENGINEERING section 7).
4. **Carried line "S8a / S10: the verifier record carries its pins `role`, the report renders it"**: the S8a diff adds no `role` field (no added line containing `role` in `git diff HEAD -- crates schemas`). `REVIEW-S8a.md` A9 moves known-vulnerable marking to S10; the contract line still names S8a.
5. **`schema_sync` no longer exercises a `/2` document** (see the claims table). Not a weakened assertion, but the in-crate test now covers `/3` only.
6. The historical `/2` file does not validate against the shipped schema (row 9), because only the `/3` schema is kept. Expected under AC9 as written; SPEC 3.4 (A13) still says the file defines `/2`.

### Not run, and why
- `zkd run` (any profile), `jq '.regressions'` on a run: forbidden before S9 by the contract ("No `zkd run` before S9 lands"); also no writer of regression rows exists yet (S8b).
- Any verifier adapter against any proof, and the forgery replay (`zkd forgery replay --private`): not part of S8a; the replay command does not exist yet (S8c). **Nothing in this step verified any proof or any artefact.**
- Anything on the network: not needed; all cargo commands ran offline, and `cargo audit` used `--no-fetch`.
- `fetch-forgery.sh` and the 5 ignored `fetch_forgery_script` tests: S7 material, unchanged in this step.
- `"$BB" --version`, `zkd circuits reproduce-vks`, `cargo test -p sik-zkd-driver -- --ignored`: need the toolchain, OZ checkout and CRS (S11); the patched profile moved to M3b.
- Full adapter builds and probe Wasm SHA-256s: `adapters/` unchanged against HEAD; only `--check` (row 10).
- `cargo mutants`: step S12.
- The 2026-11-08 sha256 manifest as a before/after step: only `git diff HEAD -- reports` (row 7) and the hashes in `matrix_v3`.
- `scripts/check-claims.sh` does not exist; the Verifier did not repeat the claims audit.
- GitHub rendering of `report.md` (A15).
- A test of the `runcmd.rs` profile wiring (A5): none exists, and running it needs `zkd run`.
- Fuzzing the reader (C12, M12), deeply nested JSON against the `serde_json` advisory, and the `budget.rs` overflow (A11).
- A clean checkout, a second machine, macOS or BSD tools, CI.
- The red runs and the reviews were not repeated.

### What a green result here does not establish
- Anything about any verifier, any proof or the PR #38 artefact. No proof was verified. This is no soundness, zero-knowledge, audit or "no forgery found" evidence. G-ZK stays closed.
- That regression rows are right. No code writes them yet; the rows here are hand-made. A row whose verdict differs from its expectation is not a violation yet (A6, S8b), and its expected value, artefact id, hash and rev are not checked against the pins (S8b).
- That `report.md` is safe to publish. Only regression-row strings are escaped, and only for the payloads tested; the Violations table and verifier record strings are not (A14, confirmed in row 8). The escaping model in the test is small, not a full Markdown parser; GitHub-specific linking (mentions) is not covered (claims audit C5).
- That `zkd report` keeps unpublished verifiers out: it renders a row for any verifier (A7, S8b).
- That the known-vulnerable control is marked or kept out of the counts (A9, S10).
- That `zkd run` writes a correct `/3` header: the profile wiring in `runcmd.rs` is untested (A5).
- That all verdict-deciding enums parse strictly: only `ProverProfile` and `VerifierId` are tested; `Verdict`, `Expectation`, `RejectKind`, case, circuit and flavour still accept `{"x":null}` per A10 (not re-checked here).
- That the reader is robust against hostile files: no fuzzing, and the root `serde_json` has two open advisories (row 12).
- That the ticket or AC9 as a whole is complete: S8b to S12 remain, and the fix round has no fresh review. The ticket is not marked done.

## Step S8a, fix round 2 (re-verify)

Written by the Verifier. It covers the tree after fix round 2 (REVIEW-S8a B1, B2: the new locked coverage test `crates/zkd-report/tests/matrix_v3_guards.rs`). The runs are the `*-S8ag2.log` files in `work/CSK-003/logs/` (git-ignored); the helper scripts are copied to `work/CSK-003/logs/s8ag2-scripts/`. `guards-S8ag.log` and `guards-mutants-S8ag.log` are the Test author's logs, read below and not counted as Verifier runs. The only edit the Verifier made outside this section is the header line at the top of this file, which used to say it "holds steps S2 and S7"; it now lists the four sections.

### Tree and times
- HEAD `176067ccd8236c17982a6e3b7b20163a4f1a60a6` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain` was the same before and after the runs. It equals the S8af list plus ` M work/CSK-003/EVIDENCE.md`; the new test file sits inside the already untracked `crates/zkd-report/tests/`.
- Content hashes (same method as S8af: sha256 over the sorted `sha256sum` list of tracked plus untracked-unignored files):

| Scope | S8af | This run (before and after, identical) |
|---|---|---|
| everything except this file | `3e24049b...3a53` | `0ce57c64040e8e5a0f92e0129be364c7c5190e734fd1a9deb1a3edeac8d777e5` |
| everything outside `work/` | `a5ac9213...45df` | `4ed672e9b9391ad8ee941f250df822407f1617d722eff6d51009bb4c64785991` |
| outside `work/`, without `crates/zkd-report/tests/matrix_v3_guards.rs` | `a5ac9213...45df` | **`a5ac9213031795f9befb5f1c888db46f73adbb0f1703e57e0c46ef55dc3845df`** (equal) |

- **Production code is unchanged since S8af.** Outside `work/`, the only difference from the S8af tree is the one new file `matrix_v3_guards.rs` (SHA-256 `94db3811a3ca94caa213ff87d248f86316ed8b3368611c4ddd05ea09368db4b4`, equal to its `tests.lock` line). The per-file hashes of the six changed code and schema files and of the three earlier S8a test files are the same as in the S8af table.
- Inside `work/`: `CONTRACT.md` (`a152353f...`) and `REVIEW-claims.md` (`50177956...`) are unchanged since S8af. `tests.lock` is now `0c70bcdf...29b`; its first 16 lines hash to `5ed94c97...fc1`, the S8af file, so the only change is one appended line. `REVIEW-S8a.md` is now `ceb4e966...b61b`; its first 30 lines hash to `16fc45d1...4bd`, the S8af file, so lines 31 to 54 were appended and nothing earlier changed.
- Last edit before the runs: outside `work/`, 2026-12-07T13:34:30Z (`matrix_v3_guards.rs`); inside `work/` (this file aside), 2026-12-07T13:40:43Z (`REVIEW-S8a.md`). `check.sh` rewrote the two engine vector files during row 2 (mtime 13:42:46Z) without changing their content; the content hashes before and after are equal.
- Verifier runs: 2026-12-07T13:41:20Z to 13:47:13Z. All times UTC.

All runs used `set -o pipefail`. Each log starts with its start time, HEAD and command and ends with its exit code.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Log |
|---|---|---|---|---|
| 0 | Tree identity before the runs (`s8ag2-scripts/tree.sh`) | 0 | 13:41:20 | `tree-before-S8ag2.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (17 of 17 lines OK) | 13:41:26 | `lock-S8ag2.log` |
| 2 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed"; TypeScript typecheck and 0 node tests; `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` 224 passed, 0 failed, 7 ignored; pins check; engine ticket ids, claims, vector regeneration and schema; `cargo check` on the 4 adapters) | 13:41:26 | `check-S8ag2.log` |
| 3 | `cargo test --offline --workspace` | 0 (224 passed, 0 failed, 7 ignored) | 13:42:58 | `test-S8ag2.log` |
| 4 | `cargo test --offline -p sik-zkd-report` | 0 (38 passed: 5 in-crate, 11 `matrix_v3`, 15 `matrix_v3_guards`, 7 `matrix_v3_refusals`; 0 failed, 0 ignored) | 13:43:33 | `report-tests-S8ag2.log` |
| 5 | `cargo run -q -p sik-zkd-cli -- pins check` | 0 ("pins: adapters agree with pins/zk-diff-harness/verifiers.json") | 13:43:36 | `pins-check-S8ag2.log` |
| 6 | `git diff --exit-code HEAD` on `Cargo.lock`, `adapters/` and every `Cargo.toml`; sha256 of the root and the 4 adapter `Cargo.lock` files at HEAD and in the tree | 0 (all unchanged; root `c7cb9e31...dbd4a`; adapters `88b1ee7b...`, `e8864e22...`, `f5177939...`, `d369fba2...` equal at HEAD and in the tree) | 13:43:51 | `cargo-lock-S8ag2.log` |
| 7 | `git diff --exit-code HEAD -- crates/zkd-core/src/lib.rs`; `EVIDENCE_NOTICE` and `G_ZK_STATUS` extracted from HEAD and from the tree and `cmp`'d; `git diff --exit-code HEAD -- reports` | 0 (lib.rs unchanged; extracts byte-identical, both `80cf06ab...7df1`; constants defined only in `zkd-core/src/lib.rs`; `reports/` unchanged, `git diff` empty) | 13:43:52 | `notice-S8ag2.log` |
| 8 | Extra: the Test author's mutation script, copied to `s8ag2-scripts/mutants.sh` (SHA-256 `2e183574...7d11`), run on a fresh scratch copy (`git ls-files -co --exclude-standard`, content hash `0ce57c64...77e5`, equal to the repo) with an empty target dir in the session scratchpad | 0 (see below) | 13:44:16 | `guards-mutants-S8ag2.log` |
| 9 | Tree identity after the runs, plus `git status --porcelain --ignored -- work/` | 0 (identity lines identical to row 0) | 13:47:13 | `tree-after-S8ag2.log` |

Row 8 ends with `diff -r` of the scratch `crates/` against the repo `crates/`, which printed one line, `Only in crates/ce-contract: test_snapshots`. That directory is git-ignored (`.gitignore:9: **/test_snapshots/`) and was not copied; no source file differs. Nothing in the repo was modified by row 8.

### Test counts (row 3; row 2's run inside `check.sh` gives the same per-target counts)
- Engine (`sik-ce-*`): 45 passed, unchanged from S8af.
- Harness (`sik-zkd-*`): 179 passed, 7 ignored. Every per-target count equals S8af's, plus **`sik-zkd-report` `matrix_v3_guards` 15 (new)**.
- Total 224 passed, 0 failed, 7 ignored: S8af's 209 plus 15, as expected. The 7 ignored are the same as in S8af (5 `fetch_forgery_script`, 2 `zkd-driver` `native`).

### The new tests and the mutation check (row 8)
`matrix_v3_guards.rs` holds 15 tests: 2 for B1 (`..._b1_regression_row_with_an_extra_key_is_refused`, `..._b1_extra_row_key_is_refused_under_each_stock_profile`), 11 for B2 (`..._b2_detail_escapes_<char>` for `<` `>` `[` `]` `(` `)` `*` `_` `~` `&` and the backtick) and 2 controls (`..._b2_control_plain_detail_round_trips`, `..._b2_control_decoder_reads_escapes`). They call `serde_json` into `ResultMatrix`, `to_markdown` and `to_json` only; no process, adapter, verifier or network. The file header says they are coverage tests, not red tests; they pass on today's code by design.

Verifier's own mutation run (row 8), each mutant applied only to the scratch copy:
- M0 (no mutant): 15 passed.
- M1 (delete `#[serde(deny_unknown_fields)]` on `RegressionRow`): exit 101, 13 passed, 2 failed, exactly the two `b1` tests ("not refused (both renderers succeeded)").
- M2 to M12 (stop escaping one of the 11 characters in `md_text_cell`): each exit 101, 14 passed, 1 failed, exactly the `b2_detail_escapes_<char>` test for that character ("report.md leaves N unescaped '<char>'").

This agrees line by line with the Test author's `guards-mutants-S8ag.log` (13:37:22Z).

### Hand-off claims compared with runs
The claims come from "Fix round 2" in `REVIEW-S8a.md` and the Lead's request.

| Claim | Recorded run | Result |
|---|---|---|
| New locked file `matrix_v3_guards.rs`, 15 tests, they pass | rows 1, 3, 4 | matches (15 passed; hash equals `tests.lock`) |
| Each of 12 mutants fails exactly its matching test | row 8 (Verifier), `guards-mutants-S8ag.log` (Test author) | matches: M1 fails only the two B1 tests, M2 to M12 each fail only their own B2 test; M0 passes |
| No production code changed | rows 0, 9 | matches: the hash outside `work/`, without the new test, equals S8af's `a5ac9213...45df` |
| `tests.lock`: one appended line | row 1; prefix hash | matches (first 16 lines equal the S8af file; line 17 is the new file) |
| Workspace count S8af 209 plus 15 | rows 2, 3 | matches (224) |
| "B2 covers `regressions[].detail` only" | read of the test file (`rendered_detail` sets only `regressions[0].detail`) | matches; this is a limit, not a run |
| "escaped" accepts a backslash escape or a character reference | read of the test file header and `..._control_decoder_reads_escapes` (row 4 passes) | the test is written that way; whether that is the right rule is for the user, as `REVIEW-S8a.md` says |
| REVIEW-S8a re-reviews: "Both ran `cargo test --offline -p sik-zkd-report -p sik-zkd-core` (pass)"; the security reviewer mutated a scratch copy | none: no log of these runs exists under `work/CSK-003/logs/` | **unbacked by any recorded run**; rows 3 and 4 show the same crates pass now, but that is the Verifier's run, not theirs |

No discrepancy found between the fix-round-2 claims and the runs.

### Findings for the Lead (no code or test changed)
1. The S8af findings 1 to 6 still apply where the code is the same: A14 (Violations-table injection, S10), B3 to B7 (open, owned by S8b or S10), the `schema_sync` note, the `/2` schema note, and the carried `role` line.
2. S8af finding 1 (no fresh review of the fix round) is now addressed on paper by the "Fix-round re-reviews (2026-12-07)" section of `REVIEW-S8a.md`, but those reviewers' test runs are not recorded in any log (claims table, last row).
3. The `cargo audit` result is unchanged from S8af rows 11 and 12 (exit 1; lockfiles unchanged, row 6). The user decided on 2026-12-07 to fix `serde_json` in a separate ticket after CSK-003 (`REVIEW-S8a.md`); not re-run here.

### Not run, and why
- `cargo audit`: result known from S8af rows 11 and 12 and the user's decision is recorded; the lockfiles are unchanged (row 6). Not re-run, as instructed.
- `zkd report` on the historical `/2` file and synthetic files, and the `jsonschema` check (S8af rows 8, 9): not re-run; the code and schema are byte-identical to S8af (rows 0, 9).
- `bash scripts/zk-diff-harness/build-adapters.sh --check` (S8af row 10): not re-run separately; `adapters/` is unchanged and `check.sh` (row 2) ran `cargo check` on all 4 adapters.
- `cargo test -p sik-zkd-core --test strict_id_parsing` on its own (S8af row 4b): covered inside rows 2 and 3 (3 passed).
- `zkd run` (any profile), any verifier adapter against any proof, the forgery replay, `fetch-forgery.sh` and its 5 ignored tests: forbidden for this re-verify by the Lead's instructions; `zkd run` is also forbidden before S9 by the contract. **Nothing here verified any proof or any artefact.**
- Anything on the network: not needed; all cargo commands ran offline.
- A red run: the new tests are coverage tests that pass on today's code by design; the mutation run (row 8) stands in for showing that they can fail.
- The toolchain, OZ checkout and CRS checks (`native` tests, `reproduce-vks`), `cargo mutants` (S12), fuzzing (M12), GitHub rendering of `report.md` (A15), a clean checkout, a second machine or CI: same reasons as in the S8af section.
- The reviews and the claims audit were not repeated.

### What a green result here does not establish
- Everything listed under "What a green result here does not establish" in the S8af section still holds; the production code is the same.
- That `report.md` escaping is complete. B2 tests 11 characters in `regressions[].detail` only. The other regression-row strings are covered only by the A1 payloads. The Violations table and the verifier record strings are not escaped (A14). Unicode bidi, zero-width and line-separator characters pass through unchanged (B3). The decoder in the test is a small model, not a Markdown parser.
- That extra keys are refused everywhere. B1 covers regression rows only; `Cell`, `VerifierRecord`, `WitnessHidingRow` and `ResultMatrix` still accept unknown keys (B4).
- That the mutation check is exhaustive. It tries 12 hand-picked mutants, not a full mutation run (`cargo mutants` is S12).
- Anything about any verifier, proof or artefact, or soundness, zero-knowledge or audit status. G-ZK stays closed. The ticket is not marked done.

## Step S8b-1 (strict parsing)

Written by the Verifier (ENGINEERING section 4, step 7). It describes one tree, the one below. The runs are the `*-S8b1.log` files in `work/CSK-003/logs/` (git-ignored) other than `red-S8b1.log` (Test author) and `green-S8b1.log` (Implementer), which are read below and were not re-run or overwritten. The helper scripts are in `work/CSK-003/logs/s8b1-scripts/`. `count.sh` was corrected once before `test-counts-S8b1.log` was written (the first version labelled every unit-test target "unittests"); the counts did not change. The header line at the top of this file still lists four sections; the Verifier only appended this one.

### Tree and times
- HEAD `f91116a30e967df71f5b69ca160ee4a0b18f2cb2` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain`, the same before and after the runs (this file aside):
```
 M crates/zkd-cli/src/main.rs
 M crates/zkd-cli/src/runcmd.rs
 M crates/zkd-core/src/circuit.rs
 M crates/zkd-core/src/flavour.rs
 M crates/zkd-core/src/matrix.rs
 M crates/zkd-core/src/pins.rs
 M crates/zkd-core/src/verifier.rs
 M docs/zk-diff-harness/SPEC.md
 M work/CSK-003/CONTRACT.md
 M work/CSK-003/UPSTREAM-FACTS.md
 M work/CSK-003/tests.lock
?? crates/zkd-cli/src/run_matrix_writer_tests.rs
?? crates/zkd-core/tests/pins_duplicate_ids.rs
?? crates/zkd-core/tests/strict_enum_parsing.rs
?? crates/zkd-report/tests/matrix_strict_parsing.rs
?? work/CSK-003/REVIEW-S8b1.md
```
- Content hash (same method as S8af and S8ag2: sha256 over the sorted `sha256sum` list of tracked plus untracked-unignored files), identical in `tree-before-S8b1.log` and `tree-after-S8b1.log`:
  - everything except this file: `d3e9e7bba3ca489c23d25f8136ba314ba8bdfd6010fad0a75076bebec022ab34`;
  - everything outside `work/`: `ccfd667e0fd43a4d5fac91c9eb0e927712b0e4c99c23e32d86fc77e49085a575`.
  - This file was `de21cbb9...4da1` before this section was appended.
- SHA-256 of the changed and new files (identical before and after):

| File | SHA-256 |
|---|---|
| `crates/zkd-cli/src/main.rs` | `aa43bb4cfaeca1cf5889b8612051cc576f79bbdb6c3af28ef58f8bb59d2c21c1` |
| `crates/zkd-cli/src/runcmd.rs` | `184158e2c410f45d3bbeadd0cbd3140bfee153edfe1c4161f24a29d70837da7a` |
| `crates/zkd-core/src/circuit.rs` | `788196ce862ed94c1e414b06578adadaf4841ab23880574a3ee8f23b38d63992` |
| `crates/zkd-core/src/flavour.rs` | `46b2b2dc8cf73051d0dae5df51be5a705aacb67e9015e3eef0843b69c5cc8ece` |
| `crates/zkd-core/src/matrix.rs` | `f033f1d7bb0fe49bd58dd54ba59551c5dc41f07579a19dcbb0aa0f5c571dfcb3` |
| `crates/zkd-core/src/pins.rs` | `30bfb19e88ef06a42ca9d8869970cf94ab01bc8d612e75a1661e57e02ca1a92d` |
| `crates/zkd-core/src/verifier.rs` | `f417f74116a9778850d8fad825843b8199a72bb16e108c6fe355560cdbada4aa` |
| `docs/zk-diff-harness/SPEC.md` | `d243f9a8e9ccf7a7b9814499b409949d42d069b1ab810c541dee578ae5c7cc7d` |
| `crates/zkd-core/tests/strict_enum_parsing.rs` (locked) | `a940baf4bce4df31d5371f52c5aa0340bf458496f20ca2803b55cdd3fcfcc4da` |
| `crates/zkd-core/tests/pins_duplicate_ids.rs` (locked) | `8d3dd702c3e46ef109224e22fe809754503ab8c36317c8fe0838acf0f0f41899` |
| `crates/zkd-report/tests/matrix_strict_parsing.rs` (locked) | `91275db09bf1df935ba8d7bef61ad14b898324d4ce930bafe7c66aa428e07517` |
| `crates/zkd-cli/src/run_matrix_writer_tests.rs` (locked) | `dc74c316581d4b3967b1fc2492aff2ebeafd7fba2993a8af367e9eefcd6a7520` |
| `work/CSK-003/tests.lock` | `bcbace341a6f804a00e7f6184dbdb5ebd17cea9e0f576b2f781c8a41f8a748f3` |
| `work/CSK-003/CONTRACT.md` | `3bb21a1546c233e723846cd907c9f0fae2966b7fc1f4a22d89eb83863c53a977` |
| `work/CSK-003/REVIEW-S8b1.md` | `e6d95b9078ebf9a8d495580687ccb4722ab95553b6a17ab226f038eb45afa412` |

- Last edit before the runs: outside `work/`, 2026-12-07T14:36:52Z (`crates/zkd-core/src/verifier.rs`; `flavour.rs` 14:36:39Z); inside `work/` (this file aside), 2026-12-07T14:50:04Z (`REVIEW-S8b1.md`). `check.sh` rewrote the two engine vector files during row 2 (mtime 14:51:40Z) with unchanged content (`git diff --quiet HEAD -- vectors` exit 0; content hashes before and after equal).
- Verifier runs: 2026-12-07T14:50:45Z to 14:54:12Z. All times UTC. Every run started after the last edit.

All runs used `set -o pipefail` (`s8b1-scripts/run.sh` wraps each command in `bash -o pipefail`). Each log starts with its start time, HEAD and command and ends with its exit code.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Log |
|---|---|---|---|---|
| 0 | Tree identity before the runs (`s8b1-scripts/tree.sh`) | 0 | 14:50:45 | `tree-before-S8b1.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (21 of 21 lines OK) | 14:50:49 | `lock-S8b1.log` |
| 2 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed"; TypeScript typecheck and node tests; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` 251 passed, 0 failed, 7 ignored; pins check; engine ticket ids, claims, vector regeneration and schema; `cargo check --locked` on the 4 adapters) | 14:50:51 | `check-S8b1.log` |
| 3 | `cargo test --offline --workspace` | 0 (251 passed, 0 failed, 7 ignored; 42 targets) | 14:51:55 | `test-S8b1.log`; per-target table `test-counts-S8b1.log` |
| 4a | `cargo test --offline -p sik-zkd-core --test strict_enum_parsing` | 0 (7 passed, 0 failed) | 14:52:49 | `new-strict-enum-S8b1.log` |
| 4b | `cargo test --offline -p sik-zkd-core --test pins_duplicate_ids` | 0 (3 passed, 0 failed) | 14:52:51 | `new-pins-dup-S8b1.log` |
| 4c | `cargo test --offline -p sik-zkd-report --test matrix_strict_parsing` | 0 (13 passed, 0 failed) | 14:52:52 | `new-matrix-strict-S8b1.log` |
| 4d | `cargo test --offline -p sik-zkd-cli --bin zkd` (unit tests, including `run_matrix_writer_tests`) | 0 (13 passed: 4 `run_matrix_writer_tests`, 9 earlier) | 14:52:58 | `new-zkd-unit-S8b1.log` |
| 5 | `cargo run -q -p sik-zkd-cli -- pins check`, then `jq` listing of the active ids | 0 ("pins: adapters agree with pins/zk-diff-harness/verifiers.json"; active ids `nethermind_main`, `nethermind_pr38`, `nethermind_pr38_vulnerable`, `perch_zk`; 4 distinct of 4) | 14:53:04 | `pins-check-S8b1.log` |
| 6 | `zkd report --input reports/zk-diff-harness/latest/matrix.json --out-dir <scratchpad>/report-out-S8b1/v2-historical` (`s8b1-scripts/report_v2.sh`; built with `cargo build --offline`) | 0 (`zkd report` exit 0; `report.json` byte-identical to the committed one, both `efa65b68...3127`; see below) | 14:53:21 | `report-v2-S8b1.log` |
| 7 | `git diff --exit-code HEAD` on `Cargo.lock`, `adapters/` and all 20 `Cargo.toml`; sha256 of the root and 4 adapter lockfiles at HEAD and in the tree; `crates/zkd-core/src/lib.rs` unchanged and `EVIDENCE_NOTICE`/`G_ZK_STATUS` extracted from HEAD and the tree and `cmp`'d; `git diff HEAD -- reports schemas pins` (`s8b1-scripts/unchanged.sh`) | 0 (all unchanged; root `Cargo.lock` `c7cb9e31...fdbd4a` at HEAD and in the tree; adapters `88b1ee7b...`, `f5177939...`, `e8864e22...`, `d369fba2...` equal; no untracked `Cargo.*`; extracts byte-identical, both `80cf06ab...7df1`; constants defined only in `zkd-core/src/lib.rs`; `git diff HEAD -- reports schemas pins` empty, nothing untracked there) | 14:53:35 | `unchanged-S8b1.log` |
| 8 | Scope check: `git diff --name-only HEAD`, untracked files, classification against "Files in scope" plus the 2026-12-07 widening, `--numstat`, and the full diffs of `circuit.rs`, `flavour.rs`, `main.rs` and `lib.rs` (`s8b1-scripts/scope.sh`) | 0 (no path out of scope) | 14:53:46 | `scope-S8b1.log` |
| 9 | Red-run reading of `red-S8b1.log` (not a run; see below) | n/a | n/a | `red-S8b1.log` (SHA-256 `5d71cbc0...5b7c`) |
| 10 | Tree identity after the runs, plus `git status --porcelain --ignored -- work/` | 0 (identity lines identical to row 0) | 14:54:12 | `tree-after-S8b1.log` |

### Test counts (row 3; `check.sh` in row 2 gives the same per-target counts, checked by `diff`)
- Engine (`sik-ce-*`): 45 passed, unchanged.
- Harness (`sik-zkd-*`): 206 passed, 7 ignored. Against `test-S8ag2.log` (224 passed), the only per-target differences are:
  - `sik-zkd-cli` `zkd` unit: 9 to **13** (+4, `run_matrix_writer_tests`);
  - `sik-zkd-core` **`pins_duplicate_ids` 3 (new)** and **`strict_enum_parsing` 7 (new)**;
  - `sik-zkd-report` **`matrix_strict_parsing` 13 (new)**.
- Total 251 passed, 0 failed, 7 ignored = 224 + 27, exactly the new tests. AC15 floor (81 passed, 0 failed): met. No existing target's count changed.
- Ignored, not run (same 7 as S8af and S8ag2): 5 `fetch_forgery_script` tests that need the genuine artefact; 2 `zkd-driver` `native.rs` tests that need nargo, bb and the OZ checkout.

### `zkd report` on the historical `/2` file (row 6, AC9)
- Input `reports/zk-diff-harness/latest/matrix.json`, `schema` `zkd-result-matrix/2`, SHA-256 `efa65b688e984a3e06d6088442acc81e891ae441f86d5c32044ce7a857653127`. It holds all six circuits and both flavours, so the new string-only circuit and flavour readers were exercised on every committed value.
- `zkd report` exit 0. Output `report.json` SHA-256 `efa65b68...3127`, `cmp` identical to the committed `report.json`.
- Output `report.md` (`4ef6fd2e...1d`) differs from the committed `report.md` in 5 lines (the committed one was made by older code, as in S8af) and is byte-identical to the S8af render of the same input still in the session scratchpad (`report-out/v2-historical/report.md`, 2026-12-07T13:19Z).
- Note: the committed `matrix.json` and `report.json` have the same SHA-256. So "report.json identical to the committed one" also means "report.json identical to the input": it shows the `/2` file is read and written back unchanged under strict parsing, not that a rendering step was checked; `report.md` is the rendered part.
- Nothing was written under `reports/` (`git status --porcelain -- reports` empty; row 7).

### Scope (row 8)
Every changed or untracked path is in "Files in scope": `zkd-cli/src/{main,runcmd}.rs`, `zkd-core/src/{matrix,pins,verifier}.rs`, new test files and a new `#[cfg(test)]` module in in-scope crates, `docs/zk-diff-harness/SPEC.md` (Spec owner; its diff is the two 2026-12-07 amendments recorded in CONTRACT "Spec changes first"), and `work/CSK-003/**`. `circuit.rs` and `flavour.rs` are in scope only through the 2026-12-07 widening. Their full diffs are in `scope-S8b1.log`. Each file has:
- the derived `Deserialize` removed from the `#[derive]` and a hand-written `impl Deserialize` that calls `crate::verifier::deserialize_key` (circuit: `CircuitId::from_stem`, whose stems equal the old snake_case names; flavour: a match on `"ultra_keccak"`/`"ultra_keccak_zk"`);
- the `use serde::{..}` line extended with `Deserializer` (needed by the impl);
- **one added doc sentence** ("Deserialises from its stem string only (C10)." / "Deserialises from its snake_case string only (C10)."). The widening says "No other change to those files"; this is REVIEW-S8b1 D1, left to the user at sign-off.
`main.rs` adds only `#[cfg(test)] mod run_matrix_writer_tests;`. `crates/zkd-core/src/lib.rs` has no diff. `--numstat` (+/-): main 2/0, runcmd 23/3, circuit 9/3, flavour 14/3, matrix 128/13, pins 20/2, verifier 32/5 (228 added, 29 removed in code), equal to the numstat in the Implementer's second green run.

### Red run (before implementation), read from `red-S8b1.log`; not re-run
Test author's run, 2026-12-07T14:11:58Z to 14:23:29Z, on HEAD plus the Spec owner's SPEC/CONTRACT/UPSTREAM-FACTS edits and the four test files (no source file changed: its `git status` lists only those). The four file SHA-256s it records equal `tests.lock` lines 18 to 21 and row 1. fmt and clippy on the new files exit 0, so the core and report targets compiled; every failure below is an assertion panic naming the accepted input, not a compile error, except the B5 module as documented.

| Test (red result) | Red reason in the log | Final (rows 3, 4) |
|---|---|---|
| `strict_enum_parsing` `..._a10_verdict_...`, `..._expectation_...`, `..._reject_kind_...`, `..._circuit_id_...`, `..._proof_flavour_...` (all FAILED) | each type accepted the one-key-object form `{"<variant>":null}` (directly, from text, and as `Option<T>`), e.g. "Verdict accepted {"accept":null} as Accept" | pass |
| `..._a10_case_is_positive_string_or_negative_object_only` (FAILED) | `CaseKind accepted {"positive":null} as Positive` | pass |
| `..._a10_case_negative_name_must_be_non_empty` (FAILED) | `CaseKind accepted {"negative":""}` (schema `minLength 1`) | pass |
| `pins_duplicate_ids` `..._refuses_duplicate_active_ids` (FAILED) | "24 of 24 duplicate-id pins files accepted" | pass |
| `..._pins_loader_minimal_two_entry_file` (FAILED) | "a, a: accepted", "b, b: accepted", "a, b, a: accepted" | pass |
| `..._pins_control_committed_file_loads_with_distinct_ids` (ok at red) | control, passes by design | pass |
| `matrix_strict_parsing` `..._a10_matrix_case_only_positive_or_negative_object` (FAILED) | 8 of 68 documents not refused | pass |
| `..._a10_matrix_enum_fields_refuse_the_one_key_object_form` (FAILED) | 31 of 93 documents not refused (cells, witness_hiding, regressions; `/2` and `/3`) | pass |
| `..._b4_document_...`, `..._b4_cell_...`, `..._b4_verifier_record_...`, `..._b4_witness_hiding_row_with_an_unknown_key_is_refused` (FAILED) | every extra key accepted (e.g. "66 of 66 documents not refused") | pass |
| `..._b6_regression_row_empty_artefact_id_is_refused` (FAILED) | 2 of 2 not refused | pass |
| `..._b6_..._artefact_sha256_must_be_64_lower_hex` (FAILED) | 54 of 54 not refused (short, long, upper case, `0x`, spaces, NUL, non-ASCII digits) | pass |
| `..._b6_..._source_rev_must_be_40_lower_hex` (FAILED) | 58 of 58 not refused | pass |
| `..._c4_v2_with_explicit_null_profile_or_regressions_is_refused` (FAILED) | 6 of 6 not refused (synthetic and historical `/2` with explicit `null`) | pass |
| `..._b4_case_object_with_an_unknown_key_is_refused` (**ok at red**) | passed before any S8b-1 code: the case object already refused an extra key | pass (coverage, not evidence of an S8b-1 fix) |
| `..._c4_v3_with_null_profile_or_regressions_stays_refused`, `..._control_historical_v2_file_still_renders_under_strict_parsing` (ok at red) | controls, pass by design | pass |
| `run_matrix_writer_tests` (B5), 4 tests | **Not runnable in the repo tree at red**: the module needs `mod run_matrix_writer_tests;` in `main.rs` and `write_matrix_json` in `runcmd.rs`, both production lines. Run on two scratch copies with their own target dirs. Copy A (mod line only): compile error `E0432 unresolved import crate::runcmd::write_matrix_json`, the documented exception. Copy B (mod line plus a scratch-only stub doing today's unguarded write): `..._writes_a_complete_v3_document` ok (positive control); the other 3 FAILED by assertion: "runcmd::run does not call write_matrix_json", "ResultMatrix::new(..) ...: written over the earlier matrix.json", "1 of 20 incomplete documents not refused cleanly" | 4 pass (row 4d) |

The Implementer's first green run (`green-S8b1.log`, 14:28:59Z, before the scope widening) exited 101: `strict_enum_parsing` 5 passed, 2 failed (`..._circuit_id_...`, `..._proof_flavour_...`) and `matrix_strict_parsing` 12 passed, 1 failed (`..._a10_matrix_enum_fields_...`, 10 of 93 not refused, all circuit or flavour fields). That is the failure that led to `BLOCKED(scope)` and the widening; its second run (14:36:52Z) and rows 2 to 4 pass.

### Hand-off claims compared with runs
There is no separate hand-off file. Claims are taken from the Lead's request (Implementer: 251 pass), `green-S8b1.log`, `red-S8b1.log` and `REVIEW-S8b1.md`.

| Claim | Recorded run | Result |
|---|---|---|
| Implementer: 251 tests pass | rows 2, 3 | matches: 251 passed, 0 failed, 7 ignored |
| S8a's 224 plus the new tests | row 3 vs `test-S8ag2.log` | matches: +27 = 4 + 3 + 7 + 13, no other target changed |
| Green log: fmt, clippy `-D warnings`, `Cargo.lock` unchanged | rows 2, 7 | matches |
| Green log: code numstat after the widening | row 8 | matches line for line |
| Red log: test-file hashes, append-only `tests.lock` (17 earlier lines unchanged, 4 appended) | row 1; `red-S8b1.log` sections | matches (21 OK; the 4 hashes equal the red log's) |
| Red log: each new test failed for its stated reason | row 9 reading | matches, with two notes: `..._b4_case_object_...` passed at red; B5 red exists only on scratch copies (compile error in copy A, assertion failures against a stub in copy B) |
| Contract: `pins check` exits 0 with four active verifiers; loader refuses duplicate active ids | rows 4b, 5 | matches |
| B5: `zkd run`'s `matrix.json` writer refuses a non-`/3` document and writes nothing; `ResultMatrix::new` stays and its doc comment says so | row 4d (3 behavioural tests and the source-text test); read of `matrix.rs:306-310` and the `runcmd.rs` diff | matches for the tested inputs. `run` itself was not executed (forbidden before S9) |
| AC9: `zkd report` still renders the historical `/2` file | rows 4c (`..._control_historical_v2_...`), 6 | matches (exit 0, `report.json` identical) |
| AC15 and gates: root `Cargo.lock`, adapter lockfiles, `Cargo.toml`, `EVIDENCE_NOTICE`, `G_ZK_STATUS`, reports, schemas, pins unchanged | row 7 | matches |
| REVIEW-S8b1 D1: `circuit.rs` and `flavour.rs` each gain one doc sentence | row 8 | **confirmed** (open for the user at sign-off) |
| REVIEW-S8b1 D8: a locked test uses `"zero_knowledge"` as a fake unknown key | read: `crates/zkd-report/tests/matrix_strict_parsing.rs:538`, the only occurrence in that file | confirmed; left to the Claims auditor |
| REVIEW-S8b1: "Both ran `cargo test --offline` on the touched crates (pass)" | none in `work/CSK-003/logs/` (the review says the logs are in their session scratchpad; unattributed `test.log` and `core.log` files exist there and were not used) | **unbacked by any recorded run**; rows 3 and 4 show the same crates pass now, but those are the Verifier's runs |
| REVIEW-S8b1 security: "every hostile input tried is refused, no panic or unbounded work in the new readers" | rows 3, 4 cover the locked tests' hostile inputs only | partly backed: the inputs the reviewer tried are not recorded; "no unbounded work" was not measured by any run |
| REVIEW-S8b1 security: "the B5 refusal path writes nothing" | row 4d (`..._refusal_creates_nothing_and_keeps_an_existing_matrix_json`, `..._writer_refuses_incomplete_documents_and_writes_nothing`) | matches for the 20 incomplete documents the test builds |
| REVIEW-S8b1: spec review found no correctness finding; neither reviewer ran `zkd run`, a verifier or the network | none (review conclusions, not runs) | not checkable by a run |

No discrepancy found between a claim and a run, apart from the unbacked reviewer test runs and the unmeasured "no unbounded work" above.

### Findings for the Lead (no code or test changed)
1. **D1 is real**: `circuit.rs` and `flavour.rs` each carry one doc sentence beyond the Deserialize swap and its `use` line, against the widening's "No other change to those files". It does not change behaviour. It is the user's call at sign-off.
2. **One red test was already green**: `matrix_strict_parsing` `..._b4_case_object_with_an_unknown_key_is_refused` passed before any S8b-1 code. It is coverage, not evidence that S8b-1 changed the case object.
3. **B5's red is on a model, not on the repo tree.** The assertion failures were measured against a scratch-only stub that copies today's unguarded write. The final source-text test (`..._run_reaches_matrix_json_only_through_the_guard`) reads `runcmd.rs` text; a `matrix.json` path built another way would pass it (its own doc comment says so).
4. The reviewers' test runs are not recorded in `work/` (claims table).
5. Still open from earlier steps, unchanged here: REVIEW-S8b1 D2 to D4 (`Cell` accepts missing `required_flavour`, `oracle_verdict`, `reject_kind`, `cpu_instructions`, `memory_bytes`; cell `oracle_verdict` accepts `crash`/`unsupported`; schema patterns not checked; all ZKD-026), D5 (adapter protocol objects accept unknown keys), D6 (non-atomic `matrix.json` write that follows a symlink; S9), A14 and B3 (report escaping; S10), the carried `role` line, and the `serde_json` advisories (separate ticket, user decision).

### Not run, and why
- `zkd run` (any profile), any verifier or adapter against any proof, the forgery replay, `fetch-forgery.sh` and its 5 ignored tests: forbidden for this step by the Lead's instructions; `zkd run` is also forbidden before S9 by the contract. So `write_matrix_json` was tested only as a function, never through a real run. **Nothing here verified any proof or any artefact.**
- `cargo audit`: the user decided on a separate `serde_json` ticket; lockfiles unchanged (row 7). Last result: S8af rows 11 and 12.
- Anything networked: all cargo commands ran offline (`--offline` or `CARGO_NET_OFFLINE=true`).
- `bash scripts/zk-diff-harness/build-adapters.sh --check` and full adapter builds or probe Wasm SHA-256s: `adapters/` is unchanged (row 7) and `check.sh` ran `cargo check --locked` on all 4 adapters (row 2).
- The `jsonschema` validation and synthetic `/3` inputs through the `zkd report` CLI (S8af rows 8 and 9): not asked for; the locked `matrix_strict_parsing` tests cover the refusals at the library level.
- Re-running the red state: the red log was read, not repeated (instructions). The B5 scratch copies were not rebuilt.
- Toolchain, OZ checkout and CRS checks (`native` tests, `reproduce-vks`), `cargo mutants` (S12), fuzzing (M12), a clean checkout, a second machine or CI.
- The reviews and the claims audit were not repeated.

### What a green result here does not establish
- Anything about any verifier, any proof or the PR #38 artefact. No proof was verified. This is no soundness, zero-knowledge, audit or "no forgery found" evidence. G-ZK stays closed.
- That `zkd run` writes a complete `/3` document. The writer refuses an incomplete one when called directly; whether `run` builds a complete one (profile wiring, REVIEW-S8a A5) is untested until S9. B5 is guarded at one writer only: any other path that serialises a matrix is not covered (contract limit).
- That the matrix reader matches the schema. Unknown keys and one-key-object enum forms are refused, and the B6 formats are checked, but missing cell fields, `oracle_verdict` values and the other schema patterns are not (D2 to D4, ZKD-026). The hostile inputs are those in the locked tests; no fuzzing.
- That regression rows are right. B6 checks only the format of `artefact_id`, `artefact_sha256` and `source_rev`, not that they equal the pinned values; a row whose verdict differs from its expectation is not yet a violation; unpublished verifiers are not filtered (all S8b-2).
- That the pins loader is fully strict. It refuses a repeated active id; other pins checks are what they were before.
- That `report.md` is safe to publish (A14, B3 open; S10).
- That the ticket, AC9 or AC15 as a whole is complete: S8b-2 to S12 remain. The ticket is not marked done.

## Step S8b-2a (pins side of the regression-row checks)

Written by the Verifier (ENGINEERING section 4, step 7). It describes one tree, the one below. The runs are the `evidence-s8b2a-*.log` files in `work/CSK-003/logs/` (git-ignored). The helper scripts are in `work/CSK-003/logs/s8b2a-evidence-scripts/`. The Test author's and Implementer's logs (`red-s8b2a.log`, `reference-*-s8b2a.*`, `green-s8b2a*.log`, `gaps-s8b2a.log`, `mutants-s8b2a-gaps.log`) were read, not re-run or overwritten. After row 2, `run.sh` was changed to also write the load average into each log's header and footer; the logs of rows 0 to 2 do not have it. The header line at the top of this file was not updated; the Verifier only appended this section.

### Tree and times
- HEAD `bb0a41fca99cb0d9e5e1257bdd83ef1d5f22ea42` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain`, the same before and after the runs (this file aside):
```
 M crates/zkd-cli/src/main.rs
 M crates/zkd-core/src/pins.rs
 M crates/zkd-core/src/profile.rs
 M crates/zkd-report/src/lib.rs
 M docs/zk-diff-harness/SPEC.md
 M work/CSK-003/CONTRACT.md
 M work/CSK-003/tests.lock
?? crates/zkd-cli/tests/report_regression_checks.rs
?? crates/zkd-cli/tests/report_render_before_create.rs
?? crates/zkd-core/tests/forgery_pins_loader.rs
?? crates/zkd-report/tests/regression_checks.rs
?? crates/zkd-report/tests/regression_checks_second_artefact.rs
?? work/CSK-003/REVIEW-S8b2a.md
```
- **Tree identity for sign-off** (identical in `evidence-s8b2a-tree-before.log` and `evidence-s8b2a-tree-after.log`):
  - SHA-256 of `git diff HEAD -- . ':!work/CSK-003/EVIDENCE.md'`: `e85d5378cd082572d250a516d18ef0cab8afecc574e27056c205bcd67c51d57f`. Before this section was appended, `git diff HEAD` of the whole tree gave the same value; with this section appended, only the whole-tree value changes.
  - Content hash (same method as S8b-1: sha256 over the sorted `sha256sum` list of tracked plus untracked-unignored files): everything except this file `3acea8d0895f5e132bd2b59d3ca566c06a202fe50fb8ab8a880cd579e154e632`; everything outside `work/` `2d708f5c2aec4e2e167dc38dcbcdce409fa043cb15aa8eed8e9e70a750a3ab69`.
  - This file was `36ce1894...7a95` before this section was appended.
- SHA-256 of the changed and new files (identical before and after):

| File | SHA-256 |
|---|---|
| `crates/zkd-cli/src/main.rs` | `344c44bc02fc5e59caa629f3246588382ed18f3cfafdf22c930e368d7347d11b` |
| `crates/zkd-core/src/pins.rs` | `e60c0039976f6f0bcb7ceab17c4d08049c230259f1cbcda04f79242fd6044905` |
| `crates/zkd-core/src/profile.rs` | `460ef22f800248addcebbe71b8f377938d47774ab744837d748ed2ba664160fa` |
| `crates/zkd-report/src/lib.rs` | `fafbcc65a834ab1d1614b5cafa71d97d01d6f7c7109c01465bc17387951f3d05` |
| `docs/zk-diff-harness/SPEC.md` | `ed9b228fd8bce9a16d44d082e3b024adf02edd40aec68b2c48748c50a8a1fa72` |
| `crates/zkd-core/tests/forgery_pins_loader.rs` (locked) | `0304d57986ccd70a83c2b95c8cece8d768342b6834d084e619e60ccae8ffde85` |
| `crates/zkd-report/tests/regression_checks.rs` (locked) | `9adb68f1bdbb16db0d89684d69167bf2b68b9c6a659e0527015749e369623c84` |
| `crates/zkd-report/tests/regression_checks_second_artefact.rs` (locked) | `c46a9d4ef12b44d57baf6f4c565b7656ca29ecb9239dc12b2794b84201f6efca` |
| `crates/zkd-cli/tests/report_regression_checks.rs` (locked) | `15a6fbf5b513ae4ccdaed39ee0f5143a8f82795fb1b3910cccd7ae409e15e843` |
| `crates/zkd-cli/tests/report_render_before_create.rs` (locked) | `e607ca880435bdf80ecab46fba1d54ce07ef3e2c3a49fea6fe7d87aa42aee0e3` |
| `work/CSK-003/tests.lock` | `293f1287c38f57685af4a2ffd9384228b1303d5e3313ab1ebb05b4ad1b68e2dc` |
| `work/CSK-003/CONTRACT.md` | `a5bf376c61999fd791e5e6fe743ab84d30b5f9e700cbf39bbc417087f4753543` |
| `work/CSK-003/REVIEW-S8b2a.md` | `286107158cd6696feaaed31bfbee3a00743b2e65088d0d15f8cd8f2b40a1008b` |

- Last edit before the runs: outside `work/`, 2026-12-08T08:37:39Z (`docs/zk-diff-harness/SPEC.md`; last code file `crates/zkd-report/src/lib.rs` 2026-12-07T21:17:35Z; last test file `report_render_before_create.rs` 2026-12-07T22:26:54Z); inside `work/` (this file aside), 2026-12-08T08:40:15Z (`CONTRACT.md`). `check.sh` rewrote the two engine vector files during row 5 (mtime 08:50:57Z) with unchanged content (row 8: `git diff --exit-code HEAD -- vectors` exit 0; content hashes before and after equal).
- Verifier runs: 2026-12-08T08:43:18Z to 08:53:26Z. All times UTC. Every run started after the last edit.

All runs used `set -o pipefail` (`s8b2a-evidence-scripts/run.sh` runs each command under `bash -o pipefail` and writes start time, HEAD and command in the header and end time, duration and exit code in the footer). All cargo commands ran offline.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Duration | Log |
|---|---|---|---|---|---|
| 0 | Tree identity before the runs (`s8b2a-evidence-scripts/tree.sh`) | 0 | 08:43:18 | 3 s | `evidence-s8b2a-tree-before.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (26 of 26 lines OK) | 08:43:21 | 0 s | `evidence-s8b2a-lock.log` |
| 2 | `cargo test --offline --workspace --no-fail-fast` (first run) | **101** (285 passed, **3 failed**, 7 ignored; 50 targets). The 3 failures are all in `sik-zkd-verifiers --test process_group_timeout` (CSK-005, locked in `work/CSK-005/tests.lock`); see "Failure in row 2" | 08:43:27 | 258 s | `evidence-s8b2a-test.log`; counts `evidence-s8b2a-test-counts.log`; load `evidence-s8b2a-load-after-row2.log` |
| 3 | `cargo fmt --all -- --check` | 0 | 08:48:22 | 6 s | `evidence-s8b2a-fmt.log` |
| 4 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 (no warning) | 08:48:29 | 11 s | `evidence-s8b2a-clippy.log` |
| 5 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed": TypeScript; Rust fmt, clippy and `cargo test --workspace` 288 passed, 0 failed, 7 ignored, `process_group_timeout` 6 of 6; engine ticket ids, claims, vector regeneration and schema; `cargo check` on the 4 adapters) | 08:48:45 | 139 s | `evidence-s8b2a-check-sh.log`; counts `evidence-s8b2a-check-sh-counts.log` |
| 6 | `cargo test --offline --workspace --no-fail-fast` (second full run, same command as row 2, not narrowed) | 0 (288 passed, 0 failed, 7 ignored; 50 targets) | 08:51:16 | 49 s | `evidence-s8b2a-test-run2.log`; counts `evidence-s8b2a-test-run2-counts.log` |
| 7 | AC8 search (`s8b2a-evidence-scripts/ac8.sh`; see "AC8") | 0 (PASS: no hit outside the allowed places) | 08:52:21 | 6 s | `evidence-s8b2a-ac8.log` |
| 8 | Claims and unchanged files (`s8b2a-evidence-scripts/unchanged.sh`): SHA-256 of `git diff -- 'crates/*/src/*'`; `--numstat`; `git diff --exit-code HEAD` on `Cargo.lock`, every `Cargo.toml`, `adapters`, `reports`, `schemas`, `pins`, `vectors`, `crates/zkd-core/src/lib.rs`, `crates/zkd-core/src/matrix.rs`; `tests.lock` first 21 lines against HEAD; other tickets' `tests.lock` | 0 (code diff hash `a868a697...ec8c3`, equal to the Implementer's record; numstat code 134 added, 2 removed; all listed paths unchanged, nothing untracked under them; `tests.lock` first 21 lines identical to HEAD, 5 appended; `work/CSK-005/tests.lock` unchanged) | 08:52:41 | 0 s | `evidence-s8b2a-unchanged.log` |
| 9 | Tree identity after the runs | 0 (identity lines identical to row 0; only the two vector mtimes differ) | 08:52:47 | 0 s | `evidence-s8b2a-tree-after.log` |
| 10 | Informational, outside AC8: the combined value searched in `.cache/` and this session's scratchpad (see "AC8") | 0 | 08:53:26 | 0 s | `evidence-s8b2a-extra-scan.log` |

### Failure in row 2 (not in S8b-2a code; cause not established)
- Row 2, the first full run, exited 101. Failed: `process_group_timeout` `ac4_adapter_leads_its_own_process_group` ("reply not passed through: verdict Crash, detail \"timeout after 0s; stderr: \""), `ac5_large_request_to_adapter_that_never_reads_stdin_times_out` ("verify returned after 4.05s, bound 3s") and `ac7_setsid_descendant_holding_pipes_does_not_block_verify` ("setup: fake adapter did not record .../escaped.stat"). The other 3 tests of that target passed, and every other target, all 23 S8b-2a tests included, passed.
- That test uses a 300 ms adapter timeout and a 3 s return bound. Right after row 2 the load average was 16.65 / 16.80 / 10.15 (1, 5, 15 min) on 4 CPUs (`evidence-s8b2a-load-after-row2.log`; other programs on the machine: vitest, pnpm, a browser, a git fetch). The same target passed 6 of 6 in row 5 (load 15.4 at start) and row 6 (load 10.1 at start).
- S8b-2a changes no file in `crates/zkd-verifiers/` (row 8). My reading: the three failures are timing failures under load. That is an inference [I], not a measured cause; the target was not re-run in isolation or under controlled load.
- So the fresh full runs on this tree are: one failed (row 2), two passed (rows 5 and 6). None is reported here as the only run.

### Test counts (row 6; row 5 gives the same per-target counts, checked by `diff`)
- Total 288 passed, 0 failed, 7 ignored, 50 targets. Against the Implementer's `green-s8b2a.log` (284 passed, 48 targets, 2026-12-07T21:17:49Z, before the E1/E2 round), the only per-target differences are the two new targets `regression_checks_second_artefact` (2) and `report_render_before_create` (2). Against row 2, the only difference is `process_group_timeout` (3 passed, 3 failed in row 2; 6 passed in row 6). AC15 floor (81 passed, 0 failed): met in rows 5 and 6.
- Every `csk003_s8b2a_*` test, all **ok** in rows 2, 5 and 6 (23 = 5 + 10 + 2 + 4 + 2):

| File (locked) | Tests | Result |
|---|---|---|
| `crates/zkd-core/tests/forgery_pins_loader.rs` | `csk003_s8b2a_forgeries_loader_matches_raw_json`, `..._forgeries_loader_refuses_unknown_keys`, `..._forgeries_loader_refuses_unknown_verifier_ids`, `..._pinned_combined_constant_equals_spec_2_4`, `..._expected_for_regression_equals_spec_3_3` | 5 ok |
| `crates/zkd-report/tests/regression_checks.rs` | `csk003_s8b2a_control_synthetic_pins_pass`, `..._v2_and_empty_regressions_pass`, `..._checks_its_arguments_not_the_embedded_pins`, `..._artefact_id_not_pinned_refused`, `..._source_rev_not_pinned_rev_refused`, `..._artefact_sha256_not_combined_value_refused`, `..._artefact_absent_from_combined_refused`, `..._unpublished_verifier_refused`, `..._expected_not_spec_3_3_refused`, `..._every_verifier_expected_pair_off_spec_refused` | 10 ok |
| `crates/zkd-report/tests/regression_checks_second_artefact.rs` (E1) | `csk003_s8b2a_e1_control_pr38_libra_forged_row_passes`, `..._e1_second_artefact_without_spec_3_3_row_refused` | 2 ok |
| `crates/zkd-cli/tests/report_regression_checks.rs` | `csk003_s8b2a_cli_report_renders_valid_v3`, `..._cli_report_renders_historical_v2`, `..._cli_report_refuses_each_row_mismatch`, `..._cli_report_refusal_writes_nothing_into_existing_out_dir` | 4 ok |
| `crates/zkd-cli/tests/report_render_before_create.rs` (E2) | `csk003_s8b2a_e2_control_valid_header_renders`, `..._e2_render_refusal_creates_no_out_dir` | 2 ok |

- Ignored, not run (the same 7 as S8af, S8ag2 and S8b-1):
  - 5 in `crates/zkd-cli/tests/fetch_forgery_script.rs`: `csk003_ac7_fetch_forgery_genuine_copy_exits_0`, `..._tampered_copy_exits_1_and_is_never_left_usable`, `..._swapped_files_exit_1`, `..._one_missing_file_exits_1`, `..._tampered_cache_is_rechecked`. Reason in the attribute: "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)".
  - 2 in `crates/zkd-driver/tests/native.rs`: `native_all_vks_reproduce_the_committed_keys`, `native_all_prove_and_verify_both_flavours`. Reason: "needs NARGO/BB and the OZ checkout".

### AC8 (row 7)
Method: the three per-file SHA-256s were read from `pins/zk-diff-harness/forgeries.json` (`jq`, roles `proof`, `public_inputs`, `vk`) and the combined value from the SPEC 2.4 `**Value.**` line, at run time, into shell variables only. Every file under the repo root, tracked, untracked and git-ignored, was searched except `.git/`, `target/` and `.cache/`, for the lower-case and upper-case forms, binary files included. Neither the log nor this file holds any of the values (checked: no 64-hex string in `evidence-s8b2a-ac8.log` or `evidence-s8b2a-extra-scan.log`).

| Value | Files with a hit | Where | Not allowed |
|---|---|---|---|
| per-file `proof` | 13 | `forgeries.json`, `SPEC.md`, the locked `forgery_pins.rs` and `fetch_forgery_script.rs` (1 each); `work/CSK-003/UPSTREAM-FACTS.md`; 8 git-ignored S7/S7f logs in `work/CSK-003/logs/` | 0 |
| per-file `public_inputs` | 13 | the same 13 files | 0 |
| per-file `vk` | 13 | the same 13 files | 0 |
| combined | 3 | `crates/zkd-core/src/pins.rs` (1, line 22, inside `PINNED_COMBINED_SHA256` declared at line 20), `SPEC.md` (1), `work/CSK-003/UPSTREAM-FACTS.md` (1) | 0 |

The combined value is in neither locked test; no per-file value is in `pins.rs`; none of the five new test files holds any of the four values. **AC8 (as amended 2026-12-07): PASS.** The pinned `rev` values were not searched (not part of the amended AC8; the Test author's scan in `gaps-s8b2a.log` included them for the new files only).

Row 10, informational (outside AC8's scope): no file in `.cache/` holds the combined value. In this session's scratchpad (outside the repo), 12 text files hold it: copies of `SPEC.md` or `UPSTREAM-FACTS.md` inside earlier scratch workspaces (`b5`, `cmp`, `mut`, `specrev`, `v4`), and three 4-line hash lists, `ac8-hashes.txt`, `ac8.txt`, `spec-hashes.txt`, dated 2026-12-07 20:14Z to 21:07Z, which match the times of the Test author's AC8 scans. None of them is a security-review case file. Cargo target directories in the scratchpad were not searched.

### Red run (before implementation), read from the logs; not re-run
- `red-s8b2a.log` (Test author, 2026-12-07T21:03:50Z to 21:06:25Z, HEAD plus the spec and test files, no source change): `forgery_pins_loader.rs` and `regression_checks.rs` fail to compile on the missing API (`E0432`/`E0425`: `ForgeryPins`, `PINNED_COMBINED_SHA256`, `expected_for_regression`, `pins::forgeries`, `check_regressions`), the documented exception for tests written against an API that does not exist yet. `report_regression_checks.rs` compiles: the 2 controls pass, and `..._refuses_each_row_mismatch` and `..._refusal_writes_nothing_into_existing_out_dir` fail at run time because `zkd report` exited 0 and wrote output for every mismatched row. The rest of the workspace passed with the two compile-red files parked.
- Section [9b] of that log and `reference-check-s8b2a.log`: in a scratch copy with a throwaway reference API, the two compile-red files passed (5 and 10), and each of 16 mutants of the reference was killed (`reference-mutant-verdict-s8b2a.log` shows one: the control refusing `crash` verdicts). Read, not re-run.
- E1 and E2 files (fix round): no red on the S8b-2a code, by design; they guard against two named mutants. `mutants-s8b2a-gaps.log` (2026-12-07T22:28:18Z to 22:48:00Z, scratch copy): `regression_checks_second_artefact` 1 passed, 1 failed under the E1 mutant; `report_render_before_create` 1 passed, 1 failed under the E2 mutant; the earlier locked S8b-2a targets (10 and 4) still passed under those mutants. Read, not re-run.

### Hand-off claims compared with runs
There is no separate hand-off file. Claims are taken from the Lead's request, `green-s8b2a.log`, `green-s8b2a-checks.log`, `green-s8b2a-check-sh.log`, `gaps-s8b2a.log`, `mutants-s8b2a-gaps.log` and `REVIEW-S8b2a.md`.

| Claim | Recorded run | Result |
|---|---|---|
| Lead: `tests.lock` now 26 lines; 26 OK expected | rows 1, 8 | matches (26 OK; 21 earlier lines identical to HEAD, 5 appended) |
| Lead: 23 `csk003_s8b2a_*` tests, 5 + 10 + 2 + 4 + 2 | rows 2, 5, 6 | matches, all ok in all three runs |
| Implementer: full test run exit 0, 284 passed (`green-s8b2a.log`, 2026-12-07T21:17:49Z) | rows 5, 6 | consistent: 288 = 284 + the 4 E1/E2 tests, no other target changed. That run is older than the E1/E2 files and is not current evidence |
| Implementer: `cargo fmt --check` and clippy `-D warnings` exit 0 | rows 3, 4 | matches |
| Implementer: `check.sh` exit 0 | row 5 | matches |
| Test author: code diff unchanged by the E1/E2 round (`a868a697...ec8c3`) | row 8 | matches |
| Test author: E1 and E2 tests pass on the S8b-2a code | rows 2, 5, 6 | matches |
| Test author / REVIEW decisions: each E1/E2 test fails on its named mutant, the earlier locked tests pass under it | `mutants-s8b2a-gaps.log` only | backed by the Test author's recorded run; **not reproduced by the Verifier** |
| Test author: new files hold none of the pinned values | row 7 | matches (row 7 covers the whole repo, not only the new files) |
| REVIEW (security): "every bypass tried ... exits 1 with no output directory created" | none in `work/CSK-003/logs/` (the cases were deleted, per the review) | **unbacked by any recorded run**. The locked CLI tests (rows 2, 5, 6) cover their own inputs only |
| REVIEW (security): "AC8 grep clean" | the reviewer's grep is not recorded; row 7 is | unbacked as the reviewer's run; AC8 is clean in row 7 |
| REVIEW: the reviewer's scratch cases holding the combined value were deleted | row 10 (informational) | partly checkable: no file in `.cache/` or the scratchpad looks like a review case; where the cases were is not recorded |
| REVIEW (spec): every S8b-2a requirement implemented; E1 and E2 test gaps | none (review conclusions); E1/E2 closure via the mutant log above | not checkable by a run, beyond the tests passing |
| Implementer: the CLI checks before creating the directory and renders in memory first | read of the `main.rs` diff; `report_render_before_create` and `report_regression_checks` pass | matches for the tested inputs |

No discrepancy between a claim and a run, apart from the unbacked reviewer runs above and the row 2 failure, which no hand-off made a claim about.

### Findings for the Lead (no code or test changed)
1. **Row 2 failed.** The first full run on this tree exited 101 on three CSK-005 `process_group_timeout` tests, under a load average around 17 on 4 CPUs. Two later full runs passed. The S8b-2a tests passed in all three. The cause is not established; the CSK-005 tests' 300 ms timeout and 3 s bound may be sensitive to load [I]. This belongs to CSK-005, not S8b-2a; whether it blocks sign-off is the user's call.
2. A shell loop from earlier in this session (PID 489829, running about 12 h) polls `pgrep -f "cargo test --offline -p sik-zkd-core --test forgery_pins_loader"`, a pattern that matches its own command line, so it never ends. It writes no file and did not affect these runs [I]. The Verifier did not stop it.
3. `/tmp` is a 7.8 GB tmpfs with 5.7 GB used; this session's scratchpad holds 3.4 GB, mostly earlier cargo target directories (`target` 1.6 GB, and `v4`, `specrev`, `s8ag`, `s8ag2`, `mut`, `probe-target`, `cmp`, `target005` at 150 to 260 MB each). The Verifier wrote two small files there (a counts file and this section's draft) and deleted both.
4. `.cache/zk-diff-harness/test-scratch/run-matrix-writer` was (re)written during row 6 by the S8b-1 `run_matrix_writer_tests`; it is git-ignored and outside the tree hash.
5. Still open from the reviews, unchanged here: E3 (cell-table route around the publication guard), E4 and E5 (loader hardening), all S8b-3a; E6 (non-atomic writes, S9); E7 (doc line, S11); E8 (contract text, landed); E9 accepted.

### Not run, and why
- `zkd run` (any profile), any real verifier or adapter against any proof, `zkd forgery replay`, `fetch-forgery.sh` and its 5 ignored tests, the 2 `native.rs` tests: forbidden for this step by the Lead's instructions; `zkd run` is also forbidden before S9 by the contract. No forgery bytes were read or used. **Nothing here verified any proof or any artefact.**
- Anything networked: all cargo commands ran offline (`--offline` or `CARGO_NET_OFFLINE=true`). `cargo audit` not run (separate `serde_json` ticket; lockfiles unchanged, row 8).
- `cargo run -q -p sik-zkd-cli -- pins check` as its own row: `check.sh` runs the pins check (row 5); not repeated separately.
- `zkd report` by hand on real or synthetic files: the locked CLI tests run it (valid `/3`, historical `/2`, each mismatch, an existing output directory); no extra hand run was asked for.
- `build-adapters.sh --check` and full adapter builds: `adapters/` unchanged (row 8); `check.sh` ran `cargo check` on all 4.
- Mutation runs (the E1/E2 mutants, the 16 reference mutants) and the red state: read from the logs, not repeated.
- `process_group_timeout` in isolation or under controlled load: not run; the row 2 cause stays unmeasured.
- CI: not run for this tree (nothing pushed). A clean checkout or a second machine: not done.
- The reviews and the claims audit were not repeated.
- Scratch was kept small because `/tmp` is near its limit (Finding 3).

### What a green result here does not establish
- Anything about any verifier, any proof or the PR #38 artefact. No proof was verified. This is no soundness, zero-knowledge, audit or "no forgery found" evidence. G-ZK stays closed.
- That the suite is stable on this machine: one of three full runs failed in a CSK-005 test (Finding 1).
- That a regression row's verdict is true. `check_regressions` shows a row names the pinned artefact, revision, combined hash, SPEC 3.3 expectation and a published verifier. It does not show the bytes reached the verifier (S8b-3 run rule) or that the verdict was observed.
- That the pinned combined value is right. It is kept in SPEC 2.4 and in `PINNED_COMBINED_SHA256`, measured once by the Lead; the C9 test keeps the two equal, and no test re-measures it.
- That a report is complete. `zkd report` checks each row, not the set: a matrix missing the vulnerable control's row, or with a repeated row, passes.
- That unpublished verdicts cannot reach `report.md` or `report.json`: the cell table is not checked until S8b-3a (E3), and a library caller of `to_markdown` or `to_json` skips every pin check.
- That the `forgeries.json` loader enforces SPEC 2.4: as of S8b-2a it refuses unknown keys and unknown verifier ids only (E4, E5; S8b-3a).
- That the binary checks the files on disk: the pins and the constant are compiled in.
- That row violations are listed in `report.md` (S8b-2b) or affect the exit status of `zkd run` (S8b-3).
- That AC8 holds outside the searched area: `.git/`, `target/` and `.cache/` were not searched under AC8, and the pinned revs were not searched.
- That the ticket, AC8 or AC15 as a whole is complete: S8b-2b to S12 remain. The ticket is not marked done.

### Step S8b-2a, final re-run (2026-12-08)

Written by the Verifier after the claims-audit fix round (`REVIEW-claims.md`, S8b-2a section). Appended; nothing above was rewritten. It describes one tree, the one below. Logs: `work/CSK-003/logs/evidence-s8b2a-final-*.log` (git-ignored). Helper scripts: the earlier `s8b2a-evidence-scripts/` (`run.sh`, `tree.sh`, `count.sh`, `ac8.sh`, `unchanged.sh`; not edited since the earlier section) and three new ones in `s8b2a-final-scripts/` (`srcdiff.sh`, `snapshot.sh`, `find-earlier-pins.sh`). `run.sh` runs each command under `bash -o pipefail` and writes start (UTC), HEAD, the command and `/proc/loadavg` in the header, end, duration, load and exit code in the footer.

What changed since the earlier section, as the Lead stated it: doc comments only in `crates/zkd-core/src/pins.rs`; wording in `docs/zk-diff-harness/SPEC.md`, `work/CSK-003/CONTRACT.md`, `docs/zk-diff-harness/TASKS.md`, `work/CSK-003/REVIEW-S8b2a.md`, `work/CSK-003/REVIEW-claims.md`; no locked test changed. See "Source diff compared with the earlier record" for what the runs can and cannot confirm.

#### Tree and times
- HEAD `bb0a41fca99cb0d9e5e1257bdd83ef1d5f22ea42` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain`, identical in rows 0, 8 and 11:
```
 M crates/zkd-cli/src/main.rs
 M crates/zkd-core/src/pins.rs
 M crates/zkd-core/src/profile.rs
 M crates/zkd-report/src/lib.rs
 M docs/zk-diff-harness/SPEC.md
 M docs/zk-diff-harness/TASKS.md
 M work/CSK-003/CONTRACT.md
 M work/CSK-003/EVIDENCE.md
 M work/CSK-003/REVIEW-claims.md
 M work/CSK-003/tests.lock
?? crates/zkd-cli/tests/report_regression_checks.rs
?? crates/zkd-cli/tests/report_render_before_create.rs
?? crates/zkd-core/tests/forgery_pins_loader.rs
?? crates/zkd-report/tests/regression_checks.rs
?? crates/zkd-report/tests/regression_checks_second_artefact.rs
?? work/CSK-003/REVIEW-S8b2a.md
```
- **Tree identity for sign-off** (identical in `evidence-s8b2a-final-tree-before.log`, `-tree-after.log` and `-tree-end.log`, apart from the two vector mtimes):
  - SHA-256 of `git diff HEAD -- . ':!work/CSK-003/EVIDENCE.md'`: `3d075712652863ca81eab0da43abee9d8e72b8a11bda2c19f9768c6dee57f222`.
  - Content hash (same method as before: sha256 over the sorted `sha256sum` list of tracked plus untracked-unignored files): everything except this file `d547a4cf508a99ade67155cbef806354d465b18b4a475f0df582b2d05693be53`; everything outside `work/` `f02fc0b3102f49883092f904ffbb3af77125acc43163ae08171764b4e563099c`.
  - Whole-tree `git diff HEAD` before this subsection was appended: `c2cdaef1373b119bacd1ce4f22cd9277845eb0a4a923f04278cf3290137bfb64`; this file was `760566d9f177715b76a8fe181e8c7a5f7b310b2d25dcec5b2752c300785fbc96`. Both change with this subsection.
- SHA-256 of each untracked file:

| File | SHA-256 | Same as the earlier section |
|---|---|---|
| `crates/zkd-cli/tests/report_regression_checks.rs` (locked) | `15a6fbf5b513ae4ccdaed39ee0f5143a8f82795fb1b3910cccd7ae409e15e843` | yes |
| `crates/zkd-cli/tests/report_render_before_create.rs` (locked) | `e607ca880435bdf80ecab46fba1d54ce07ef3e2c3a49fea6fe7d87aa42aee0e3` | yes |
| `crates/zkd-core/tests/forgery_pins_loader.rs` (locked) | `0304d57986ccd70a83c2b95c8cece8d768342b6834d084e619e60ccae8ffde85` | yes |
| `crates/zkd-report/tests/regression_checks.rs` (locked) | `9adb68f1bdbb16db0d89684d69167bf2b68b9c6a659e0527015749e369623c84` | yes |
| `crates/zkd-report/tests/regression_checks_second_artefact.rs` (locked) | `c46a9d4ef12b44d57baf6f4c565b7656ca29ecb9239dc12b2794b84201f6efca` | yes |
| `work/CSK-003/REVIEW-S8b2a.md` | `c58c200ddc1e548fd33f1ee5bf319673650a936ac76df27b2b4614e9e0c6384c` | no (was `28610715...`) |

- Modified tracked files: `main.rs` `344c44bc...`, `profile.rs` `460ef22f...`, `zkd-report/src/lib.rs` `fafbcc65...`, `tests.lock` `293f1287...` (all four the same as the earlier section); `pins.rs` `824131bce6e6900e2f55cb36dfc07469c26860b25c0a9364f47fcd6b37b785ad` (was `e60c0039...`); `SPEC.md` `cf00fd97...` (was `ed9b228f...`); `CONTRACT.md` `8edb9dfd...` (was `a5bf376c...`); `TASKS.md` `21f6e849...` and `REVIEW-claims.md` `b3c709c1...` (not modified at the earlier section). Full values in `evidence-s8b2a-final-tree-before.log`.
- Last edit before the runs: outside `work/`, 2026-12-08T09:41:33Z (`docs/zk-diff-harness/TASKS.md`; `SPEC.md` 09:40:51Z; the only code file edited, `pins.rs`, 09:38:16Z); inside `work/` (this file aside), 09:41:24Z (`CONTRACT.md`). `check.sh` rewrote the two engine vector files during row 5 (mtime 09:52:04Z) with unchanged content (row 9: `git diff --exit-code HEAD -- vectors` exit 0; content hashes equal in rows 0 and 8).
- Verifier runs: 2026-12-08T09:44:21Z to 09:57:57Z. All times UTC. Every run started after the last edit. 4 CPUs.

| # | Command (each run with set -o pipefail) | Exit | Start (UTC) | Duration | 1-min load at start | Log |
|---|---|---|---|---|---|---|
| 0 | Tree identity (`tree.sh`) | 0 | 09:44:21 | 1 s | 14.35 | `evidence-s8b2a-final-tree-before.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (26 of 26 lines OK) | 09:44:23 | 0 s | 14.88 | `evidence-s8b2a-final-lock.log` |
| 2 | `cargo test --offline --workspace --no-fail-fast` | 0 (288 passed, 0 failed, 7 ignored; 50 targets; load at end 20.84) | 09:44:28 | 221 s | 14.81 | `evidence-s8b2a-final-test.log`; counts `-final-test-counts.log`; process snapshots `-final-load-before-row2.log`, `-final-load-after-row2.log` |
| 3 | `cargo fmt --all -- --check` | 0 | 09:48:27 | 4 s | 18.95 | `evidence-s8b2a-final-fmt.log` |
| 4 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 (no warning) | 09:48:31 | 38 s | 18.95 | `evidence-s8b2a-final-clippy.log` |
| 5 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed"; its `cargo test --workspace`: 288 passed, 0 failed, 7 ignored, per-target counts identical to row 2) | 09:49:13 | 212 s | 17.79 | `evidence-s8b2a-final-check-sh.log`; counts `-final-check-sh-counts.log`; comparison `-final-check-sh-counts-diff.log` |
| 6 | AC8 search (`ac8.sh`, unchanged script) | 0 (PASS) | 09:52:58 | 13 s | 19.17 | `evidence-s8b2a-final-ac8.log` |
| 7 | Source diff against the earlier record (`srcdiff.sh`) | 0 (see below) | 09:53:11 | 1 s | 19.37 | `evidence-s8b2a-final-srcdiff.log` |
| 8 | Tree identity after the runs (`tree.sh`) | 0 (identity lines identical to row 0; only the two vector mtimes differ) | 09:53:12 | 1 s | 19.34 | `evidence-s8b2a-final-tree-after.log` |
| 9 | Unchanged files (`unchanged.sh`): `Cargo.lock`, every `Cargo.toml`, `adapters`, `reports`, `schemas`, `pins`, `vectors`, `zkd-core/src/lib.rs`, `matrix.rs`; `tests.lock` first 21 lines against HEAD; other tickets' `tests.lock` | 0 (all unchanged; nothing untracked under them; 21 lines identical to HEAD, 26 lines; `work/CSK-005/tests.lock` unchanged) | 09:53:44 | 1 s | 19.45 | `evidence-s8b2a-final-unchanged.log` |
| 10 | Informational: is PID 489829 (earlier Finding 2) still running | 0 ("no process with PID 489829") | 09:53:45 | 1 s | 19.45 | `evidence-s8b2a-final-pid-check.log` |
| 11 | Search for a copy of the earlier `pins.rs` (`find-earlier-pins.sh`) | 0 (0 copies found) | 09:54:22 | 206 s | 19.78 | `evidence-s8b2a-final-earlier-pins-search.log` |
| 12 | Tree identity at the end (`tree.sh`) | 0 (identical to row 8) | 09:57:55 | 2 s | 29.97 | `evidence-s8b2a-final-tree-end.log` |

The full run did not fail this time; nothing was re-run to get a pass. Row 2 is the only `cargo test` run made directly in this re-run; row 5 runs the suite again inside `check.sh`.

#### Test counts (row 2; row 5 gives the same per-target counts)
- Total 288 passed, 0 failed, 7 ignored, 50 targets. Per-target counts identical to the earlier section's row 6 (`evidence-s8b2a-final-counts-diff.log`: "identical", whitespace and hash suffixes normalised) and to row 5 (`-final-check-sh-counts-diff.log`).
- `process_group_timeout` (CSK-005): 6 of 6 in row 2 (1-min load 14.81 at start, 20.84 at end) and in row 5 (17.79 at start).
- Every `csk003_s8b2a_*` test, **23 of 23 ok** in row 2 and in row 5 (5 + 10 + 2 + 4 + 2):

| File (locked) | Tests | Row 2 | Row 5 |
|---|---|---|---|
| `crates/zkd-core/tests/forgery_pins_loader.rs` | `csk003_s8b2a_forgeries_loader_matches_raw_json`, `..._forgeries_loader_refuses_unknown_keys`, `..._forgeries_loader_refuses_unknown_verifier_ids`, `..._pinned_combined_constant_equals_spec_2_4`, `..._expected_for_regression_equals_spec_3_3` | 5 ok | 5 ok |
| `crates/zkd-report/tests/regression_checks.rs` | `csk003_s8b2a_control_synthetic_pins_pass`, `..._v2_and_empty_regressions_pass`, `..._checks_its_arguments_not_the_embedded_pins`, `..._artefact_id_not_pinned_refused`, `..._source_rev_not_pinned_rev_refused`, `..._artefact_sha256_not_combined_value_refused`, `..._artefact_absent_from_combined_refused`, `..._unpublished_verifier_refused`, `..._expected_not_spec_3_3_refused`, `..._every_verifier_expected_pair_off_spec_refused` | 10 ok | 10 ok |
| `crates/zkd-report/tests/regression_checks_second_artefact.rs` | `csk003_s8b2a_e1_control_pr38_libra_forged_row_passes`, `..._e1_second_artefact_without_spec_3_3_row_refused` | 2 ok | 2 ok |
| `crates/zkd-cli/tests/report_regression_checks.rs` | `csk003_s8b2a_cli_report_renders_valid_v3`, `..._cli_report_renders_historical_v2`, `..._cli_report_refuses_each_row_mismatch`, `..._cli_report_refusal_writes_nothing_into_existing_out_dir` | 4 ok | 4 ok |
| `crates/zkd-cli/tests/report_render_before_create.rs` | `csk003_s8b2a_e2_control_valid_header_renders`, `..._e2_render_refusal_creates_no_out_dir` | 2 ok | 2 ok |

- Ignored, not run: the same 7 as before (5 in `fetch_forgery_script.rs`, "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"; 2 in `native.rs`, "needs NARGO/BB and the OZ checkout").

#### AC8 (row 6)
Same unchanged script and method as the earlier "AC8" (values read at run time into shell variables, never printed; whole repo except `.git/`, `target/`, `.cache/`; lower and upper case).

| Value | Files with a hit | Not allowed |
|---|---|---|
| per-file `proof` | 13 (the same 13 files as before) | 0 |
| per-file `public_inputs` | 13 (the same) | 0 |
| per-file `vk` | 13 (the same) | 0 |
| combined | 3: `crates/zkd-core/src/pins.rs` (1, now line 24, inside `PINNED_COMBINED_SHA256` declared at line 22; was 22 and 20), `SPEC.md` (1), `work/CSK-003/UPSTREAM-FACTS.md` (1) | 0 |

The combined value is in neither locked test (0 and 0); no per-file value is in `pins.rs` (0). `TASKS.md`, `REVIEW-claims.md` and `REVIEW-S8b2a.md` hold none of the four values. **AC8 (as amended 2026-12-07): PASS.** None of the four values is in any `evidence-s8b2a-final-*` log or `s8b2a-final-scripts/` file (checked by count after the runs: 0) or in this subsection.

#### Source diff compared with the earlier record (rows 7, 11)
- SHA-256 of `git diff -- 'crates/*/src/*'`: now `6916a6c6f457411c570be03f089eb2f24ac70ff401d3a055a708ceff9d1520ca`; earlier `a868a69758d5dbbf269215e248d26c7c7be65220f4be29653a901752ed2ec8c3`. They differ, as expected after an edit.
- Of the four changed source files, `main.rs`, `profile.rs` and `zkd-report/src/lib.rs` are byte-identical to the earlier record; only `pins.rs` differs. No other file under `crates/*/src/` is changed or untracked.
- `pins.rs` numstat against HEAD: earlier 62 added, 0 removed; now 70 added, 0 removed. The other three unchanged (11/2, 12/0, 49/0).
- Lines of the current `pins.rs` diff against HEAD: added 31 comment lines (trimmed line starts with `//`), 5 blank, 34 code; removed none. The 34 code lines are listed in the log (64-hex value masked): the `FORGERIES_JSON` constant, `PINNED_COMBINED_SHA256` (4 lines), the `ForgeryFile`, `ForgeryArtefact` and `ForgeryPins` structs with their derive and `deny_unknown_fields` attributes, and `forgeries()`.
- **Not confirmed: that the change since the earlier section is doc comments only.** The earlier section recorded the source diff's SHA-256 and numstat, not its text, and no copy of the earlier `pins.rs` (`e60c0039...`) exists in the places searched in row 11: `work/`, `.cache/`, this project's session scratch root (target directories skipped), `~/.claude/file-history`, the repo's 26 unreachable git blobs and the git stash (0 matches). So the earlier-to-now diff of `pins.rs` cannot be shown. What the runs do show is consistent with a comment-only change but does not prove it: the three other source files are identical, 8 lines were added and none removed relative to HEAD, the code lines are the S8b-2a API the locked tests use, and fmt, clippy and all tests pass. An edit to one of the code lines added in S8b-2a that keeps the line count would not show in these numbers. For any later comparison: SHA-256 of `pins.rs` with comment-only lines removed (`grep -vE '^[[:space:]]*//'`) is `3d820902c5cf2ee6e218b5d3af6aa9d8f12e0ea8ac7199da76aed20fdc884cce`.

#### Corrections to the earlier section
From the claims audit (`REVIEW-claims.md`, S8b-2a section). The earlier text stays as written; these lines correct it.
- **F3.** The earlier section says `process_group_timeout` "was not re-run in isolation". After that section was written, the Lead ran `process_group_timeout` alone 3 times, 6 of 6 each, at 1-minute load 11.69, 13.13 and 13.04 (`logs/lead-s8b2a-pgt-rerun.log`, 08:56:55Z to 08:57:08Z). That log records no command, no `pipefail`, no HEAD and no exit status: it is information, not evidence. In this re-run the target passed 6 of 6 in rows 2 and 5 (load 14.81 and 17.79 at start). The cause of the earlier row 2 failure stays an inference [I]: neither these passes nor the Lead's re-runs measure it.
- **F4.** The earlier section lists "a git fetch" among the other programs on the machine. No log shows a git fetch; that item is withdrawn. What `evidence-s8b2a-load-after-row2.log` (08:48:17Z) shows: load 16.65 / 16.80 / 10.15 on 4 CPUs and the 14 busiest processes: `ps`, one process named `MainThread` (77.1 % CPU), three `node (vitest)` processes, `pnpm`, `rustc` and `cargo` (7 and 9 s old, so started after row 2 ended at 08:47:45Z and before row 3 at 08:48:22Z; not a Verifier row), three `brave` processes, two `bash`, and `claude`. No `git` process is in it.
- **F12.** The header at the top of this file says the file "holds four sections"; that is stale since S8b-1 (it now holds Step S2, S7, S8a, S8a fix round 2, S8b-1 and S8b-2a, this re-run included). The header was not edited; Verifiers only append. In the earlier Finding 2, "running about 12 h" is [I: observed by the Verifier, not logged]. In this re-run no process with PID 489829 exists (row 10); when or by whom it was stopped is not known.

#### Hand-off claims compared with runs
| Claim (Lead's request for this re-run) | Recorded run | Result |
|---|---|---|
| `tests.lock`: 26 OK | row 1 | matches |
| No locked test changed | rows 0, 1, 9 | matches: `tests.lock` hash unchanged, 26 OK, first 21 lines identical to HEAD, the five new locked files byte-identical to the earlier record, `work/CSK-005/tests.lock` unchanged |
| 23 `csk003_s8b2a_*` tests | rows 2, 5 | matches, 23 ok in both |
| Code change: doc comments only, in `pins.rs` only | rows 7, 11 | **partly backed.** Only `pins.rs` changed among source files (backed). "Doc comments only" is **not backed by any run**: the earlier version is not recorded anywhere searched |
| Wording-only changes in `SPEC.md`, `CONTRACT.md`, `TASKS.md`, `REVIEW-S8b2a.md`, `REVIEW-claims.md` | rows 0, 9 | these five files changed (hashes; numstat `SPEC.md` 28/1 to 30/1, `CONTRACT.md` 158/8 to 161/8, `TASKS.md` 2/1, `REVIEW-claims.md` 21/0 against HEAD). That the changes are wording only was **not checked**: the Verifier did not review their content; none is compiled; AC8 holds over them (row 6) |
| `REVIEW-claims.md` F3: Lead's 3 runs, 6/6 each, load 11.7 to 13.1 | `lead-s8b2a-pgt-rerun.log` (read) | matches the log's content; the log is information, not evidence (see F3 above) |

#### Not run, and why
- The same exclusions as the earlier section's "Not run, and why": no `zkd run`, no verifier or adapter against any proof, no `zkd forgery replay`, no `fetch-forgery.sh` and its 5 ignored tests, no `native.rs` tests, nothing networked (all cargo commands offline), no `cargo audit`, no `build-adapters.sh`, no CI, no clean checkout or second machine. **Nothing here verified any proof or any artefact.** No forgery bytes were read.
- Mutation runs and the red state: not repeated (read from the logs in the earlier section).
- `process_group_timeout` alone or under controlled load: not run by the Verifier.
- The earlier informational scan of `.cache/` and the scratchpad for the combined value (earlier row 10): not repeated.
- A content review of the wording changes in the five documents: not done; outside a Verifier run.
- The reviews and the claims audit: not repeated.

#### What a green result here does not establish
- Everything in the earlier section's "What a green result here does not establish" still applies.
- That the `pins.rs` change since the earlier section is comment-only (see "Source diff compared with the earlier record").
- That the suite is stable on this machine under load. Across the two S8b-2a trees, full runs: one failed (earlier row 2, three `process_group_timeout` tests), four passed (earlier rows 5 and 6, rows 2 and 5 here). Load at the start of each passing run here was 14.8 to 17.8 on 4 CPUs.
- That the five changed documents are accurate or wording-only.
- That the ticket, AC8 or AC15 as a whole is complete: S8b-2b to S12 remain. The ticket is not marked done.

## Step S8b-2b (render side of the regression-row checks, with the G1/G3 fix round)

Written by the Verifier (ENGINEERING section 4, step 7). Appended; nothing above was rewritten. It describes one tree, the one below. Logs: `work/CSK-003/logs/evidence-s8b2b-*.log` (git-ignored). Helper scripts: the unchanged S8b-2a scripts `s8b2a-evidence-scripts/run.sh`, `tree.sh` and `ac8.sh`, and three new ones in `s8b2b-evidence-scripts/` (`count.sh`, `fp.sh`, `logscan.sh`). `run.sh` runs each command under `bash -o pipefail` and writes start (UTC), HEAD, the command and `/proc/loadavg` in the header, end, duration, load and exit code in the footer. The Test author's and Implementer's logs (`red-s8b2b*.log`, `green-s8b2b*.log`) were read, not re-run or overwritten.

### Tree and times
- HEAD `63e8cc33bd912582224da7281653aa44a77e762e` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain`, identical in rows 0 and 8:
```
 M crates/zkd-report/src/lib.rs
 M work/CSK-003/CONTRACT.md
 M work/CSK-003/tests.lock
?? crates/zkd-report/tests/regression_violations.rs
?? crates/zkd-report/tests/violations_hostile_text.rs
?? work/CSK-003/REVIEW-S8b2b.md
```
- **Tree identity for sign-off** (identical in `evidence-s8b2b-tree-before.log` and `-tree-after.log`; only the two vector mtimes differ, see below):
  - SHA-256 of `git diff HEAD -- . ':!work/CSK-003/EVIDENCE.md'`: `a2f8d1adf1c7d577ea76118ad8b9d281207752404068c374f81f4512257911fe`. Before this section was appended, `git diff HEAD` of the whole tree gave the same value (EVIDENCE.md was unmodified against HEAD); with this section appended, only the whole-tree value changes.
  - Content hash (same method as S8b-1 and S8b-2a: sha256 over the sorted `sha256sum` list of tracked plus untracked-unignored files): everything except this file `85c99bad416d7e5c871e7808266813dd53a729f56fc16d665d125b3fdb9523a1`; everything outside `work/` `64b0199492afc5ee2fe22a460a5f17c26f56d69c295bc53b1368f21dd91217f5`.
  - This file was `e5162f739dae59026078bd91ff9673c362ce87b4fbe4da242e46c78c1421a3b6` before this section was appended.
- SHA-256 of each changed and untracked file (identical before and after the runs):

| File | SHA-256 |
|---|---|
| `crates/zkd-report/src/lib.rs` (modified) | `e3ea52d0b5e746b225f72621bf0c24e93ebee5936149d7671eabebc3ef548b4c` |
| `crates/zkd-report/tests/regression_violations.rs` (untracked, locked) | `1361c404deaf066fc6b62d24324d15e242305e73e19a5d6c64af495446d508fe` |
| `crates/zkd-report/tests/violations_hostile_text.rs` (untracked, locked) | `29f5dc8f14726d278e7530d6f44e4377cd674b360bdd066c73a5b4a36343120c` |
| `work/CSK-003/REVIEW-S8b2b.md` (untracked) | `4f91048144080bd4a303f4522dd50b5cdd0ad4bc724cbcf793bab049467ff550` |
| `work/CSK-003/tests.lock` (modified) | `bfe101ef5b6835e5706a405657d823fee09aa927b4bb803276d585a0f7b6a2ed` |
| `work/CSK-003/CONTRACT.md` (modified) | `c64eb041ec33fabfa0d4d3b2a5f49ea3d532c6508a82c41a14a20a14a85d5a37` |

- **Fingerprint for an exact later comparison** (row 7, `evidence-s8b2b-fingerprint.log`). `crates/zkd-report/src/lib.rs` is the only changed file under `crates/*/src/`; nothing untracked there.
  - SHA-256 of `git diff HEAD -- 'crates/*/src/*'`: `a6ac8dc5d9d38351705d49e9320607fa6e977e0592c512e12f2407d6eabddfb8`.
  - `lib.rs` with comment-only lines removed (`grep -vE '^[[:space:]]*//'`): `f0200011067038b5416ee48285c8b0e65cee2341edaefc7bfa18c85a8502a5c2`; with comment-only and blank lines removed (`grep -vE '^[[:space:]]*(//|$)'`): `cf159560263d46d52798c5e538b881cd97ebeb9804a63fd394bcf7dbe3c1efbf`; HEAD's `lib.rs` with comment-only lines removed: `b8623959e884dc32ef4e077ef0676061f2f9678b55482e8c3e0ee8572dc44dc6`.
  - The log also lists every added and removed code line of the diff (comments and blanks excluded) and the hunk headers, so a later "comments only" or "no code change" claim can be checked line by line, not only by count.
- Last edit before the runs: outside `work/`, 2026-12-08T13:27:10Z (`crates/zkd-report/src/lib.rs`; last test file `violations_hostile_text.rs` 12:57:52Z); inside `work/` (this file aside), 14:09:53Z (`CONTRACT.md`; `REVIEW-S8b2b.md` 14:07:18Z, `tests.lock` 13:25:35Z). `check.sh` rewrote the two engine vector files during row 5 (mtime 14:16:44Z) with unchanged content (`git status` clean for them in row 8; the diff hash and the content hashes are equal in rows 0 and 8).
- Verifier runs: 2026-12-08T14:11:45Z to 14:17:58Z, plus rows 11 and 12 after this section was written (see the end of this section). All times UTC. Every run started after the last edit. 4 CPUs.

| # | Command (each run with set -o pipefail) | Exit | Start (UTC) | Duration | 1-min load start / end | Log |
|---|---|---|---|---|---|---|
| 0 | Tree identity (`s8b2a-evidence-scripts/tree.sh`, unchanged) | 0 | 14:11:45 | 1 s | 6.75 / 6.75 | `evidence-s8b2b-tree-before.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (28 of 28 lines OK) | 14:11:46 | 0 s | 6.75 / 6.75 | `evidence-s8b2b-lock.log` |
| 2 | `cargo test --offline --workspace --no-fail-fast` | 0 (301 passed, 0 failed, 7 ignored; 52 targets) | 14:11:51 | 123 s | 6.61 / 12.46 | `evidence-s8b2b-test.log`; counts `evidence-s8b2b-test-counts.log` |
| 3 | `cargo fmt --all -- --check` | 0 | 14:14:17 | 4 s | 11.49 / 11.37 | `evidence-s8b2b-fmt.log` |
| 4 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 (no warning; nothing recompiled, artefacts up to date; waited briefly for the package-cache lock held by another project's cargo) | 14:14:21 | 5 s | 11.37 / 11.82 | `evidence-s8b2b-clippy.log` |
| 5 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed": TypeScript; Rust fmt, clippy and `cargo test --workspace` 301 passed, 0 failed, 7 ignored, per-target counts identical to row 2; engine ticket ids, claims, vector regeneration and schema; `cargo check` on the 4 adapters) | 14:14:37 | 134 s | 13.49 / 8.41 | `evidence-s8b2b-check-sh.log`; counts `evidence-s8b2b-check-sh-counts.log`; comparison `evidence-s8b2b-counts-compare.log` |
| 6 | AC8 search (`s8b2a-evidence-scripts/ac8.sh`, unchanged) | 0 (PASS) | 14:17:06 | 8 s | 8.64 / 8.75 | `evidence-s8b2b-ac8.log` |
| 7 | Source fingerprint, measured size, unchanged files (`s8b2b-evidence-scripts/fp.sh`) | 0 (see "Size" and "Unchanged files") | 14:17:18 | 1 s | 8.61 / 8.61 | `evidence-s8b2b-fingerprint.log` |
| 8 | Tree identity after the runs (`tree.sh`) | 0 (identity lines identical to row 0; only the two vector mtimes differ) | 14:17:27 | 1 s | 8.34 / 8.34 | `evidence-s8b2b-tree-after.log` |
| 9 | Informational: `cargo tree --offline -p sik-zkd-verifiers -e normal,dev,build -i sik-zkd-report` | 0 for the shell; the `cargo tree -i` inside exits 101, "package ID specification `sik-zkd-report` did not match any packages" (not in that crate's graph) | 14:17:50 | 2 s | 7.57 / 7.57 | `evidence-s8b2b-deps.log` |
| 10 | Informational: workspace crates in the `sik-zkd-verifiers` graph (normal, dev, build) | 0 (`sik-zkd-core`, `sik-zkd-verifiers` only) | 14:17:57 | 1 s | 7.28 / 7.28 | `evidence-s8b2b-deps2.log` |

Row 2 passed, so the workspace was not run a second time (the Lead's instruction: a second run only after a failure). Row 5 runs the suite again inside `check.sh`. Load during these runs was lower than in the S8b-2a runs (6.6 to 13.5 at the start of a row, against 14.4 to 19.8 then).

### Test counts (row 2; row 5 gives the same per-target counts, checked by `diff`)
- Total 301 passed, 0 failed, 7 ignored, 52 targets. Against the S8b-2a final re-run (`evidence-s8b2a-final-test-counts.log`, 288 passed, 50 targets) the only per-target differences are the two new targets `regression_violations` (9) and `violations_hostile_text` (4) (`evidence-s8b2b-counts-compare.log`).
- CSK-005 wall-clock targets: `process_group_timeout` 6 of 6 and `timeout_fix_round` 6 of 6, in row 2 (load 6.61 at start, 12.46 at end) and in row 5 (13.49 at start). The known load failure (TASKS follow-up L1) did not occur in these runs.
- Every `s8b2b_*` test, **13 of 13 ok** in row 2 and in row 5 (9 + 4):

| File (locked) | Test | Row 2 | Row 5 |
|---|---|---|---|
| `crates/zkd-report/tests/regression_violations.rs` | `s8b2b_fixed_pin_accept_alone_is_listed_and_none_recorded_is_absent` | ok | ok |
| | `s8b2b_vulnerable_control_reject_alone_is_listed_and_none_recorded_is_absent` | ok | ok |
| | `s8b2b_row_and_cell_violations_are_both_listed` | ok | ok |
| | `s8b2b_matching_rows_and_clean_cells_print_none_recorded` | ok | ok |
| | `s8b2b_cell_violation_alone_hides_none_recorded` | ok | ok |
| | `s8b2b_every_verdict_against_every_expected_at_each_row_index` | ok | ok |
| | `s8b2b_violating_row_detail_line_break_adds_no_line` | ok | ok |
| | `s8b2b_v2_documents_keep_the_cell_rule` | ok | ok |
| | `s8b2b_historical_v2_rendering_is_unchanged` (G1 control) | ok | ok |
| `crates/zkd-report/tests/violations_hostile_text.rs` (G2) | `s8b2b_g2_violating_row_artefact_id_cannot_change_report_md_structure` | ok | ok |
| | `s8b2b_g2_violating_row_detail_cannot_change_report_md_structure` | ok | ok |
| | `s8b2b_g1_violating_cell_detail_cannot_change_report_md_structure` | ok | ok |
| | `s8b2b_g1_violating_cell_case_name_cannot_change_report_md_structure` | ok | ok |

- G1 control in `lib.rs`: the unit test `tests::markdown_leads_with_the_notice_and_lists_violations` ok in rows 2 and 5. The A1 test `csk003_ac9_a1_regression_row_strings_cannot_change_report_md_structure` ok in rows 2 and 5.
- Ignored, not run: the same 7 as S8b-2a (5 in `fetch_forgery_script.rs`, "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"; 2 in `native.rs`, "needs NARGO/BB and the OZ checkout").

### AC8 (row 6)
Same unchanged script and method as the S8b-2a "AC8" (values read at run time into shell variables, never printed; every file under the repo root, tracked, untracked and git-ignored, except `.git/`, `target/`, `.cache/`; lower and upper case).

| Value | Files with a hit | Not allowed |
|---|---|---|
| per-file `proof` | 13 (the same 13 files as in S8b-2a: `forgeries.json`, `SPEC.md`, the locked `forgery_pins.rs` and `fetch_forgery_script.rs`, `work/CSK-003/UPSTREAM-FACTS.md`, 8 git-ignored S7/S7f logs) | 0 |
| per-file `public_inputs` | 13 (the same) | 0 |
| per-file `vk` | 13 (the same) | 0 |
| combined | 3: `crates/zkd-core/src/pins.rs` (1, line 24, inside `PINNED_COMBINED_SHA256` declared at line 22), `SPEC.md` (1), `work/CSK-003/UPSTREAM-FACTS.md` (1) | 0 |

The combined value is in neither locked test (0 and 0); no per-file value is in `pins.rs` (0). The two new locked test files, `lib.rs`, `CONTRACT.md` and `REVIEW-S8b2b.md` hold none of the four values. **AC8 (as amended 2026-12-07): PASS.** Row 11 counts the values in this step's logs, scripts and this file (see the end of this section).

### Size (row 7)
- Measured production size of S8b-2b, `git diff HEAD --numstat -- 'crates/*/src/*'`: **63 added, 12 removed**, all in `crates/zkd-report/src/lib.rs`. Contract estimate: ~30 [E], with G1 and G3 about 35 [E].
- Split of the 63 added lines: 41 code, 21 comment, 1 blank. Of the 12 removed: 5 code, 7 comment. So the code lines alone (41) are about 6 over the ~35 estimate; with comments the change is about 1.8 times the estimate. Still under the ~100 split threshold.
- What the code lines are (listed in the log): `RegressionRow` added to the import; the private `row_violates` (7 lines); the row-violation filter and the changed "None recorded." condition; the cell table's case name and `detail` now written with `md_text_cell` (G1, two call sites, replacing `case` and `c.detail.replace('|', "\\|")`); the new row-violation table (header, `md_code_cell(&r.artefact_id)`, verifier key, expectation, verdict glyph, `md_text_cell(&r.detail)`). The disagreement table of "Agreement with the native reference" (HEAD lines 338 to 389) is outside every hunk: unchanged, as the user decided.

### Unchanged files (row 7)
- `git diff --exit-code HEAD` on `Cargo.lock`, every `Cargo.toml`, `adapters`, `reports`, `schemas`, `pins`, `vectors`, `docs` and `crates/zkd-core/src/matrix.rs`: exit 0 (no `RegressionRow::is_violation()` was added; the contract made it optional).
- Under `crates/`, besides `lib.rs`, only the two untracked locked test files.
- `tests.lock`: 28 lines; its first 26 lines identical to HEAD; the 2 appended lines carry the SHA-256s of the two new test files shown in the table above. `work/CSK-005/tests.lock` unchanged.

### Red run (before implementation), read from the logs; not re-run
- `red-s8b2b.log` (Test author, start 2026-12-08T11:27:05Z, HEAD 63e8cc3 plus only `regression_violations.rs`, load 23.09): 5 of the 9 tests fail at run time (`..._fixed_pin_accept_alone_...`, `..._vulnerable_control_reject_alone_...`, `..._row_and_cell_violations_are_both_listed`, `..._violating_row_detail_line_break_adds_no_line`, `..._every_verdict_against_every_expected_at_each_row_index`); 4 pass (`..._matching_rows_and_clean_cells_print_none_recorded`, `..._cell_violation_alone_hides_none_recorded`, `..._v2_documents_keep_the_cell_rule`, `..._historical_v2_rendering_is_unchanged`), which hold for the old code by design (controls).
- `red-s8b2b-g2.log` (Test author, 12:58:46Z, fix round, test first, on the S8b-2b code before G1): `s8b2b_g1_violating_cell_case_name_...` and `s8b2b_g1_violating_cell_detail_...` FAILED; `s8b2b_g2_violating_row_artefact_id_...` and `s8b2b_g2_violating_row_detail_...` ok. This matches the contract's "Red before G1" item (cell cases fail, row cases pass and guard).
- `red-s8b2b-g2-satisfiability.log` (scratch copy with a reference G1 fix): all 13 `s8b2b_*` pass, exit 0. `red-s8b2b-g2-mutants.log`: 6 mutants of that reference, each exit 101 with at least one `s8b2b_*` failure: M1 (cells joined to one line only) the two g1 tests and the `lib.rs` unit test; M2 and M3 (row `detail` joined only) the g2 row-detail test (M3 also the B2 and A1 tests); M4 and M5 (raw `artefact_id`) the g2 row-artefact-id test (M5 also A1); M6 (raw case name) the g1 case-name test. Read, not re-run.

### Hand-off claims compared with runs
There is no separate hand-off file. Claims are taken from the Lead's request, `green-s8b2b-g1.log`, `green-s8b2b-g1-checks.log`, `REVIEW-S8b2b.md` and `CONTRACT.md`.

| Claim | Recorded run | Result |
|---|---|---|
| Lead: HEAD 63e8cc3; uncommitted `lib.rs`, the two locked tests, `CONTRACT.md`, `tests.lock`, `REVIEW-S8b2b.md` | rows 0, 8 | matches exactly |
| Lead: `tests.lock` 28 lines, 28 OK | rows 1, 7 | matches (first 26 identical to HEAD, 2 appended) |
| Lead: 13 S8b-2b tests, 9 in `regression_violations`, 4 in `violations_hostile_text` | rows 2, 5 | matches, 13 ok in both |
| Lead: S8b-2a committed at 63e8cc3, "CI green" | none | **not backed by any run here**: no CI log was read or run (no network). HEAD equal to 63e8cc3 is backed (row 0) |
| Lead: CSK-005 wall-clock tests may fail under high load | rows 2, 5 | did not occur here: both targets 6 of 6 in both runs (load 6.6 to 13.5) |
| Implementer: full workspace run on the G1 code (`green-s8b2b-g1.log`, 13:27:19Z to 13:30:44Z) | that log | **its full run failed**: exit 101, `process_group_timeout` 4 passed, 2 failed (`ac6_reply_then_held_pipe_is_crash_timeout_never_accept`, `ac7_setsid_descendant_holding_pipes_does_not_block_verify`), load 18.71 at start; 299 passed in total. Its pass is a re-run of that one target alone (13:31:19Z, 6 of 6, exit 0), a narrowed run. Neither is current evidence; rows 2 and 5 are |
| Implementer: `cargo fmt --check` and clippy `-D warnings` exit 0 (`green-s8b2b-g1-checks.log`) | rows 3, 4 | matches |
| REVIEW: both reviewers report `cargo test -p sik-zkd-report` passing | none recorded (their own sessions, partial) | unbacked as the reviewers' runs; superseded by the full runs in rows 2 and 5 |
| REVIEW (spec): `sik-zkd-verifiers` does not depend on `sik-zkd-report` | rows 9, 10 | matches (normal, dev and build edges) |
| REVIEW re-review (spec): G1 done exactly, disagreement table untouched | row 7 (diff read) | matches as a read of the diff: two `md_text_cell` call sites in the Violations cell table; no hunk in the disagreement-table code |
| REVIEW re-review (spec): G2 test catches all six mutants | `red-s8b2b-g2-mutants.log` only | backed by the Test author's recorded run; **not reproduced by the Verifier** |
| REVIEW re-review (spec): `/2` render pin held | rows 2, 5 | matches (`s8b2b_historical_v2_rendering_is_unchanged` ok) |
| REVIEW re-review (security): "the fix holds inside `## Violations` for every payload tried" | none (scratch probes deleted, per the review) | **unbacked by any recorded run**. The locked G2 test (rows 2, 5) covers its own fixed payload list only |
| CONTRACT: red before G1, cell cases fail, row cases pass | `red-s8b2b-g2.log` (read) | matches |
| CONTRACT: size about 35 [E] | row 7 | measured 63 added, 12 removed (41 code lines added); over the estimate, see "Size" |
| CONTRACT: G1 control `markdown_leads_with_the_notice_and_lists_violations` passes | rows 2, 5 | matches |

### Findings for the Lead (no code or test changed)
1. **The Implementer's last full run failed.** `green-s8b2b-g1.log` records the workspace run on the final `lib.rs` (mtime 13:27:10Z, before that run) at exit 101, two `process_group_timeout` failures at load about 19, followed by a one-target re-run. It does not record a passing full run. This section's rows 2 and 5 are the passing full runs on this tree. Same CSK-005 class as S8b-2a's row 2 (TASKS L1).
2. **Size over the estimate.** 63 added lines against about 35 [E]; 41 of them code. Under the ~100 split threshold, so no split question arises; recorded for the contract's size line.
3. `cargo clippy` in row 4 compiled nothing (artefacts current from the earlier green runs); `cargo` replays cached diagnostics, so `-D warnings` still applies. Another project's `cargo test` on the same machine held the package-cache lock briefly.

### Not run, and why
- `zkd run` (any profile), any real verifier or adapter against any proof, `zkd forgery replay`, `fetch-forgery.sh` and its 5 ignored tests, the 2 `native.rs` tests: forbidden for this step by the Lead's instructions; `zkd run` is also forbidden before S9 by the contract. No forgery bytes were read or used. **Nothing here verified any proof or any artefact.**
- Anything networked: all cargo commands ran offline. `cargo audit` not run (lockfiles unchanged, row 7).
- CI: not run for this tree (nothing pushed); the "CI green" for 63e8cc3 was not checked.
- A second workspace run: not needed, row 2 passed (row 5 runs the suite again inside `check.sh`).
- `zkd report` by hand on any file: not asked for; the S8b-2b tests call `to_markdown` directly, and the earlier locked CLI tests (rows 2, 5) run `zkd report`.
- Rendering `report.md` in a CommonMark renderer or a terminal: not done; the G2 test models Markdown, it does not render it.
- Mutation runs and the red state: read from the logs, not repeated.
- `process_group_timeout` alone or under controlled load: not run.
- The reviews and the claims audit: not repeated. A content review of the `CONTRACT.md` and `REVIEW-S8b2b.md` changes: not done.
- A clean checkout or a second machine: not done.

### What a green result here does not establish
- Anything about any verifier, any proof or the PR #38 artefact. No proof was verified. This is no soundness, zero-knowledge, audit or "no forgery found" evidence. G-ZK stays closed.
- That `report.md` cannot be faked before S10: text written before `## Violations` (header strings, verifier record strings, the disagreement-table case name, and until S8b-3a its `input_sha256`) is unescaped and can print a fake `## Violations` heading or "None recorded." line, or open an unclosed `<!--` (contract H1 line). The C1 rule holds for the `## Violations` section's own lines in the raw file only.
- That the escaping covers more than its comment says: Unicode bidi, zero-width and line-separator characters, the C0 controls other than CR and LF, DEL, escape sequences without ASCII punctuation and U+009B pass unchanged (B3, H2; S10).
- That the G2 test catches every payload or structure: it uses a fixed list and a simplified reading of CommonMark; nothing was rendered.
- That the C5 comments match the code: read by the reviewers, not tested.
- That row violations affect any exit status: `zkd run`'s exit 1 for row violations is S8b-3; `zkd report` has no C18 stop (G6).
- That the suite is stable under load: both runs here passed at load 6.6 to 13.5; the Implementer's full run at load about 19 failed in a CSK-005 target (Finding 1).
- Everything in the S8b-2a "What a green result here does not establish" that S8b-2b does not change (pins compiled in, completeness of rows, cell guard and loader hardening still S8b-3a, the pinned combined value measured once).
- That AC8 holds outside the searched area: `.git/`, `target/` and `.cache/` were not searched, and the pinned revs were not searched.
- That the ticket is complete: S8b-3a to S12 remain. The ticket is not marked done.

#### Rows 11 and 12 (run after the section above was written)

| # | Command (each run with set -o pipefail) | Exit | Start (UTC) | Duration | 1-min load start / end | Log |
|---|---|---|---|---|---|---|
| 11 | Count the four AC8 values (read at run time, never printed) in every `evidence-s8b2b-*` log, the `s8b2b-evidence-scripts/` files and this file (`logscan.sh`) | 0 (4 values read; 0 occurrences in all 19 files) | 14:19:39 | 1 s | 7.07 / 7.07 | `evidence-s8b2b-logscan.log` |
| 12 | Tree identity at the end (`tree.sh`) | 0 | 14:19:40 | 1 s | 7.07 / 7.07 | `evidence-s8b2b-tree-end.log` |

Row 12 against row 8: the only differences are `work/CSK-003/EVIDENCE.md` (now modified, this section) and the whole-tree `git diff HEAD` hash. The sign-off identity is unchanged: `git diff HEAD -- . ':!work/CSK-003/EVIDENCE.md'` still `a2f8d1ad...11fe`, content hash without this file still `85c99bad...23a1`, outside `work/` still `64b01994...17f5`, and every per-file hash in the table above unchanged.

### Step S8b-2b, final re-run (2026-12-08)

Written by the Verifier after the claims-audit fix round. Appended; nothing above was rewritten. Logs: `work/CSK-003/logs/evidence-s8b2b-final-*.log` (git-ignored). Scripts: the unchanged `s8b2a-evidence-scripts/run.sh`, `tree.sh`, `ac8.sh`, `s8b2b-evidence-scripts/count.sh` and `s8b2a-final-scripts/snapshot.sh`; new in `s8b2b-final-scripts/`: `srcdiff.sh`, `commentlines.sh` (with `strscan.py`), `hunks.sh`, `find-earlier-lib.sh`, `logscan.sh`. `run.sh` runs each command under `bash -o pipefail` and records start (UTC), HEAD, command and `/proc/loadavg` in the header, and end, duration, load and exit code in the footer.

#### Tree and times
- HEAD `63e8cc33bd912582224da7281653aa44a77e762e` plus uncommitted changes. The Verifier made no commit.
- `git status --porcelain`, identical in rows 0 and 12:
```
 M crates/zkd-report/src/lib.rs
 M work/CSK-003/CONTRACT.md
 M work/CSK-003/EVIDENCE.md
 M work/CSK-003/REVIEW-claims.md
 M work/CSK-003/tests.lock
?? crates/zkd-report/tests/regression_violations.rs
?? crates/zkd-report/tests/violations_hostile_text.rs
?? work/CSK-003/REVIEW-S8b2b.md
```
  Against the earlier section: `EVIDENCE.md` is now modified (the earlier section), and `REVIEW-claims.md` is now modified (23 added lines against HEAD, the S8b-2b claims audit). Nothing else joined or left the list.
- **Tree identity for sign-off** (identical in `evidence-s8b2b-final-tree-before.log` and `-tree-after.log`; only the two vector mtimes differ, rewritten with unchanged content by `check.sh` in row 5):
  - SHA-256 of `git diff HEAD -- . ':!work/CSK-003/EVIDENCE.md'`: `c0da2e8057ee60489c34b19bf7fb2bea93d3a9398077a1719cdd55ea1fbfcb21` (earlier section: `a2f8d1ad...11fe`).
  - Content hash (sorted `sha256sum` list of tracked plus untracked-unignored files): everything except this file `e54ad7d08d1b7546dd61ed5814fea230b4f8565ef1ae7164707ab6865ba0a1da` (earlier `85c99bad...23a1`); everything outside `work/` `29f29e7bea7ac324dd44c9366f2904611b900ebfb8c55096ced3dbdbe735e414` (earlier `64b01994...17f5`).
  - This file before this section was appended: `b107fd5815679571696b2747652a6d42e86f5ed1363bcba540b855429b17a49b`.
- SHA-256 of each changed and untracked file (rows 0 and 12 identical), against the earlier section's table:

| File | SHA-256 now | Against the earlier section |
|---|---|---|
| `crates/zkd-report/src/lib.rs` | `aa527cfe5770de86a9ec17116c4a1cd77eae3751a7e9d67382be0339c85db761` | changed (was `e3ea52d0...4b8c`); comment lines only, see "Source compared with the earlier record" |
| `crates/zkd-report/tests/regression_violations.rs` (locked) | `1361c404deaf066fc6b62d24324d15e242305e73e19a5d6c64af495446d508fe` | same |
| `crates/zkd-report/tests/violations_hostile_text.rs` (locked) | `29f5dc8f14726d278e7530d6f44e4377cd674b360bdd066c73a5b4a36343120c` | same |
| `work/CSK-003/tests.lock` | `bfe101ef5b6835e5706a405657d823fee09aa927b4bb803276d585a0f7b6a2ed` | same |
| `work/CSK-003/CONTRACT.md` | `45496fedb4c0c0f691052f1518b1ae00afa5a0d978b800aca7ebd8a928c1ba02` | changed (was `c64eb041...5a37`) |
| `work/CSK-003/REVIEW-S8b2b.md` | `da99f7f998f05e365bdbb0f1138f112d97c820526f45c5479ee36744b7ad5034` | changed (was `4f910481...f550`) |
| `work/CSK-003/REVIEW-claims.md` | `42ae5a4a0e13e07a9150ae5ff933282609ed5c29803660c60c19c0f988c42e51` | changed (was equal to HEAD) |

- Last edit before the runs: outside `work/`, 2026-12-08T14:29:48Z (`crates/zkd-report/src/lib.rs`); inside `work/` (this file aside), 14:31:26Z (`CONTRACT.md`; `REVIEW-claims.md` and `REVIEW-S8b2b.md` 14:29:48Z). Every run below started after 14:31:26Z.
- Verifier runs: 2026-12-08T14:32:58Z to 14:40:53Z, plus rows 13 and 14 after this section was written (end of this section). All times UTC. 4 CPUs.

| # | Command (each run with set -o pipefail) | Exit | Start (UTC) | Duration | 1-min load start / end | Log |
|---|---|---|---|---|---|---|
| 0 | Tree identity (`tree.sh`) | 0 | 14:32:58 | 0 s | 5.14 / 5.14 | `evidence-s8b2b-final-tree-before.log` |
| 1 | `sha256sum -c work/CSK-003/tests.lock` | 0 (28 of 28 lines OK) | 14:32:58 | 0 s | 5.14 / 5.14 | `evidence-s8b2b-final-lock.log` |
| 2 | `cargo test --offline --workspace --no-fail-fast` | 0 (301 passed, 0 failed, 7 ignored; 52 targets) | 14:33:03 | 84 s | 4.81 / 6.54 | `evidence-s8b2b-final-test.log`; counts `-test-counts.log` |
| 3 | `cargo fmt --all -- --check` | 0 | 14:34:36 | 3 s | 6.16 / 6.16 | `evidence-s8b2b-final-fmt.log` |
| 4 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 (no warning; `sik-zkd-report` and `sik-zkd-cli` re-checked) | 14:34:39 | 9 s | 6.16 / 6.69 | `evidence-s8b2b-final-clippy.log` |
| 5 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 ("== all checks passed"; its `cargo test --workspace` 301 passed, 0 failed, 7 ignored, per-target counts identical to row 2) | 14:34:52 | 212 s | 6.47 / 21.44 | `evidence-s8b2b-final-check-sh.log`; counts `-check-sh-counts.log`; comparison `-counts-compare.log` |
| i1 | Informational: load snapshot after row 5 (`snapshot.sh`; not run through `run.sh`) | 0 | 14:38:35 | 0 s | 19.02 | `evidence-s8b2b-final-load-after-check.log` |
| 6 | AC8 search (`ac8.sh`, unchanged) | 0 (PASS) | 14:38:42 | 16 s | 18.14 / 20.18 | `evidence-s8b2b-final-ac8.log` |
| 7 | `lib.rs` fingerprints against the earlier section (`srcdiff.sh`) | **1, by the script's design**: it exits 1 if any of its 5 hashes differs, and the whole-file hash and the `git diff` hash must differ after any edit. The decisive hashes are equal (see "Source compared with the earlier record") | 14:38:58 | 1 s | 20.18 / 20.18 | `evidence-s8b2b-final-srcdiff.log` |
| 8 | String-aware check that every comment-only line of `lib.rs` is a real comment, now and at HEAD; the comment-only lines that differ from HEAD (`commentlines.sh`) | 0 | 14:39:39 | 2 s | 24.51 / 25.35 | `evidence-s8b2b-final-commentlines.log` |
| 9 | Hunk headers and code lines of the source diff against the earlier fingerprint log; scan scope of the engine claims linter (`hunks.sh`) | 0 | 14:40:00 | 0 s | 25.14 / 25.69 | `evidence-s8b2b-final-hunks.log` |
| 10 | Non-emptiness of the row 9 comparison (8 hunk headers and 46 code lines on each side) | 0 | 14:40:07 | 1 s | 26.68 / 26.68 | `evidence-s8b2b-final-hunks-sanity.log` |
| 11 | Search for a copy of the earlier `lib.rs` (`e3ea52d0...4b8c`) in `work/`, `.cache/`, the session scratch root and `~/.claude/file-history` (`find-earlier-lib.sh`) | 0 (0 copies found) | 14:38:59 | 14 s | 20.18 / 22.06 | `evidence-s8b2b-final-find-earlier-lib.log` |
| 12 | Tree identity after the runs (`tree.sh`) | 0 (identity lines identical to row 0; only the two vector mtimes differ) | 14:40:13 | 4 s | 35.11 / 34.78 | `evidence-s8b2b-final-tree-after.log` |
| 2b | Per-target counts of row 2 against the earlier S8b-2b row 2 | 0 (52 lines, identical) | 14:40:52 | 1 s | 30.31 / 30.31 | `evidence-s8b2b-final-counts-vs-earlier.log` |

Row 11 ran before rows 8 to 10 (the table is in the Lead's order). Row 2b ran last; it compares two saved count files and runs nothing else.

**Load.** Rows 0 to 4 ran at 1-minute load 4.8 to 6.7 on 4 CPUs. During row 5 the load rose to 21.44 at its end, and to 35.11 by row 12. The snapshot after row 5 (i1) shows `node (vitest)` processes started 2 s and 13 s before it (14:38:33Z and 14:38:22Z), that is, after or at the very end of row 5, and many other `claude` sessions; the rise came from other work on the machine [I: inferred from the snapshot; not measured]. Row 2 passed, so the workspace was not run a second time (the Lead's instruction: a second run only after a CSK-005 timing failure).

#### Test counts (row 2; row 5 gives the same per-target counts, checked by `diff`)
- Total 301 passed, 0 failed, 7 ignored, 52 targets; per-target counts identical to the earlier S8b-2b row 2 (row 2b) and to row 5 (`-counts-compare.log`, `diff` exit 0). No `FAILED` line in either run.
- Every `s8b2b_*` test, **13 of 13 ok** in row 2 and in row 5: 9 in `tests/regression_violations.rs`, 4 in `tests/violations_hostile_text.rs` (`s8b2b_g1_violating_cell_detail_...`, `s8b2b_g1_violating_cell_case_name_...`, `s8b2b_g2_violating_row_artefact_id_...`, `s8b2b_g2_violating_row_detail_...`). The names are the same 13 as in the earlier section's table.
- G1 control `tests::markdown_leads_with_the_notice_and_lists_violations` and the A1 test `csk003_ac9_a1_regression_row_strings_cannot_change_report_md_structure`: ok in row 2 and row 5.
- CSK-005 wall-clock targets: `process_group_timeout` 6 of 6 and `timeout_fix_round` 6 of 6 in row 2 (load 4.81 / 6.54) and in row 5 (load 6.47 at start, 21.44 at end; the targets' own times 2.02 s and 0.57 s).
- Ignored, not run: the same 7 (5 in `fetch_forgery_script.rs`, "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"; 2 in `native.rs`, "needs NARGO/BB and the OZ checkout").

#### AC8 (row 6)
Same unchanged script and method as the earlier section (values read at run time, never printed; every file under the repo root except `.git/`, `target/`, `.cache/`; lower and upper case). Per-file `proof`, `public_inputs`, `vk`: 13 files each, the same 13 as before, 0 not allowed. Combined: 3 files (`crates/zkd-core/src/pins.rs` line 24, inside `PINNED_COMBINED_SHA256` declared at line 22; `SPEC.md`; `work/CSK-003/UPSTREAM-FACTS.md`), 0 not allowed. Combined value in the two locked pin tests: 0 and 0; per-file values in `pins.rs`: 0. **AC8 (as amended 2026-12-07): PASS.** Row 13 counts the values in this re-run's logs, scripts and this file.

#### Source compared with the earlier record (rows 7 to 11)
Question: did `crates/zkd-report/src/lib.rs` change only in comment-only lines since the earlier section?
- `lib.rs` is still the only changed file under `crates/*/src/`; nothing untracked there (row 7).
- `lib.rs` with comment-only lines removed (`grep -vE '^[[:space:]]*//'`): `f0200011067038b5416ee48285c8b0e65cee2341edaefc7bfa18c85a8502a5c2`, **equal** to the fingerprint saved in the earlier section. With comment-only and blank lines removed: `cf159560...efbf`, equal. HEAD's `lib.rs` without comment-only lines: `b8623959...4dc6`, equal (HEAD unchanged). Whole file: `aa527cfe...b761`, was `e3ea52d0...4b8c`; `git diff HEAD -- 'crates/*/src/*'`: `90912eba...6d65`, was `a6ac8dc5...dfb8` (row 7).
- So every line that does not start (after spaces) with `//` is byte-identical and in the same order as in the earlier section; all differences are in comment-only lines. Row 8 closes the one gap in that test (a line starting with `//` inside a multi-line string literal or a block comment): a string-aware scan finds all 44 comment-only lines of the current `lib.rs` (30 at HEAD) outside any string, char literal or block comment, and the lexer ends in code state for both files.
- Against HEAD the counts are unchanged: 63 added, 12 removed; added 21 comment, 1 blank, 41 code; removed 7 comment, 5 code. The 8 hunk headers and the 46 added or removed code lines are identical to those in `evidence-s8b2b-fingerprint.log` (rows 9, 10).
- **Result: since the earlier section, `lib.rs` changed in comment-only lines only, and the number of comment-only lines did not change. Backed by rows 7 to 10.**
- **Which comment changed is not established.** No copy of the earlier `lib.rs` was found (row 11: 0 matches in `work/`, `.cache/`, the session scratch root, `~/.claude/file-history`), so the earlier text cannot be diffed line by line. The comment-only lines added against HEAD lie in three blocks: lines 121 to 123 (above `row_violates`), 154 to 164 (the `md_text_cell` doc comment, which now carries two `[I]` tags, lines 159 and 164) and 176 to 182 (the `md_code_cell` doc comment). The Lead's "the `md_text_cell` comment only" is consistent with this but not shown.

#### Corrections to the earlier section
The earlier section stays as written; these lines correct it (from `REVIEW-claims.md`, "CSK-003 S8b-2b claims audit").
- **S2 (size).** The earlier "Size" and Finding 2 compared the 41 added code lines with the ~35 [E] estimate. That estimate counted the G3 comment lines, so the like-for-like comparison is **63 added lines against ~35 [E], about 1.8 times**. The 41 code lines alone are not what the estimate described, and "the code lines alone (41) are about 6 over the ~35 estimate" should not be read as the size result. Measured size unchanged in this re-run (row 7: 63 added, 12 removed).
- **S4 (row 5's "claims" step).** The earlier row 5 lists "claims" among the `check.sh` steps. That step is the engine claims linter, `scripts/confidential-engine/check-claims.sh`, which scans only `docs/confidential-engine/*.md` and `*.rs` / `*.toml` under `crates/ce-*` (its line 12, read in row 9). None of this step's files is in that list; its "check-claims: ok" (also in row 5 here) says nothing about S8b-2b's code, tests or documents.
- **N2 (C1 sentence).** In "What a green result here does not establish", the sentence should read: "The C1 rule holds for the `## Violations` section's own lines in the raw file only (for the G2 payload list; rows 2 and 5)." The scope is the locked G2 test's fixed payload list, as run in the earlier rows 2 and 5 (and rows 2 and 5 here). `REVIEW-claims.md` files N2 under "H1 line wording" with the Spec owner as owner; this correction follows the Lead's request.
- **N5 (load attribution).** "The known load failure (TASKS follow-up L1)" should read "the failure recorded in TASKS follow-up L1 (attributed to load [I])". The cause of that failure was not measured.

#### Hand-off claims compared with runs
| Claim (Lead's request for this re-run) | Recorded run | Result |
|---|---|---|
| HEAD 63e8cc3 | rows 0, 12 | matches |
| Code change since the earlier section: doc comments only, in `lib.rs` | rows 7 to 10 | **matches**: `lib.rs` is the only changed source file, and every non-comment line is identical to the earlier record (fingerprint equal, string-aware scan, identical hunk headers and code lines) |
| ... and only the `md_text_cell` comment | row 11 | **not backed**: no earlier copy exists to diff; three comment blocks are candidates (see above). Consistent, not shown |
| Wording changes in `CONTRACT.md`, `REVIEW-S8b2b.md`, `REVIEW-claims.md` | rows 0, 12 | these three files changed (hashes above; numstat against HEAD `CONTRACT.md` 31/8, `REVIEW-claims.md` 23/0). That the changes are wording only was **not checked**: the Verifier did not review their content; none is compiled; AC8 holds over them (row 6) |
| No locked test changed | rows 1, 0, 12 | matches: `tests.lock` hash unchanged, 28 of 28 OK, both new locked test files byte-identical to the earlier record |
| 28 OK | row 1 | matches |
| 13 `s8b2b_*` tests | rows 2, 5 | matches, 13 ok in both |
| CSK-005 timing tests may fail under load | rows 2, 5 | did not occur: 6 of 6 and 6 of 6 in both runs; row 5's load rose from 6.47 to 21.44 |

#### Not run, and why
- The same exclusions as the earlier section: no `zkd run`, no verifier or adapter against any proof, no `zkd forgery replay`, no `fetch-forgery.sh` and its 5 ignored tests, no `native.rs` tests, nothing networked (all cargo commands offline), no `cargo audit` (lockfiles unchanged), no CI, no clean checkout or second machine. **Nothing here verified any proof or any artefact.** No forgery bytes were read.
- A second workspace run: not needed, row 2 passed.
- Rows 9 and 10 of the earlier section (the `sik-zkd-verifiers` dependency check): not repeated; no `Cargo.toml` or `Cargo.lock` is in the diff (rows 0, 12).
- A line-by-line diff of `lib.rs` against the earlier version: not possible, no copy found (row 11).
- A content review of the `CONTRACT.md`, `REVIEW-S8b2b.md` and `REVIEW-claims.md` changes and of the new `lib.rs` comment text: not done; outside a Verifier run.
- Mutation runs, the red state, the reviews and the claims audit: not repeated.
- `process_group_timeout` alone or under controlled load: not run.

#### What a green result here does not establish
- Everything in the earlier section's "What a green result here does not establish" still applies, with the N2 correction above.
- That the `md_text_cell` comment is the only comment changed since the earlier section, or that any comment in `lib.rs` is accurate (C5 comments are read by reviewers, not tested).
- That the three changed documents are accurate or wording-only.
- That the suite is stable under load: rows 2 and 5 passed at 1-minute load 4.8 to 21.4 at their start and end; the Implementer's full run at about 19 failed in a CSK-005 target (earlier Finding 1).
- That the ticket is complete: S8b-3a to S12 remain. The ticket is not marked done.

#### Rows 13 and 14 (run after the final re-run section above was written)

| # | Command (each run with set -o pipefail) | Exit | Start (UTC) | Duration | 1-min load start / end | Log |
|---|---|---|---|---|---|---|
| 13 | Count the four AC8 values (read at run time, never printed) in every `evidence-s8b2b-final-*` log, the `s8b2b-final-scripts/` files and this file (`logscan.sh`) | 0 (4 values read; 0 occurrences in all 26 files) | 14:42:01 | 1 s | 28.49 / 28.49 | `evidence-s8b2b-final-logscan.log` |
| 14 | Tree identity at the end (`tree.sh`) | 0 | 14:42:03 | 1 s | 28.49 / 28.49 | `evidence-s8b2b-final-tree-end.log` |

Row 14 against row 12: the only differences are `work/CSK-003/EVIDENCE.md` (this section, `371dfe55...ec18` at row 14, before these closing lines were appended) and the whole-tree `git diff HEAD` hash. The sign-off identity is unchanged: `git diff HEAD -- . ':!work/CSK-003/EVIDENCE.md'` still `c0da2e80...cb21`, content hash without this file still `e54ad7d0...a1da`, outside `work/` still `29f29e7b...e414`, and every per-file hash in the final re-run table unchanged.
