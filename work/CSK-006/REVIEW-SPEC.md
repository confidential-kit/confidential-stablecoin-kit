<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-006 spec review: findings and dispositions
Separate internal review pass, 2026-12-27; not a review by an outside person. Verifier (all 7 equations per limb), context hash and contract match the spec. No blocker in the code.

| Id | Severity | Finding | Disposition (Lead) |
|---|---|---|---|
| S1 | should fix | No test fails if `omega` stops depending on the responses (T5, C3); shown by mutation in a scratch copy. The code is correct | new locked test, with a recorded mutation |
| S2 | should fix | Three untrue doc lines: admin "freeze", nobody can extend TTL, a message no tool prints | fixed |
| S3 | should fix | No testnet figure for an audited payment; old recorded run not labelled version 1 | testnet run and label |
| N1 | note | `wrong_copy_is_refused_on_chain` isolates an equation only in its last case | covered natively; kept |
| N2 | note | `ce verify` context mismatch has no test | new locked test |
| N3 | note | `error_codes_are_unique` omits 600 to 602 | compiler rejects duplicates; kept |
| N4 | note | Older SPEC tables (2, 4, 7, 8.1, 9) not updated | pointer to section 14 added |
| N5, N6 | note | Stale lines in API.md and TASKS.md | fixed |
| N7 | note | Files outside the listed scope | recorded in CONTRACT.md |
