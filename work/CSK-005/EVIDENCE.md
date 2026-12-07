<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-005

**Current run: the final run after A10, 2026-12-07 18:02:26Z to 18:18:04Z (19:02:26 to 19:18:04 +0100).** Every result in the sections from here down to "Earlier run (superseded)" comes from that run, with the logs `work/CSK-005/logs/final-*.log`, `work/CSK-005/logs/mutants-final/*.log` and `work/CSK-005/logs/final-summary.tsv`. The earlier run (17:20:33Z to 17:37:55Z, before the A10 test file existed) is kept at the end and is no longer current.

Tree hash: `HEAD aeded255da0390fbc88151596bfff24ce6e6dc31` plus uncommitted changes (`git status --short`: ` M crates/zkd-verifiers/src/lib.rs`, ` M docs/zk-diff-harness/SPEC.md`, ` M docs/zk-diff-harness/TASKS.md`, `?? crates/zkd-verifiers/tests/`, `?? work/CSK-005/`). File hashes (sha256): `lib.rs` 24142443979dd5ad7634b73432b2088bb458ee309bdeb29567865618c062c51e; `tests/process_group_timeout.rs` 7f44004894dacf0c3c5ff7c0300b7c1c795be736a1b6835a30d8bf292c24bb78; `tests/timeout_fix_round.rs` 2a2399df889e3b44bbe807afae5142e90e544fd3dbfccdaffa46cbe36ecff892; `tests/timeout_exit_and_stderr.rs` 2bd27a0dd1552032ddc5b0a9d21f7ac0a77b0cba7493913228e5b1c7e46785c8; `SPEC.md` 74f432f11dc53c469618f9f46a6fc23d785bd17267c40736a9654747032a3a22; `TASKS.md` bf760315a8ae8a5ed3a65a8675d4ca00e592041ea150a62b2590867b8860d63b; `CONTRACT.md` 3dfcb7dccb6ce28ee1226827d85b6eeed98f4ae17ac1e18c46565827b37c60e6; `REVIEW.md` edcf3bef381577236e6576301033b45da387c65265583b09fab6b4762d631659; `REVIEW-claims.md` 4f5abe6e4043028caaac43d64b65d4e4511d60c97ff23cef01316fddba3ed701; `tests.lock` a18d01e385a2aacb370e16d333f25b8655e3c45060b53ac6b9124469fe464a4b; `git diff aeded25 | sha256sum` 0de8b3a61068ac88fc9a6acbb2f33cba147711a971832ad090b70de867c1160f. All the same at the start (`logs/final-tree-state.log`) and the end (`logs/final-tree-state-end.log`) of the run.
Last edit: 2026-12-07 19:00:47 +0100 = 18:00:47Z (`tests.lock`, line 3 added); `tests/timeout_exit_and_stderr.rs` 18:54:36 +0100; `CONTRACT.md` 18:52:20; `REVIEW.md` 18:51:12; `TASKS.md` and `REVIEW-claims.md` 18:43:20; `lib.rs` 17:58:14 (unchanged since the earlier run).     Verifier run: 18:02:26Z to 18:18:04Z, after the last edit (tree state recorded at 18:15:26Z; row 25 at 18:18:04Z read only scratch and repo hashes).

Host: Fedora, kernel 7.1.4-102.fc43.x86_64, 4 CPUs, rustc 1.97.1, cargo 1.97.1, `/bin/sh` -> `/usr/bin/bash`, `/usr/bin/kill` (util-linux 2.41.5) and `/usr/bin/setsid` present, `ptrace_scope` 0 (`logs/final-host-facts.log`). No network: cargo ran with `--offline` or `CARGO_NET_OFFLINE=true`; no `zkd run`; no testnet or mainnet transaction; no keys.

