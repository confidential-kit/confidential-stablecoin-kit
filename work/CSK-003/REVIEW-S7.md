<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003 S7 reviews (spec and security)

Saved by the Lead, 2026-12-05, condensed from the two reviewers' reports. Both were fresh-context and read-only. Both ran the locked tests with `--include-ignored` (forgery_pins 7 passed, fetch_forgery_script 10 passed) and found `tests.lock` OK. These counts are the reviewers' own report, from before the fix round; line numbers below refer to the pre-fix script. Network mode was not run by either reviewer (the Verifier ran it later, see EVIDENCE.md).

Neither found a wrong pinned value. Neither found a case where bad bytes are accepted. No verifier was run against the artefact, so the C18 stop condition (an accepted invalid input) was not tested.

## Findings and Lead decision

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| R1 | spec F1, sec F1 | Medium | Default tests use only empty or missing files. A script with the SHA-256 check removed passes them all; the tests that would catch it are `#[ignore]` | Fix: new locked test file, scratch kit root with made-up pins |
| R2 | spec F2 | Low | Default cache location is checked only by a text search that a comment satisfies | Fix: same new test file |
| R3 | spec F3, sec F2 | Low | No rejection test for the script's pins parser (`fetch-forgery.sh:72-192`) | Fix: same new test file |
| R4 | sec F3 | Low | A symlinked folder under the cache sends files outside the cache root (`fetch-forgery.sh:236-269`) | Fix: spec sentence, test, code |
| R5 | sec F4 | Low | A symlink at a pinned cache path is accepted as cached (`fetch-forgery.sh:214-217`) | Fix: spec sentence, test, code |
| R6 | sec F5 | Low | SPEC 2.4 says forging material was "never fetched"; it is on disk in cargo's git checkout of the verifier crate | Fix: Spec owner wording |
| R7 | spec F4 | Low | UPSTREAM-FACTS S7 addendum lacks commands and outputs (AC2); `f52bb4eb` described inconsistently | Fix: Lead appends to the record |
| R8 | sec F6, F7 | Info | Redirect options do nothing without `-L`; no `curl -q`; no timeouts | Fix: code |
| R9 | sec F9, F11 | Info | Stale temp files survive SIGKILL; a set `CDPATH` breaks the script | Fix: code |
| R10 | spec N1 | Note | SPEC 9 lists `zkd forgery fetch`; no CSK-003 step owns it | Open: user decides |
| R11 | sec F13, F4 | Carry to S8b | Rust reader of `forgeries.json`: typed structs, `deny_unknown_fields`, same path rules. Verifiers get the same buffer that was hashed | Carried |
| R12 | sec F8, F10, F12 | Info | `--source` has no size cap; `--cache` accepts a tracked folder; deep JSON gives a traceback | Not fixed: needs local write access or a changed committed file; fails closed for F8 and F12 |
| R13 | spec N2 | Note | `--source` layout differs from the S0 cache copy; one test stricter than SPEC; a test header line is out of date | Not fixed: locked file, no behaviour effect |

Not checked by either: real network behaviour, upstream licence re-read, macOS/BSD tools.

## Re-review of the fix round (security, 2026-12-05)
R1-R5, R8, R9 reported closed. 10 + 5 passed (5 ignored). R8 and R9 have no locked test.

| Id | Sev | Finding | Decision |
|---|---|---|---|
| N1 | Low | A pinned file named `.fetch-forgery.*` is deleted by stale cleanup for a later file in the same folder, yet exit 0. Not reachable with the committed pins | Fix: clean each folder before any file lands |
| N2 | Info | Two runs on one cache can remove each other's temp file; fails closed (reasoned, not reproduced) | Not fixed |
| N3 | Info | TERM/HUP trap waits for curl to return (up to 120 s) | Not fixed |
| N4 | Info | Folder at a pinned path gets a misleading message; long header lines | Fix the message |
| N5 | Info | No locked test for curl flags, status check, stale cleanup, CDPATH, owner/rev/repo parser rules | Open gap |
| N1b | Carry to S8b | The reader of the cache must fail if a pinned file is missing | Carried |
