<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-006 security review: findings and dispositions
Separate internal review pass, 2026-12-27; not a review by an outside person. Unaudited code; this is not an audit. No blocker found.

| Id | Severity | Finding | Disposition (Lead) |
|---|---|---|---|
| S1 | should fix | THREAT-MODEL and CRYPTO-SPEC section 8 still describe one admin-scheduled auditor key; nothing on self-registration, no key rotation, payer may name nobody or a friendly auditor, public auditor address, forward-only revoke | fix (docs) |
| S2 | should fix | The auditor can read a payment only if every limb is below 2^16, which in stage 1 only the issuer checks. An issuer that skips the check can approve a copy the auditor cannot open, and the tools then say "wrong key" | fix (SPEC 14.6, tool wording, later the page) |
| S3 | should fix | No test shows the issuer check refusing an out-of-range limb | fix (new locked test) |
| S4 | should fix | A payload without the `auditor` key is refused `BadEncoding`; `run.ts` still builds that form; SPEC 14.3 does not say the key is always present | fix (run.ts, SPEC, test) |
| N1 | note | `ce verify` ignores a supplied `auditor_key` | fix |
| N2 | note | `issuer-check` accepts any non-zero auditor epoch and does not say which auditor and key it used | fix |
| N3 | note | Opening does not show that bytes came from the chain | page requirement: read the event from the contract, check the named address |
| N4 | note | The log chain does not commit to the auditor address (stated in SPEC 14.4) | recorded in the threat model |
| N5 | note | Auditor and grant entries have no public TTL extension; archival untested | recorded as a limit |
| N6 | note | Secret handling follows the old pattern; copies can remain in memory | extend RISKS R22 |
| N7 | note | `SIGMA_VERSION` stays 1 for both shapes | deliberate; record under C15 |

## Re-check of the fixes (same reviewer, 2026-12-27)
Closed: S1, S2 (the page warning belongs to CSK-008), S3, S4, N1, N2, N6, N7, and the spec review's S1 and S2.

| Id | Severity | Finding | Disposition |
|---|---|---|---|
| O1 | should fix | `run.ts` unwrap step signs even when the issuer's decision is "refused" (older than this ticket; did not happen in the recorded run) | being fixed with CSK-008, which edits the same file |
| O2 | note | `run.ts` checks the approved hash but not the contract, function or sub-calls of the entry it signs | being fixed with CSK-008 |
| O3 | note | Two stale lines about auditor key scheduling | fixed |
