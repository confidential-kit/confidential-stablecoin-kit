# CSK-005 claims audit (2026-12-07)

Fresh-context claims-auditor, read-only. No G-ZK, G-NOVELTY or G-CRYPTO wording in scope. `scripts/confidential-engine/check-claims.sh` exit 0 (does not cover these files; no harness claims linter exists). EVIDENCE.md not yet written: re-audit after the Verifier.

| Id | Sev | Where | Finding | Owner |
|---|---|---|---|---|
| C1 | Medium | SPEC 3.2 (stderr), lib.rs module doc | "first 4 KiB of stderr into every crash `detail`": four crash paths carry no stderr | Spec owner + Implementer (doc) |
| C2 | Medium | SPEC I9, 3.2 "Not guaranteed" | I9 claims no process left running; SIGKILL is asynchronous, D-state and fork races missing from the exceptions | Spec owner |
| C3 | Low | SPEC I9, 3.2 | "a request that misses its deadline is `crash`": `info()` returns an error without "timeout" (R9) | Spec owner |
| C4 | Low | SPEC 3.2 "Not guaranteed" | helper-thread and `try_wait` error paths drop `group_signalled`; detail is only "could not run adapter" | Spec owner (wording) |
| C5 | Low | SPEC 3.2 "On the deadline" | reads as unconditional; S1 late-reap path is an exception | Spec owner |
| C6 | Low | lib.rs module doc | "whole group is killed", "cannot exhaust memory" overstate | Implementer (doc) |
| C7 | Low | CONTRACT:9, process_group_timeout.rs:2-3 (locked) | "fixed bound, whichever shell": signal time unbounded; dash untested until AC9 | Spec owner; locked file by user script |
| C8 | Low | locked tests | dash claims untagged | user script ([I] tags) |
| C9 | Low | TASKS.md:79-81 | CI failure tied to dash untagged; DONE status lacks reopened marker | Spec owner |
| C10 | Low | ROOT-CAUSE.md, CONTRACT:16-17 | "not yet reproduced" now stale (red.log AC2 30.01 s); dash cause still [I] | Spec owner (append status, no rewrite) |
| C11 | Low | CONTRACT:143 | "the two hosts tested": only Fedora so far | Spec owner |
| C12 | Info | lib.rs `DRAIN_GRACE` doc | incomplete | Implementer (doc) |
| C13 | Info | lib.rs `receive_until` doc | too absolute | Implementer (doc) |
| C14 | Info | REVIEW.md, CONTRACT | measurements untagged | Spec owner |

Locked-test parts (C7 test header, C8) are folded into the user-run script with the AC5 change.

## Re-audit after EVIDENCE (2026-12-07)
Read-only, fresh context. 0 Medium, 5 Low, 5 Info; no G-ZK, G-NOVELTY or G-CRYPTO wording; nothing claims AC9, ubuntu or dash as shown. Every pass claim in EVIDENCE.md matches a fresh log with an exit code; tree hash matches. C1-C10, C12, C13 fixed; C11 and C14 residuals are F1, F2, F4, F5.

| Id | Sev | Where | Decision |
|---|---|---|---|
| F1 | Low | CONTRACT "Two hosts only" | Fixed by the Lead: "Two hosts planned", ubuntu not yet run |
| F2 | Low | CONTRACT "Under 3 s on two machines" | Fixed by the Lead: one machine so far |
| F3 | Low | CONTRACT Goal, dash cause stated as fact | Fixed by the Lead: [I until AC9] |
| F4 | Low | REVIEW M2c "caught by five tests" | Fixed by the Lead: tagged scratch probe, not re-run |
| F5 | Low | REVIEW R5 "about one core" | Fixed by the Lead: tagged [E], not measured |
| F6 | Info | REVIEW S1 stale line refs | Fixed by the Lead |
| F7 | Info | EVIDENCE load source | Left: Verifier's file; noted here (source of load not identified [I]) |
| F8 | Info | EVIDENCE mutant G cause | Left: Verifier's file; the cause stated for AC2 passing is [I] |
| F9 | Info | locked test header, CONTRACT title "stops the whole process group" | Follow-up (TASKS): needs a user-run locked-test edit |
| F10 | Info | SPEC I9 traced-process clause placement | Follow-up (TASKS): frozen SPEC, needs Spec owner and user approval |

## Re-audit 3, final run after A10 (2026-12-07)
Read-only. 0 High/Medium, 1 Low, 5 Info. Every pass/fail claim in the current EVIDENCE run matches a log with an exit code; nothing claims AC9, ubuntu or dash as shown.

| Id | Sev | Finding | Decision |
|---|---|---|---|
| K1 | Low | CONTRACT.md changed after the evidence run (approved-changes line), so its hash in EVIDENCE is stale | Lead note appended to EVIDENCE.md with re-checked hashes; documents only |
| K2 | Info | REVIEW X1 "21/21 passing" untagged | Fixed (tagged; reproduced in the current run) |
| K3 | Info | REVIEW "AC11 rows ... confirmed" read as confirming the current table | Fixed (scoped to the earlier table); current table's X1/X2 rows were defined by the spec reviewer and run by the Verifier; raised with the user at sign-off |
| K4 | Info | CONTRACT A10 red-step line not tied to the recorded run | Fixed |
| K5 | Info | drop-guard comments in locked tests overstate | Follow-up in TASKS (user-run locked-test edit, with F9) |
| K6 | Info | CONTRACT A10 locked-test line cites no source | Fixed |
