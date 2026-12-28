<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-007: confidential-viewer moves in
Tier: B        Milestone: M5 (code, fixtures, schemas and docs; its web page moves later)        Date: 2026-12-27
Approved by the user: not required (Tier B)

## Goal
Copy confidential-viewer to the paths in `MIGRATION.md` with no behaviour change. The source folder is read-only.

## Acceptance criteria
- [x] Only path strings differ in `src`, `test`, `scripts`, plus one comment in a test helper. Small doc edits, listed in EVIDENCE, remove a local folder path, dead file references and stale notes.
- [x] Fixtures and schemas byte-identical to the source.
- [x] 63 of 63 viewer tests pass here, as in the source; `pnpm check` exits 0.
- [x] `fixtures:check` decodes 866 events.
- [x] Separate internal review and Verifier run (2026-12-27).

## What these checks cannot catch
Moving code shows nothing about whether it is correct. Decryption with a viewing key is still not built.

## Out of scope
`web/`, the shared OpenZeppelin checkout, any behaviour change.