Every command was run through `bash -c "set -o pipefail; <command>"` from the repo root (wrapper in the session scratchpad, `v4/run.sh`), with the full output in the log named. Start times are UTC.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Wall | Log |
|---|---|---|---|---|---|
| 1 | `date -u; uptime; cat /proc/loadavg; nproc; ps -eo pid,pcpu,etime,comm --sort=-pcpu \| head -n 12` | 0 | 18:02:26 | 0.28 s | `work/CSK-005/logs/final-uptime-before.log` |
| 2 | `pgrep -a sleep; ps -eo pid,pgid,etimes,args \| grep -F "sleep 30"` (before) | 0 (pgrep 1, grep 1: none) | 18:02:27 | 0.35 s | `work/CSK-005/logs/final-pgrep-sleep-before.log` |
| 3 | `sha256sum -c work/CSK-005/tests.lock` (3 lines) | 0 | 18:02:27 | 0.03 s | `work/CSK-005/logs/final-tests-lock.log` |
| 4 | `git rev-parse HEAD; git status --short/--porcelain; sha256sum <files>; git diff aeded25 \| sha256sum; git diff --stat; untracked; stat` | 0 | 18:02:27 | 0.19 s | `work/CSK-005/logs/final-tree-state.log` |
| 5 | `ls -l /usr/bin/kill /usr/bin/setsid; readlink -f /bin/sh; /usr/bin/kill --version; ptrace_scope; uname -r; rustc/cargo --version` | 0 | 18:02:27 | 0.64 s | `work/CSK-005/logs/final-host-facts.log` |
| 6 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 | 18:02:37 | 62.1 s | `work/CSK-005/logs/final-check.log` |
| 7 | `CARGO_NET_OFFLINE=true bash scripts/zk-diff-harness/check.sh` | 0 | 18:03:56 | 34.6 s | `work/CSK-005/logs/final-zkd-check.log` |
| 8 | `cargo test --offline --workspace` | 0 | 18:04:31 | 36.3 s | `work/CSK-005/logs/final-cargo-test-workspace.log` |
| 9 | `cargo fmt --all -- --check` | 0 | 18:05:07 | 1.1 s | `work/CSK-005/logs/final-fmt.log` |
| 10 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 | 18:05:08 | 1.0 s | `work/CSK-005/logs/final-clippy.log` |
| 11 | `cargo test --offline -p sik-zkd-verifiers` | 0 | 18:05:09 | 2.9 s | `work/CSK-005/logs/final-cargo-test-verifiers.log` |
| 12 | AC8: `diff <(git show aeded25:crates/zkd-verifiers/src/lib.rs \| sed -n '/^#\[cfg(test)\]/,$p') <(sed -n '/^#\[cfg(test)\]/,$p' crates/zkd-verifiers/src/lib.rs)` | 0 (empty diff, 89 lines compared) | 18:05:12 | 0.03 s | `work/CSK-005/logs/final-ac8.log` |
| 13 | AC10: `git diff --exit-code aeded25 -- Cargo.toml Cargo.lock crates/zkd-verifiers/Cargo.toml`; grep `unsafe_code`, `KILL_PROGRAM`, `pre_exec\|unsafe` | 0 | 18:05:12 | 0.03 s | `work/CSK-005/logs/final-ac10.log` |
| 14 | R4: `sed '/^#\[cfg(test)\]/,$d' crates/zkd-verifiers/src/lib.rs \| grep -n 'thread::spawn'` prints nothing | 0 (grep exit 1, empty output) | 18:05:12 | 0.02 s | `work/CSK-005/logs/final-r4-grep.log` |
| 15 | 20 runs of the `timeout_exit_and_stderr` test binary (`RUSTC_BOOTSTRAP=1 <bin> -Z unstable-options --report-time`, cwd `crates/zkd-verifiers`), with load samples before and after | 0 (0/20 runs failed) | 18:05:33 | 10.3 s | `work/CSK-005/logs/final-loop20-timeout_exit_and_stderr.log` |
| 16 | 20 runs of the `process_group_timeout` test binary (same form) | 0 (0/20 runs failed) | 18:05:43 | 26.6 s | `work/CSK-005/logs/final-loop20-process_group_timeout.log` |
| 17 | 20 runs of the `timeout_fix_round` test binary (same form) | 0 (0/20 runs failed) | 18:06:10 | 11.0 s | `work/CSK-005/logs/final-loop20-timeout_fix_round.log` |
| 18 | `pgrep -a sleep; ps ... \| grep -F "sleep 30"` (after the repo runs) | 0 (pgrep 1, grep 1: none) | 18:06:34 | 0.19 s | `work/CSK-005/logs/final-pgrep-sleep-after.log` |
| 19 | `date -u; uptime; cat /proc/loadavg` (after the repo runs) | 0 | 18:06:34 | 0.02 s | `work/CSK-005/logs/final-uptime-after.log` |
| 20 | AC11, A10 additions: `mutrun.sh control X1 X2 R12b-r` in a fresh scratch workspace (`cargo test --offline -p sik-zkd-verifiers --no-fail-fast` per mutant) | 0 (runner; per-mutant exits below) | 18:07:15 | 144.6 s | `work/CSK-005/logs/final-mutants-a10.log`, `work/CSK-005/logs/mutants-final/{control,X1,X2,R12b-r}.log` |
| 21 | AC11, the 16 earlier mutants re-run against all three locked files: `mutrun.sh G PG P S N1 N2 B D M1 M2a M2b M5 S1 S2 R12a R12b` | 0 (runner; per-mutant exits below) | 18:09:48 | 293.9 s | `work/CSK-005/logs/final-mutants-earlier16.log`, `work/CSK-005/logs/mutants-final/<id>.log` |
| 22 | `pgrep -a sleep; ps ... \| grep -F "sleep 30"` after the mutants (last mutant ended about 18:14:42Z; waited until 18:15:26Z, 44 s) | 0 (pgrep 1, grep 1: none) | 18:15:26 | 0.20 s | `work/CSK-005/logs/final-pgrep-sleep-after-mutants.log` |
| 23 | `date -u; uptime; cat /proc/loadavg` (end) | 0 | 18:15:26 | 0.02 s | `work/CSK-005/logs/final-uptime-end.log` |
| 24 | End state: `git rev-parse HEAD; git status --short; sha256sum <files>; git diff aeded25 \| sha256sum; sha256sum -c tests.lock; stat` | 0 | 18:15:26 | 0.07 s | `work/CSK-005/logs/final-tree-state-end.log` |
| 25 | Scratch copy check after the mutants: `find <scratch ws> -name target` (count), `sha256sum` scratch and repo `lib.rs`, `pgrep -a sleep` | 0 (0 target dirs; both 2414...c51e; pgrep 1) | 18:18:04 | 0.14 s | `work/CSK-005/logs/final-scratch-copy-check.log` |

No command in this run exited non-zero except the mutant `cargo test` runs that were expected to fail (exit 101, listed in the AC11 table); both mutant runners exited 0 (every mutant applied exactly once, repo `lib.rs` unchanged after each).

### Results (current run)
- **tests.lock (3, 24):** three lines, all `OK` at the start and the end. Lines 1 and 2 have the same hashes as in the earlier run; line 3 is `2bd27a0d...85c8  crates/zkd-verifiers/tests/timeout_exit_and_stderr.rs` (added at 19:00:47 +0100, per `logs/red-a10.log`, "only an added line expected": `2a3 >`).
- **check.sh (6):** `== all checks passed`. Rust: fmt, clippy, `cargo test --workspace` across 45 test binaries: **265 passed, 0 failed, 7 ignored** (263 before, plus AC13 and AC14); `pins check` ok; check-todos, check-claims, vector regeneration and vector schema ok; `cargo check --locked` ok for the four adapters (offline, from cache). TypeScript: no package tests. The script calls cargo without `--offline`; this run set `CARGO_NET_OFFLINE=true`. The script was not changed.
- **zk-diff-harness check.sh (7):** 34 test binaries, **220 passed, 0 failed, 7 ignored**; `pins: adapters agree with pins/zk-diff-harness/verifiers.json`.
- **cargo test --offline --workspace (8):** 45 binaries, **265 passed, 0 failed, 7 ignored**.
- **fmt (9), clippy -D warnings (10):** exit 0, no diagnostics (clippy reused the check results of the same tree built by (6)).
- **sik-zkd-verifiers (11):** unit tests 9/9 ok, including `tests::hang_is_killed_and_reported_as_timeout` (AC8); `process_group_timeout` 6/6; `timeout_exit_and_stderr` 2/2 (`ac13_adapter_closes_both_pipes_then_hangs_is_crash_timeout_under_3s`, `ac14_reply_then_stderr_held_by_descendant_is_crash_timeout_never_accept`); `timeout_fix_round` 6/6. 23 passed, 0 failed.
- **AC8 (12):** test module byte-identical to `aeded25`; its 9 tests pass in (6), (8), (11).
- **AC10 (13):** `git diff --exit-code` exit 0; `unsafe_code = "forbid"` at `Cargo.toml:67` and `crates/zkd-verifiers/Cargo.toml:15`; `const KILL_PROGRAM: &str = "/usr/bin/kill";` at `lib.rs:33`, used at `lib.rs:182`; no `unsafe` or `pre_exec` in `lib.rs`.
- **R4 (14):** no `thread::spawn` in the non-test code.
- **20-run loops (15, 16, 17; AC12 and A10):** all three locked files, 0 failed runs each. `timeout_exit_and_stderr`: 20/20 exit 0, 2 passed and 0 failed every run, binary wall 0.332-0.349 s. `process_group_timeout`: 20/20, 6/0 every run, 1.141-1.169 s. `timeout_fix_round`: 20/20, 6/0 every run, 0.357-0.405 s. The binaries are the ones cargo built for (8) and (11) (`timeout_exit_and_stderr-4760a52275b8d921`, `process_group_timeout-63096f6133f55314`, `timeout_fix_round-3f087f4c56ee3efc`; sha256 at the top of each loop log). `--report-time` is a libtest option that stable Rust gates; `RUSTC_BOOTSTRAP=1` was set in the environment of the test binary only. No compile flag changed.
- **Per-test elapsed, maximum over 20 runs** (libtest `--report-time`: the whole test function, including scratch setup and request build; bound in the tests 3 s):

  | Test | Max |
  |---|---|
  | **ac13_adapter_closes_both_pipes_then_hangs_is_crash_timeout_under_3s** | **0.334 s** |
  | **ac14_reply_then_stderr_held_by_descendant_is_crash_timeout_never_accept** | **0.322 s** |
  | ac2_grandchild_hang_is_crash_timeout_under_3s_on_any_sh | 0.326 s |
  | ac3_no_process_of_the_adapter_group_survives_a_timeout | 0.332 s |
  | ac4_adapter_leads_its_own_process_group | 0.043 s |
  | ac5_large_request_to_adapter_that_never_reads_stdin_times_out | 0.677 s |
  | ac6_reply_then_held_pipe_is_crash_timeout_never_accept | 0.323 s |
  | ac7_setsid_descendant_holding_pipes_does_not_block_verify | 0.839 s |
  | r3_duration_max_timeout_passes_reply_through_without_panic | 0.049 s |
  | r3_u64_max_seconds_timeout_passes_reply_through_without_panic | 0.117 s |
  | r3_overflow_boundary_timeouts_pass_reply_through_without_panic | 0.238 s |
  | r6_control_same_info_reply_without_hang_is_ok | 0.060 s |
  | r6_info_reply_then_hang_is_err_never_ok | 0.333 s |
  | r6_info_reply_then_exit_with_held_stdout_is_err_never_ok | 0.331 s |
