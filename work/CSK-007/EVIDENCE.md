<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-007
Run by the writer of the change on 2026-12-27, not by an independent Verifier. Base commit `4bdb759`, uncommitted tree.

| # | Command | Exit | Result | Log |
|---|---|---|---|---|
| 1 | source project: `node --test test/*.test.ts` | 0 | 63 pass, 0 fail (baseline) | not kept |
| 2 | `pnpm check` | 0 | type check clean; 63 pass, 0 fail, 0 skipped | `logs/ts-check.log` |
| 3 | `packages/viewer`: `pnpm run fixtures:check` | 0 | 57 + 766 + 10 + 33 = 866 events decoded | `logs/fixtures-check.log` |
| 4 | `diff -r` of fixtures and schemas against the source | 0 | identical | not kept |
| 5 | engine crates: `cargo test --offline` | 0 | 45 pass, 0 fail | not kept |

Changes other than paths: `@types/node` 24.19.2 (source resolved 26.6.6) to match the kit; `@stellar/stellar-sdk` pinned to 17.4.0, the version the source already resolved; `web:build` script dropped until the web page moves.

## Not run, and why
- `scripts/check.sh` in full: not run after this change.
- `cvw fixtures verify`: exits 1 here because OpenZeppelin's 18 vector files are not downloaded in this repo.

## Verifier (independent review and run, 2026-12-27 UTC)

Read only on `../confidential-viewer`. `HEAD` `4bdb75959dfb0c3c28f60cccd78f996e4d597a71`, uncommitted tree; file manifest `work/CSK-006/logs/tree-verifier.sha256` (SHA-256 `a9a496cd…7c859`).

**Verdict:** no behaviour change found. The code, fixtures and schemas are as claimed. The list of differences above is incomplete (items below).

| # | Command | Exit | Result |
|---|---|---|---|
| 1 | `diff -r` of `src`, `test`, `scripts` against the source | 1 (differences) | path strings in `src/cli.ts`, 7 files under `test/` (6 with paths, `test/helpers/fake-backend.ts` with one comment) and 3 scripts; nothing else |
| 2 | `diff -r` of `fixtures` and `schemas` | 0, 0 | identical |
| 3 | `bash scripts/check.sh` in a scratch copy without CSK-003's six files, from 23:06:18 UTC (`work/CSK-006/logs/check-verifier.log`) | 0 | type check clean; TypeScript 63 pass, 0 fail, 0 skipped |
| 4 | `node scripts/capture-testnet-events.ts --check` in the copy (`work/CSK-006/logs/fixtures-check-verifier.log`) | 0 | 57 + 766 + 10 + 33 = 866 events decoded |
| 5 | source tests, on a copy of the source folder: `node --test test/*.test.ts` | 0 | 63 pass, 0 fail |
| 6 | `node scripts/demo-data.ts` in the copy | 0 | writes `web/src/data/demo-data.json` (57, 766, 10, 33 events) |
| 7 | `node src/cli.ts fixtures verify` in the copy | 1 | 0 ok, 18 missing, 0 mismatched: the OpenZeppelin vector files are not downloaded, as stated above |

Installed versions: `@stellar/stellar-sdk` 17.4.0 and `typescript` 7.0.2 in both; `@types/node` 26.6.6 in the source, 24.19.2 here.

Differences not listed above:

- `docs/confidential-viewer/BUILD-PLAN.md` line 3: "agent-sessions" became "work sessions". This is neither a local path nor a dead reference, so it does not fit the criterion "four small doc edits remove a local folder path and dead file references". The other edits (`PROVENANCE.md`, `README.md` two lines, `SOURCES.md`) do fit.
- `package.json`: `packageManager` removed (the kit root has the same value) and `typescript` pinned to `7.0.2`.
- `tsconfig.json` now extends `../../tsconfig.base.json`; the compiler options are the same.
- The source `.gitignore` was not copied. The kit's covers its patterns except `*.vk`.
- One internal notes file of the viewer is kept out of commits by the local exclude list; the removed `README.md` references to it are therefore right for the committed tree.
- `docs/zk-diff-harness/SOURCES.md` has one local path removed in this tree. It is not part of this ticket's scope.

Left stale (unchanged from the source, not wrong behaviour):

- `src/cli.ts` usage text still says `fixtures/oz-primitive-vectors/MANIFEST.json`.
- `scripts/demo-data.ts` still writes `provenanceFile: fixtures/testnet/<label>.provenance.json` and `generatedBy ... fixtures/testnet/*` into its output; those paths do not exist in the kit.
- `README.md` and `MVP-PLAN.md` in the docs point to `docs/screenshots/`, which was not copied (`MIGRATION.md` says so).

Not checked: the web page (not moved), `scripts/check.sh` in the repo folder, the correctness of the viewer itself. No `/home/` path was found in the copied code, docs, fixtures or schemas.

## After the Verifier's review (Lead, 2026-12-27)
Fixed: old paths in the `cvw` help text and in `demo-data.ts` output, two notes pointing to screenshots that were not copied, the `MIGRATION.md` wording, and the missing `*.vk` ignore rule. The other differences the Verifier lists are intended and stay as described there, including the reworded line in `BUILD-PLAN.md` and the local path removed from `docs/zk-diff-harness/SOURCES.md`.

## Full check on a clean checkout (Lead, 2026-12-28 00:04 to 00:10 UTC)
`scripts/check.sh` exit 0 on HEAD `4bdb759` plus exactly the files to commit: TypeScript 91 pass, Rust 381 pass (7 ignored), browser build 6 pass. The JavaScript packages were copied from the working folder (they match the lockfile); a fresh `pnpm install` was not tested.
