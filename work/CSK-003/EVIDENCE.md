<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-003

Later steps append their own "Step Sn" sections below. This file currently holds step S2 only.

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