- **Load (1, 19, 23 and the loop logs):** load average (1, 5, 15 min) 7.37, 5.53, 4.61 at the start (18:02:26Z, 4 CPUs); 2.07-3.10 for the 1-minute figure across the three loops; 1.86, 2.16, 3.16 at the end. **Source of the load: not identified [I].** The `ps` and 1-second `top` samples in `final-uptime-before.log` and the loop logs show, at those instants, web-browser processes (one at 93.5 % in the last sample), an editor, `rust-analyzer`, other agent sessions and a short-lived process named `MainThread` (166 % over its 12 s life at 18:02:26Z) as the visible CPU users. Those are point samples; they do not attribute the load averages, and nothing here says which of them, if any, caused the 7.37 at the start.
- **Strays (2, 18, 22):** no `sleep` process before the run, after the repo runs, or 44 s after the last mutant.

### AC11: hand mutants (current run, scratch copy, not the repo)
How: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `pins/`, `schemas/`, `docs/zk-diff-harness/` and `scripts/zk-diff-harness/` were copied with `rsync --exclude='target/'` (no `target/` directory in the copy: `find` count 0, re-checked after the mutants at 18:18:04Z with the restored scratch `lib.rs` equal to the repo's, `logs/final-scratch-copy-check.log`, exit 0) to a fresh session-scratchpad workspace (`.../scratchpad/v4/ws`), built with its own `CARGO_TARGET_DIR` (`.../scratchpad/v4/target`). `sha256sum -c work/CSK-005/tests.lock` was `OK` for all three test files inside the scratch copy (top of `final-mutants-a10.log`). Each mutant is one textual change to a pristine copy of `lib.rs` (sha256 2414...c51e), asserted to match exactly once (`.../scratchpad/v4/mutants.py`, which adds X1, X2 and R12b-r to the unchanged earlier `.../scratchpad/mutants.py`); the diff is at the top of each `logs/mutants-final/<id>.log`. Command per mutant: `cargo test --offline -p sik-zkd-verifiers --no-fail-fast` (unit tests plus all three locked files, 23 tests). No mutant failed to compile (`could not compile` absent from every log). After every mutant the repo `lib.rs` sha256 was 2414...c51e; the scratch copy was restored at the end. The control (unmutated copy) passed 23/23. One run per mutant.

| Id | Check removed (one change) | Exit | Tests that fail, across all three locked files and the unit tests (reason from the log) |
|---|---|---|---|
| **X1** | **Exit deadline in the exit poll** (spec review X1): `if left.is_zero() { break; }` in `while got.both_eof()` removed (lib.rs:324-326) | 101 | `ac13_...` only ("verify returned after 30.02s, bound 3s"). The other 22 pass |
| **X2** | **stderr end-of-file** (spec review X2): `both_eof` returns `self.stdout_eof` only (lib.rs:131) | 101 | `ac14_...` only ("verdict Accept: a reply was classified although a descendant held stderr past the deadline (detail \"\")", plus "expected Crash" and "detail does not contain \"timeout\""). The other 22 pass |
| **R12b-r** | **R12 reorder only** (spec review F3): `kill_group(child)` moved from the first line of `stop()` to after the existing polled `try_wait` loop (the loop now `break`s with the status instead of `return`ing; no blocking `wait`). Side effect of the move: the grace period now starts before the group signal, as in S2 | 0 | none. **Reviewed, no test** (listed in CONTRACT limits, R12) |
| G | Group signal: `kill_group(child)` replaced by `false` | 101 | `ac3_...` ("still running 1s after verify returned: background grandchild sleep"), `ac13_...` ("still running 1s after verify returned: descendant"). AC2 still passes; the likely reason is that the bounded reader wait (`receive_until(&rx, grace)`) returns at the end of the grace period although the surviving grandchild still holds the pipes, so `verify` returns "timeout" on time [I: from reading `stop()` and `exchange()` in lib.rs; not measured, and AC2 asserts nothing about strays] |
| PG | Own process group: `cmd.process_group(0)` removed | 101 | `ac4_...` ("adapter pid ... is in process group ..., not its own"; "shares the test process's group"), `ac3_...` and `ac13_...` (process still running 1 s after `verify` returned) |
| P | Deadline covering the pipes: first `receive_until(&rx, deadline)` waits without bound | 101 | `ac2`, `ac3`, `ac5`, `ac6`, `ac7`, `ac14` (verify returned after 30.02-30.34 s, bound 3 s), `r6_info_reply_then_hang_is_err_never_ok`, `r6_info_reply_then_exit_with_held_stdout_is_err_never_ok` (Err after 30.02 s, bound 3 s), `tests::hang_is_killed_and_reported_as_timeout` |
| S | Stdin write inside the deadline: request written on the host thread, blocking | 101 | `ac5_...` (verify returned after 30.27 s, bound 3 s) |
| N1 | No parse on the timeout path (exchange): stdout kept when `timed_out` | 101 | both `r6_*` with a hang (`info()` returned `Ok(AdapterInfo ...)` after 305-310 ms) |
| N2 | No parse on the timeout path (verify): `if ex.timed_out` early return disabled | 101 | `ac2`, `ac3`, `ac5`, `ac6`, `ac7`, `ac13`, `ac14` (detail without "timeout": "adapter killed by signal 9" / "unparseable adapter output"), `tests::hang_is_killed_and_reported_as_timeout` |
| B | Bounded reader wait: post-stop `receive_until(&rx, grace)` waits without bound | 101 | `ac7_...` (verify returned after 30.02 s, bound 3 s) |
| D | R3 saturating deadline: `Instant::now() + self.timeout` | 101 | the three `r3_*` tests ("overflow when adding duration to instant" panic at lib.rs:279) |
| M1 | R1: blocking `child.wait()` after the kills | 0 | none. **Reviewed, no test** |
| M2a | R2: exit poll calls `try_wait` before the deadline check | 0 | none. **Reviewed, no test** |
| M2b | R2: `if left.is_zero() { return; }` removed from `receive_until` | 0 | none. **Reviewed, no test** |
| M5 | R5: capped reader keeps reading without sending | 0 | none. **Reviewed, no test** |
| S1 | S1: deadline re-check after `try_wait` removed (`reaped_late = false`) | 0 | none. **Reviewed, no test** |
| S2 | S2: grace period starts before `kill_group` | 0 | none. **Reviewed, no test** |
| R12a | R12: "process group not signalled" detail removed | 0 | none. **Reviewed, no test** (CONTRACT limits) |
| R12b (old form) | R12 combined with M1: group signal after a blocking `child.wait()` | 0 | none. Superseded by R12b-r (F3); kept for comparison with the earlier run |

Compared with the earlier run (two locked files): the new file adds `ac13` to G, PG and N2, and `ac14` to P and N2; every other row has the same failing tests. No row that failed no test before fails one now.

Contract list -> tests that fail without the check: group signal -> `ac3`, `ac13` (G); deadline covering the pipes -> `ac2`, `ac3`, `ac5`, `ac6`, `ac7`, `ac14`, both `r6_*` with a hang, unit `hang_is_killed_...` (P); stdin write inside the deadline -> `ac5` (S); no parse on the timeout path -> both `r6_*` with a hang (N1) and `ac2`-`ac7`, `ac13`, `ac14`, unit `hang_is_killed_...` (N2); bounded reader wait -> `ac7` (B); exit-poll deadline -> `ac13` (X1); stderr in the end-of-file rule -> `ac14` (X2). AC11's confirmation by the Spec reviewer is not part of this run. `cargo-mutants` was not run (A5 declined).

## Red run (before implementation)
- **A10 (AC13, AC14):** no red on the current code, by contract (A10 "Red step"): the red step is the mutant run. **Test author, on record:** `logs/red-a10.log` (18:56-19:00 +0100, same `lib.rs` 2414...c51e, same test file 2bd2...85c8): control 2/2 ok; X1: AC13 failed ("verify returned after 30.03s, bound 3s"), AC14 ok; X2: AC14 failed (`Accept`, detail without "timeout"), AC13 ok; no stray 40 s later. **Verifier re-run (20), this session:** same single changes, the full `sik-zkd-verifiers` suite rather than the new file alone: X1 fails AC13 only (30.02 s), X2 fails AC14 only (`Accept`); no other test of the three files or the unit tests fails under either. Both fail for the reason the contract states (elapsed bound; `Accept` instead of `crash` "timeout"), not on a compile error.
- **AC1-AC7, R3, R6:** not re-run in this session; see "Red run" under "Earlier run (superseded)" below (`logs/red.log`, `logs/red-fix.log`, and the Verifier's re-run `logs/verify-red-rerun-aeded25.log` on the two earlier locked files, which have the same hashes now).

## Hand-off claims checked against this run
| Claim (source) | Recorded run | Result |
|---|---|---|
| `lib.rs` unchanged, sha256 24142443...c51e (Lead's request) | (4), (24) | Matches; also equal to the earlier run's hash |
| New locked test `timeout_exit_and_stderr.rs` is line 3 of `tests.lock` (Lead's request) | (3), (24) | Matches: line 3 hash equals the file; lines 1-2 unchanged from the earlier run |
| Wording-only edits in CONTRACT, REVIEW, TASKS (Lead's request) | none | **Not shown by a run.** No copy of the earlier CONTRACT or REVIEW was kept, so no diff was possible; `TASKS.md` changed since the earlier run (9ae21479... -> bf760315...), `SPEC.md` did not (74f432f1...). check-todos and check-claims in (6) pass on the current files |
| A10: AC13 fails under X1, AC14 fails under X2 (`red-a10.log`, Test author) | (20) | Reproduced, and no other test fails under either mutant |
| Green of the new file, fmt, clippy `-p sik-zkd-verifiers --test timeout_exit_and_stderr` (`red-a10.log`) | (9), (10), (11) | Pass; superseded by this run's workspace-wide fmt, clippy and tests |
| X1: deleting the break "leaves 21/21 passing" before AC13 existed (REVIEW, spec reviewer) | (20) | Consistent: under X1 only AC13 fails; the 21 other tests (9 unit + 6 + 6) pass. The probe "5.01 s vs 0.31 s" was **not run** (tagged not evidence) |
| X2 probe: `Accept` in 13 ms vs `Crash` pristine (REVIEW, spec reviewer) | (20) | `Accept` under X2 reproduced through AC14; the 13 ms timing was **not measured** |
| F3: R12b as a reorder only still fails no test (REVIEW, spec review) | (20) | Reproduced: R12b-r exit 0, no test fails |
| AC11 rows G, PG, P, S, N1, N2, B, D "confirmed faithful single changes" (REVIEW) | (21) | A reviewer judgement, not a run; the diffs are at the top of each `logs/mutants-final/<id>.log` |
| M2c "failed five tests" (REVIEW) | none | **Not run** in this session or the earlier one |
| Security reviewer probes: traced adapter 20.1 s and 4.08 s vs 1.50 s; RLIMIT_NPROC fallback; 4 MiB serialisation ~0.76 s (REVIEW, CONTRACT; tagged not evidence) | none | **Not run**; unsupported by a Verifier run |

## Not run, and why
- **AC9 (CI on ubuntu-24.04: dash as `/bin/sh`, procps `kill`):** pending the user's push; approval A3 (reading the CI run) still open. Nothing in this run touches dash or procps `kill`: every dash and procps claim stays [I].
- **`cargo mutants` (AC11 option):** A5 declined; the hand-mutant table stands in for it.
- **R1 traced-adapter (ptrace) probe, S3 RLIMIT_NPROC probe, M2c mutant, the X1 and X2 timing probes:** not run; R1 and S3 are review-only by contract, and the probes are the reviewers', marked "not evidence".
- **The red runs of AC1-AC7, R3 and R6:** not repeated; the test files and the `aeded25` code are unchanged since the earlier Verifier re-run (22) below.
- **The exact contract form `cargo test -p sik-zkd-verifiers --test <name>` in the 20-run loops:** the loops ran the binaries cargo built, directly, so `--report-time` could be added; same binaries, same tests.
- **`zkd run` against the real adapters:** out of scope (CONTRACT), and no network.
- **Spec reviewer confirmation of the AC11 table, the claims re-audit of this file, sign-off:** later steps, not the Verifier's.

## What a green result here does not establish
- **Ubuntu and dash.** One Fedora host with bash as `/bin/sh` and util-linux `kill`. The bug was seen on ubuntu-24.04 with dash; until AC9 the fix, AC13 and AC14 included, is not shown on the host where it failed.
- **A bound under load.** All tests stayed under 3 s in 60 loop runs plus the suite runs, with the 1-minute load average between 1.86 and 7.37 on 4 CPUs (source not identified [I]). That is not a timing bound on a slower or busier machine; 20 runs per file is a chosen count, not a flakiness proof. Per-test times include setup.
- **AC13 and AC14 show only their single-change mutants.** They pass on the current code and fail under X1 and X2 respectively. Other ways to break the same checks (a deadline compared with the wrong clock, stderr end-of-file counted too early) are not shown to fail them (CONTRACT limits).
- **Untested checks.** M1, M2a, M2b, M5, S1, S2, R12a and R12b-r (and R12b in its old form) each removed or reordered a check and no test failed, with all three locked files. A regression in any of them passes this suite. The group signal is guarded by two tests (AC3, AC13), both through `/proc` stray checks on this host.
- **Single mutant runs.** Each mutant ran once; a timing-dependent mutant that passed once might fail on another run, and the reverse.
- **Everything in CONTRACT "What these checks cannot catch":** escaped descendants live on; D2 lingerers; the untested `/usr/bin/kill` fallback; pid reuse argued, not tested; uninterruptible sleep and fork races; Ctrl-C and harness death clean up nothing; real adapters not re-run; the stray check is Linux-specific; the late-reaped-adapter path (S1); an adapter forcing the fallback (S3); held threads, fds and memory (R7).
- **SPEC prose and the doc edits.** No test compares SPEC 3.2 or I9 wording with the code (C9 not covered), and no run shows the CONTRACT, REVIEW and TASKS edits were wording only.
- **The reviews' closure.** This run shows the tests and checks pass and which mutants they catch; it does not show that the review findings are closed or that the claims audit is clean.

---

## Earlier run (superseded): 2026-12-07 17:20:33Z to 17:37:55Z, before A10
Kept as a record. It ran on the same `lib.rs` but with two locked files, before `timeout_exit_and_stderr.rs`, the third `tests.lock` line and the later CONTRACT, REVIEW and TASKS edits existed. It is **not** the current result; the current run above replaces every result in it. Two Info items from the claims re-audit (`REVIEW-claims.md`, F7 and F8) were corrected in place below on 2026-12-07 during the current session, marked "(corrected, F7)" and "(corrected, F8)"; nothing else in this section changed.

Tree hash (then): `HEAD aeded255da0390fbc88151596bfff24ce6e6dc31` plus uncommitted changes (`git status --porcelain`: ` M crates/zkd-verifiers/src/lib.rs`, ` M docs/zk-diff-harness/SPEC.md`, ` M docs/zk-diff-harness/TASKS.md`, `?? crates/zkd-verifiers/tests/`, `?? work/CSK-005/`). File hashes (sha256): `lib.rs` 24142443979dd5ad7634b73432b2088bb458ee309bdeb29567865618c062c51e; `tests/process_group_timeout.rs` 7f44004894dacf0c3c5ff7c0300b7c1c795be736a1b6835a30d8bf292c24bb78; `tests/timeout_fix_round.rs` 2a2399df889e3b44bbe807afae5142e90e544fd3dbfccdaffa46cbe36ecff892; `SPEC.md` 74f432f11dc53c469618f9f46a6fc23d785bd17267c40736a9654747032a3a22; `TASKS.md` 9ae21479b607968ed7c3f7bc42cfa5eb06ed84af81a8c797c5f0111e28018a96; `git diff aeded25 | sha256sum` bea2b94f012195d76b1aae975415995e329272111d361e27ce6f7a4677300fa6. All the same at the start (`logs/verify-tree-state.log`) and end (`logs/verify-tree-state-end.log`) of that run.
Last edit (then): 2026-12-07 18:19:44 +0100 (`tests/process_group_timeout.rs` and `tests.lock`, user-run locked-test edit); `CONTRACT.md` 18:19:51 +0100; `lib.rs` 17:58:14 +0100.     Verifier run: 2026-12-07 17:20:33Z to 17:37:55Z (18:20:33 to 18:37:55 +0100), after that last edit.

Host: Fedora, kernel 7.1.4-102.fc43.x86_64, 4 CPUs, rustc/cargo 1.97.1, `/bin/sh` -> `/usr/bin/bash`, `/usr/bin/kill` (util-linux 2.41.5) and `/usr/bin/setsid` present, `ptrace_scope` 0 (`logs/verify-host-facts.log`). No network: cargo ran with `--offline` or `CARGO_NET_OFFLINE=true`; no `zkd run`; no testnet or mainnet transaction.

Every command was run through `bash -c "set -o pipefail; <command>"` from the repo root, with the full output in the log named. Start times are UTC. The machine-readable list is `logs/verify-summary.tsv`.

| # | Command (run with set -o pipefail) | Exit | Start (UTC) | Wall | Log |
|---|---|---|---|---|---|
| 1 | `date; uptime; cat /proc/loadavg` (before) | 0 | 17:20:33 | 0.04 s | `work/CSK-005/logs/verify-uptime-before.log` |
| 2 | `pgrep -a sleep; ps -eo pid,pgid,etimes,args \| grep -F "sleep 30"` (before) | 0 (pgrep 1: none) | 17:20:33 | 0.40 s | `work/CSK-005/logs/verify-pgrep-sleep-before.log` |
| 3 | `sha256sum -c work/CSK-005/tests.lock` | 0 | 17:20:34 | 0.02 s | `work/CSK-005/logs/verify-tests-lock.log` |
| 4 | `git rev-parse HEAD; git status --short/--porcelain; sha256sum <changed files>; git diff --stat aeded25; git ls-files --others` | 0 | 17:20:34 | 0.13 s | `work/CSK-005/logs/verify-tree-state.log` |
| 5 | `ls -l /usr/bin/kill /usr/bin/setsid; readlink -f /bin/sh; /usr/bin/kill --version; ptrace_scope; uname -r` | 0 | 17:20:34 | 0.07 s | `work/CSK-005/logs/verify-host-facts.log` |
| 6 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` | 0 | 17:20:41 | 121.3 s | `work/CSK-005/logs/verify-check.log` |
| 7 | `CARGO_NET_OFFLINE=true bash scripts/zk-diff-harness/check.sh` | 0 | 17:23:04 | 218.5 s | `work/CSK-005/logs/verify-zkd-check.log` |
| 8 | `cargo test --offline --workspace` | 0 | 17:26:43 | 71.0 s | `work/CSK-005/logs/verify-cargo-test-workspace.log` |
| 9 | `cargo fmt --all -- --check` | 0 | 17:27:54 | 1.2 s | `work/CSK-005/logs/verify-fmt.log` |
| 10 | `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 | 17:27:55 | 1.1 s | `work/CSK-005/logs/verify-clippy.log` |
| 11 | `cargo test --offline -p sik-zkd-verifiers` | 0 | 17:28:13 | 5.9 s | `work/CSK-005/logs/verify-cargo-test-verifiers.log` |
| 12 | 20 runs of the `process_group_timeout` test binary (`RUSTC_BOOTSTRAP=1 <bin> -Z unstable-options --report-time`, cwd `crates/zkd-verifiers`) | 0 (0/20 runs failed) | 17:28:32 | 24.8 s | `work/CSK-005/logs/verify-loop20-process_group_timeout.log` |
| 13 | 20 runs of the `timeout_fix_round` test binary (same form) | 0 (0/20 runs failed) | 17:28:57 | 9.3 s | `work/CSK-005/logs/verify-loop20-timeout_fix_round.log` |
| 14 | AC8: `diff <(git show aeded25:crates/zkd-verifiers/src/lib.rs \| sed -n '/^#\[cfg(test)\]/,$p') <(sed -n '/^#\[cfg(test)\]/,$p' crates/zkd-verifiers/src/lib.rs)` | 0 (empty diff, 89 lines compared) | 17:29:17 | 0.04 s | `work/CSK-005/logs/verify-ac8.log` |
| 15 | AC10: `git diff --exit-code aeded25 -- Cargo.toml Cargo.lock crates/zkd-verifiers/Cargo.toml`; grep `unsafe_code`, `KILL_PROGRAM`, `pre_exec\|unsafe` | 0 | 17:29:17 | 0.04 s | `work/CSK-005/logs/verify-ac10.log` |
| 16 | R4: `sed '/^#\[cfg(test)\]/,$d' crates/zkd-verifiers/src/lib.rs \| grep -n 'thread::spawn'` prints nothing | 0 (grep exit 1, empty output) | 17:29:17 | 0.02 s | `work/CSK-005/logs/verify-r4-grep.log` |
| 17 | `pgrep -a sleep; ps ... \| grep -F "sleep 30"` (after the repo runs) | 0 (pgrep 1: none) | 17:29:22 | 0.24 s | `work/CSK-005/logs/verify-pgrep-sleep-after.log` |
| 18 | `date; uptime; cat /proc/loadavg` (after the repo runs) | 0 | 17:29:22 | 0.02 s | `work/CSK-005/logs/verify-uptime-after.log` |
| 19 | AC11 control: unmutated copy, `cargo test --offline -p sik-zkd-verifiers --no-fail-fast` in the scratch workspace | 0 (21 passed) | 17:29:38 | 110.8 s | `work/CSK-005/logs/verify-mutant-control.log`, `work/CSK-005/logs/mutants/control.log` |
| 20 | AC11: 16 hand mutants, same command, one at a time, repo `lib.rs` hash checked after each | 0 (runner; per-mutant exits below) | 17:31:32 | 275.5 s | `work/CSK-005/logs/verify-mutants.log`, `work/CSK-005/logs/mutants/<id>.log` |
| 21 | `pgrep -a sleep` (after the mutants) | 0 (pgrep 1: none) | 17:36:22 | 0.15 s | `work/CSK-005/logs/verify-pgrep-sleep-after-mutants.log` |
| 22 | Red re-run: the final locked tests against the `aeded25` `lib.rs` (sha256 f862079f...c352), scratch workspace, `--no-fail-fast` | 101 (expected red) | 17:36:26 | 69.5 s | `work/CSK-005/logs/verify-red-rerun-aeded25.log` |
| 23 | End state: `git rev-parse HEAD; git status --porcelain; sha256sum ...; git diff aeded25 \| sha256sum; stat; sha256sum -c tests.lock; uptime` | 0 | 17:37:55 | 0.12 s | `work/CSK-005/logs/verify-tree-state-end.log` |

#### Results (earlier run)
- **check.sh (6):** `== all checks passed`. TypeScript: 0 tests (no package tests). Rust: fmt, clippy, `cargo test --workspace` across 44 test binaries: **263 passed, 0 failed, 7 ignored**; `pins check` ok; check-todos, check-claims, vector regeneration and vector schema ok; `cargo check --locked` ok for the four adapters (offline, from cache). The script calls cargo without `--offline`; the run set `CARGO_NET_OFFLINE=true` so cargo could not fetch. The script itself was not changed.
- **zk-diff-harness check.sh (7):** 33 test binaries, **218 passed, 0 failed, 7 ignored**; `pins: adapters agree with pins/zk-diff-harness/verifiers.json`.
- **cargo test --offline --workspace (8):** 44 binaries, **263 passed, 0 failed, 7 ignored**.
- **fmt (9), clippy -D warnings (10):** exit 0, no output besides `Finished` (clippy reused the results from the check.sh build of the same tree).
- **sik-zkd-verifiers (11):** unit tests 9/9 ok, including `tests::hang_is_killed_and_reported_as_timeout` (AC8); `process_group_timeout` 6/6 ok; `timeout_fix_round` 6/6 ok.
- **20-run loops (12, 13, AC12):** `process_group_timeout`: 20/20 runs exit 0, 6 passed and 0 failed in every run, binary wall 1.145-1.265 s. `timeout_fix_round`: 20/20 runs exit 0, 6 passed and 0 failed in every run, binary wall 0.368-0.511 s. Load average (1, 5, 15 min) during the loops: 5.94, 8.25, 5.14 before; 5.96, 7.97, 5.16 after (4 CPUs). (corrected, F7) The source of that load was not identified [I]; the earlier wording "another project was using the machine" was an inference, not something a recorded run showed. Run-level load: 2.51, 2.18, 1.71 at the start (1) and 5.26, 7.71, 5.12 after the repo runs (18).
- **Per-test elapsed, maximum over the 20 runs** (libtest `--report-time`, i.e. the whole test function including scratch setup and request build, not only `verify`; the bound in the tests is 3 s):

  | Test | Max |
  |---|---|
  | ac2_grandchild_hang_is_crash_timeout_under_3s_on_any_sh | 0.383 s |
  | ac3_no_process_of_the_adapter_group_survives_a_timeout | 0.381 s |
  | ac4_adapter_leads_its_own_process_group | 0.104 s |
  | ac5_large_request_to_adapter_that_never_reads_stdin_times_out | 1.049 s |
  | ac6_reply_then_held_pipe_is_crash_timeout_never_accept | 0.382 s |
  | ac7_setsid_descendant_holding_pipes_does_not_block_verify | 0.872 s |
  | r3_duration_max_timeout_passes_reply_through_without_panic | 0.121 s |
  | r3_u64_max_seconds_timeout_passes_reply_through_without_panic | 0.122 s |
  | r3_overflow_boundary_timeouts_pass_reply_through_without_panic | 0.438 s |
  | r6_control_same_info_reply_without_hang_is_ok | 0.138 s |
  | r6_info_reply_then_hang_is_err_never_ok | 0.343 s |
  | r6_info_reply_then_exit_with_held_stdout_is_err_never_ok | 0.366 s |

  `--report-time` is a libtest option that stable Rust gates; `RUSTC_BOOTSTRAP=1` was set in the environment of the test binary only, at run time. The binaries are the ones `cargo test --offline -p sik-zkd-verifiers` built from this tree (`process_group_timeout-63096f6133f55314`, `timeout_fix_round-3f087f4c56ee3efc`; sha256 in the loop logs). No compile flag changed.
- **AC8 (14):** test module byte-identical to `aeded25` (empty diff), and its 9 tests pass in (6), (8) and (11).
- **AC10 (15):** `git diff --exit-code aeded25 -- Cargo.toml Cargo.lock crates/zkd-verifiers/Cargo.toml` exit 0; `unsafe_code = "forbid"` at `crates/zkd-verifiers/Cargo.toml:15` (and workspace `Cargo.toml:67`); `const KILL_PROGRAM: &str = "/usr/bin/kill";` at `lib.rs:33`, used at `lib.rs:182`; no `unsafe` or `pre_exec` in `lib.rs`.
- **R4 (16):** no `thread::spawn` in the non-test code.
- **Strays (2, 17, 21):** no `sleep` process before the run, after the repo runs or after the mutants and the red re-run (`pgrep` exit 1 each time; also inside (22) after the red re-run).
- **tests.lock (3, 23):** both lines `OK` at the start and at the end.

#### AC11: hand mutants (earlier run; superseded by the current table above)
How: the workspace manifest, `Cargo.lock`, `crates/`, `pins/`, `schemas/`, `docs/zk-diff-harness/` and `scripts/zk-diff-harness/` were copied to the session scratchpad (`.../scratchpad/mut/ws`), built with its own `CARGO_TARGET_DIR` (`.../scratchpad/mut/target`). Each mutant is one textual change to a pristine copy of `lib.rs` (sha256 2414...c51e), asserted to match exactly once (`.../scratchpad/mutants.py`); the diff is at the top of each `logs/mutants/<id>.log`. Command: `cargo test --offline -p sik-zkd-verifiers --no-fail-fast`. Every mutant compiled (no `could not compile` in any log; the `error:` lines are cargo's "test failed" notices). After every mutant, the repo `lib.rs` sha256 was 2414...c51e (unchanged); the scratch copy was restored at the end. The control (unmutated copy) passed 21/21. One run per mutant. Only two locked files existed then, so no row here shows AC13 or AC14.

| Id | Check removed (one change) | Exit | Tests that fail (reason from the log) |
|---|---|---|---|
| G | **Group signal**: `kill_group(child)` replaced by `false` | 101 | `ac3_no_process_of_the_adapter_group_survives_a_timeout` ("still running 1s after verify returned: background grandchild sleep"). (corrected, F8) Only AC3 of the two files then; AC2 still passes; the likely reason is that the bounded reader wait returns at the end of the grace period although the grandchild still holds the pipes [I: from reading lib.rs; not measured]. (Clippy `-D warnings` also flags this mutant: `kill_group` and `KILL_PROGRAM` become unused.) |
| PG | Own process group: `cmd.process_group(0)` removed | 101 | `ac4_adapter_leads_its_own_process_group` ("adapter pid ... is in process group ..., not its own"), `ac3_...` (grandchild still running) |
| P | **Deadline covering the pipes**: first `receive_until(&rx, deadline)` waits without bound | 101 | `ac2`, `ac3`, `ac5`, `ac6`, `ac7` (verify returned after 30.02-30.30 s, bound 3 s), `r6_info_reply_then_hang_is_err_never_ok`, `r6_info_reply_then_exit_with_held_stdout_is_err_never_ok` (Err after 30.0 s, bound 3 s), `tests::hang_is_killed_and_reported_as_timeout` |
| S | **Stdin write inside the deadline**: request written on the host thread, blocking | 101 | `ac5_large_request_to_adapter_that_never_reads_stdin_times_out` (verify returned after 30.93 s, bound 3 s) |
| N1 | **No parse on the timeout path** (exchange): stdout kept when `timed_out` | 101 | `r6_info_reply_then_hang_is_err_never_ok`, `r6_info_reply_then_exit_with_held_stdout_is_err_never_ok` (`info()` returned `Ok(AdapterInfo ...)`) |
| N2 | **No parse on the timeout path** (verify): `if ex.timed_out` early return disabled | 101 | `ac2`, `ac3`, `ac5`, `ac6`, `ac7` (detail without "timeout": "adapter killed by signal 9" / "unparseable adapter output"), `tests::hang_is_killed_and_reported_as_timeout` |
| B | **Bounded reader wait**: post-stop `receive_until(&rx, grace)` waits without bound | 101 | `ac7_setsid_descendant_holding_pipes_does_not_block_verify` (verify returned after 30.03 s, bound 3 s) |
| D | R3 saturating deadline: `Instant::now() + self.timeout` | 101 | `r3_duration_max_...`, `r3_u64_max_seconds_...`, `r3_overflow_boundary_...` ("overflow when adding duration to instant" panic in `lib.rs`) |
| M1 | R1: blocking `child.wait()` after the kills | 0 | none. **Reviewed, no test** |
| M2a | R2: exit poll calls `try_wait` before the deadline check | 0 | none. **Reviewed, no test** |
| M2b | R2: `if left.is_zero() { return; }` removed from `receive_until` | 0 | none. **Reviewed, no test** |
| M5 | R5: capped reader keeps reading without sending | 0 | none. **Reviewed, no test** |
| S1 | S1: deadline re-check after `try_wait` removed (`reaped_late = false`) | 0 | none. **Reviewed, no test** |
| S2 | S2: grace period starts before `kill_group` | 0 | none. **Reviewed, no test** |
| R12a | R12: "process group not signalled" detail removed | 0 | none. **Reviewed, no test** (listed in CONTRACT limits) |
| R12b | R12: group signal moved after the adapter is reaped (this form also used a blocking `child.wait()`, i.e. combined with M1; spec review F3; see R12b-r in the current table) | 0 | none. **Reviewed, no test** (listed in CONTRACT limits) |

#### Red run (earlier run, still the record for AC1-AC7, R3, R6)
- **On record (not re-run by me in that form):** `logs/red.log` (Test author, 2026-12-07T15:16:51Z, `aeded25`, test file sha256 bb4aa07..., an earlier version of the locked file): AC2-AC7 all failed for the reasons the contract states: AC2, AC5, AC6, AC7 returned after 30.01-30.04 s (bound 3 s); AC3 had the grandchild still running; AC4 had the adapter in the test's process group; AC5 detail lacked "timeout"; AC6 got `Accept`. 0 passed, 6 failed. `logs/red-fix.log` (Test author, 15:47:11Z, first green `lib.rs` 4abefcf2...): the three R3 tests failed with the "overflow when adding duration to instant" panic; the R6 tests failed against a scratch mutant with the stdout blanking removed (`info()` returned `Ok`).
- **Re-run on the final locked files (22), that session:** `aeded25` `lib.rs` with the final tests (sha256 7f44...bb78 and 2a23...f892) in the scratch workspace. Unit tests 9/9 ok. `process_group_timeout`: 0 passed, 6 failed, same reasons as `red.log` (AC4 group; AC3 grandchild running; AC2, AC5, AC6, AC7 returned after 30.01-30.03 s; AC5 detail without "timeout"; AC6 `Accept`). `timeout_fix_round`: 4 passed, 2 failed: both `r6_*` (`info()` returned `Ok`). The three R3 tests **pass** on `aeded25`, which measures the timeout with `start.elapsed() >= self.timeout` (no `Instant + Duration`); the overflow came in with the first CSK-005 implementation (`red-fix.log`). R3 therefore guards against that regression, not against a defect at `aeded25`. R6 **fails** on `aeded25` (`info()` parsed a reply after a 30 s wait); the contract line "Expected to pass on the current code" refers to the first green implementation, which already blanked stdout on timeout (`red-fix.log`). No `sleep` was left after the red re-run.

#### Hand-off claims checked against the earlier run
| Claim (source) | Recorded run | Result |
|---|---|---|
| `lib.rs` sha256 2414...c51e is the final tree (Lead's request; `green-docs.log` "sha256 after") | (4), (23) | Matches |
| `tests.lock` lists the two locked files, both edits applied (Lead's request; CONTRACT "Approved changes to locked tests") | (3), (23) | Both `OK`. The hashes match; that the user ran and approved the edits is a CONTRACT record, not something a run can show |
| fmt, clippy, `cargo test -p sik-zkd-verifiers` pass (`green-docs.log`, Implementer, 16:58:24Z) | (9), (10), (11) | Pass on that tree. The Implementer's runs predate the last locked-test edits (17:18-17:19Z), so they were not on the final tests; superseded by that run |
| M1, M2a, M2b, M5 fail no test (REVIEW.md fix-round re-review) | (20) | Reproduced: no test fails for any of the four |
| M2c "caught by five tests" (REVIEW.md) | none | **Not run**; no recorded Verifier run supports it |
| Security reviewer probes: traced adapter 20.1 s and 4.08 s vs 1.50 s; RLIMIT_NPROC fallback; 4 MiB serialisation ~0.76 s (REVIEW.md, CONTRACT; tagged "not evidence") | none | **Not run**; still unsupported by a Verifier run |
| AC5 serialisation 1.9 s and 1-in-20 failure at 4 MiB (CONTRACT, citing `green-fix.log`) | none | Not re-run (the 4 MiB form is gone from the tests); with the 1 MiB request AC5 passed 20/20, max 1.049 s |

The earlier run's "Not run" and "What a green result here does not establish" lists are replaced by the current ones above. One line in them is now out of date: "The group signal itself is guarded by one test (AC3) only" (with the third file it is AC3 and AC13).

Lead note, 2026-12-07T18:21:14Z (after the current run; documents only): CONTRACT.md, REVIEW.md, REVIEW-claims.md and docs/zk-diff-harness/TASKS.md were edited for claims re-audits (wording, source tags, the A10 approved-changes line, follow-ups). Re-checked now:
```
24142443979dd5ad7634b73432b2088bb458ee309bdeb29567865618c062c51e  crates/zkd-verifiers/src/lib.rs
7f44004894dacf0c3c5ff7c0300b7c1c795be736a1b6835a30d8bf292c24bb78  crates/zkd-verifiers/tests/process_group_timeout.rs
2bd27a0dd1552032ddc5b0a9d21f7ac0a77b0cba7493913228e5b1c7e46785c8  crates/zkd-verifiers/tests/timeout_exit_and_stderr.rs
2a2399df889e3b44bbe807afae5142e90e544fd3dbfccdaffa46cbe36ecff892  crates/zkd-verifiers/tests/timeout_fix_round.rs
a18d01e385a2aacb370e16d333f25b8655e3c45060b53ac6b9124469fe464a4b  work/CSK-005/tests.lock
74f432f11dc53c469618f9f46a6fc23d785bd17267c40736a9654747032a3a22  docs/zk-diff-harness/SPEC.md
a389933d4fceb9ff81ab49b254b9a1a1a1fb9626534c098c9e96b2ff2f21a324  work/CSK-005/CONTRACT.md
a9bf5c695975091928512838705c58a3193f085ba41d397f37bb4cddfdf016a5  docs/zk-diff-harness/TASKS.md
crates/zkd-verifiers/tests/process_group_timeout.rs: OK
crates/zkd-verifiers/tests/timeout_fix_round.rs: OK
crates/zkd-verifiers/tests/timeout_exit_and_stderr.rs: OK
git diff aeded25 -- crates Cargo.toml Cargo.lock | sha256sum: 7f29199ecc247b7f1aca4c1cc7a8223c0b1cacf42d8554020bea3ab7045bc8c0
```
No code, test or tests.lock change since the run; no result above depends on these documents.

## AC9: CI on ubuntu-24.04 (recorded by the Lead, 2026-12-07)
GitHub Actions run 47893624824, workflow `check`, commit fd1800a, runner image ubuntu-24.04: conclusion `success` [P 2026-12-07: `gh run list`, `gh run view --log`]. In the log: 265 passed, 0 failed across all test binaries; `process_group_timeout` (AC2-AC7), `timeout_fix_round` (R3, R6) and `timeout_exit_and_stderr` (AC13, AC14) all `ok`; `tests::hang_is_killed_and_reported_as_timeout` `ok` (it failed after 30 s in runs 47827220153, 47834995454 and 47848754458). The log does not print what `/bin/sh` is, so "dash on the runner" stays [I] (Ubuntu default), but the fix is now shown on the host where the bug appeared. One CI run only; not a timing bound under load.
