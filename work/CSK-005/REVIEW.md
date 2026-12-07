<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-005 reviews (spec and security)

Saved by the Lead, 2026-12-07, condensed from two fresh-context read-only reviews of the uncommitted diff on aeded25. Both report `cargo test --offline -p sik-zkd-verifiers` passing in their own sessions (not evidence; the Verifier records the evidence run). The security reviewer ran hostile-adapter probes in a scratch crate; nothing in the repo changed. No finding makes the harness classify an invalid input as `accept`/`reject` (C18 not triggered).

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| R1 | sec F1 | Medium | `stop()` calls blocking `child.wait()` after the kills; a ptrace-attached adapter's zombie blocks it indefinitely (reproduced [P 2026-12-07, security reviewer scratch probe; not evidence]: 20.1 s, unbounded with `sleep` forever). Breaks SPEC 3.2 "Bounded return" and I9 | Fix now: poll `try_wait` against the grace budget, never block; leave an unreaped zombie if needed. Test if it can be made portable (Fedora ptrace_scope 0, Ubuntu 1), else review + hand mutant |
| R2 | spec F1, sec F7 | Low | A completion observed after the deadline is still classified (`try_wait` before the deadline check; `recv_timeout(0)` drains queued messages) | Fix now: classify only if both EOFs and the exit are observed with `now < deadline`; timing-dependent, review + hand mutant |
| R3 | sec F2 | Low | `Instant::now() + timeout` panics for huge timeouts (`u64::MAX` s); `zkd run --timeout` is unbounded | Fix now (`checked_add`, saturate); test |
| R4 | sec F3 | Low (C12) | `thread::spawn` panics on EAGAIN after the adapter is spawned; adapter is never killed | Fix now: `thread::Builder::spawn`, on error `stop()` and return `Err` |
| R5 | sec F5 | Low | A reader at its cap keeps reading after `verify` returns (up to about one core per escaped writer [E: read from the reader loop; not measured]) | Fix now: the reader stops once the host stops listening |
| R6 | spec F2 | Low (C6) | Stdout blanking on the timeout path is only observable through `info()`, which no test calls | Fix now: new locked test on `info()` timeout (returns `Err`, never `Ok`) |
| R7 | sec F4 | Low | Threads, fds and request memory pile up across requests when a descendant holds a pipe (normal and timeout paths) | SPEC 3.2 "Not guaranteed" names it (Spec owner); TASKS follow-up |
| R8 | sec F8a, F8c | Info | I9 states no group process survives without the exceptions SPEC 3.2 lists (failed group signal, tracer); contract says hung adapters "finish or fail on their own" after Ctrl-C, which is not true for a hung adapter outside the foreground group | Spec owner: I9 wording; contract limits line |
| R9 | sec F6 | Info | `info()` timeout error does not say "timeout" | TASKS follow-up (`info()` beyond `exchange` is out of scope) |
| R10 | sec F8b | Info (existed before) | Detail uses `as_secs()`: sub-second timeouts read "timeout after 0s" | TASKS follow-up |
| R11 | sec F9 | Info (existed before) | Raw stderr bytes unescaped in `detail`; `info()` accepts a reply whatever the exit status | TASKS follow-up |
| R12 | spec AC11 table | Info | No test fails if the group signal moves after reaping, or if the "process group not signalled" detail is removed | Listed in "What these checks cannot catch" (already argued, not tested) |

## Fix-round re-review (security, 2026-12-07)
Fresh-context, read-only in the repo; probes and hand mutants in a scratch copy (lib.rs checked byte-identical after each). R1-R5 hold; no regression; C18 not triggered. The reviewer's own `cargo test -p sik-zkd-verifiers` passed (not evidence).

| Id | Sev | Finding | Decision |
|---|---|---|---|
| S1 | Low | R2 gap: a pause between the deadline check (lib.rs:308 in the reviewed fix-round tree) and `try_wait` (312; now lib.rs:323-331) lets an exit first seen after the deadline be classified | Fix now: re-check `now < deadline` after `try_wait` returns `Some` |
| S2 | Low | Grace deadline is computed before `kill_group` runs, so a slow `/usr/bin/kill` eats the reap window | Fix now: start the grace period after `kill_group` returns (SPEC 3.2 already allows the signal time) |
| S3 | Info | An adapter can force the "process group not signalled" fallback by exhausting RLIMIT_NPROC (reproduced; detail reports it) [P 2026-12-07, security reviewer scratch probe; not evidence] | "What these checks cannot catch" (Spec owner) |
| S4 | Info | SPEC fix-round amendment still PROVISIONAL though A6 is approved | Spec owner: freeze |
| S5 | Info | Serialising a 4 MiB request takes ~0.76 s (debug) [P 2026-12-07, security reviewer scratch probe; not evidence] before the spawn; known AC5 timing cause | User decision 2026-12-07: AC5 request lowered to >= 1 MiB (locked-test change run by the user) |

Hand mutants with no failing test (AC11 rows "reviewed, no test"): M1 blocking `wait()` after the kills (traced-adapter probe 4.08 s vs 1.50 s) [P 2026-12-07, security reviewer scratch probe; not evidence]; M2a deadline check after `try_wait`; M2b `left.is_zero()` return removed; M5 capped reader keeps reading without sending. M2c (grace-time completion counted) failed five tests in the security reviewer's scratch run [P 2026-12-07, security reviewer scratch probe; not evidence; not re-run by the Verifier, see EVIDENCE.md].

## Final spec review (fresh context, 2026-12-07)
Read-only in the repo; mutants and probes in a scratch copy of the Verifier's workspace.

| Id | Sev | Finding | Decision |
|---|---|---|---|
| X1 (spec F1) | High | Exit deadline in the exit poll (`if left.is_zero() { break; }`, lib.rs:322-326) has no test: deleting it leaves 21/21 passing [P 2026-12-07, spec reviewer scratch run; not evidence; reproduced in EVIDENCE.md current run: under X1 only AC13 fails, 30.02 s]; an adapter that closes both pipes then hangs makes `verify` wait until it exits (probe 5.01 s vs 0.31 s pristine) [P 2026-12-07, spec reviewer scratch probe; not evidence] | User 2026-12-07: add AC13 (new locked test) |
| X2 (spec F2) | Medium | stderr half of `both_eof` (lib.rs:131) has no test: with `both_eof = stdout_eof` a reply is accepted while a descendant holds stderr (probe `Accept` in 13 ms vs `Crash` timeout pristine) [P 2026-12-07, spec reviewer scratch probe; not evidence] | User 2026-12-07: add AC14 (new locked test) |
| F3 | Low | Mutant R12b combines the reorder with M1's blocking wait; conclusion (no test fails) still holds | Verifier: re-run R12b as a reorder only |
| F4 | Info | TASKS ZKD-009 Status line edit goes beyond "one note" | Accepted by the Lead (claims audit C9) |

AC11 rows G, PG, P, S, N1, N2, B, D of the earlier two-file table confirmed faithful single changes (the reviewer's reading, not a run; the current table adds X1, X2 and R12b-r, run by the Verifier); Q2 (diff against SPEC 3.2/I9) and Q3 (ACs) no findings.
