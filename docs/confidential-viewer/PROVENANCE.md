# confidential-viewer: PROVENANCE (THIRD_PARTY-style)

No third-party code is copied into this project (G-LICENCE, ADR-0001). This file records dependencies, references and probes so the programme-level `docs/THIRD_PARTY.md` and `NOTICE` can be updated by their owner before any copying. Dates 2026-10-31.

## Runtime and dev dependencies (npm)
| Package | Version | Licence | Use |
|---|---|---|---|
| `@stellar/stellar-sdk` | 17.4.0 | Apache-2.0 [U: not re-read] | XDR/strkey helpers in the decoder (CV-004) |
| `typescript` | 7.0.2 | Apache-2.0 [U] | typecheck |
| `@types/node` | 24.19.2 | MIT [U] | types |

## Planned dependency (decision D1, ticket CV-005; NOT installed)
| Component | Source @ commit | Licence | Why this one | Evidence |
|---|---|---|---|---|
| `stellar-confidential-token-sdk` (crypto core, state, disclosure) | `https://github.com/brozorec/stellar-confidential-token-sdk` @ `aad17069714713bcb36fa376d0f2a87743e8e2a7` (v0.3.0, pushed 2026-10-24) | MIT [P: GitHub licence API] | Maintained by an OZ engineer; **its 18 `test/fixtures/*.json` are byte-identical (git blob SHA) to OZ v0.8.0's `circuits/lib/testdata/*.json`**; implements holder replay with on-chain check, D-recipient/D-sender; "not audited" | Trees compared with `gh api` on 2026-10-31 |

Install probe [P: tool output, cause not diagnosed]: `pnpm add github:brozorec/stellar-confidential-token-sdk#aad1706...` in a scratch directory ran 4m40s at about 20 KiB/s (npm registry) and ended `Failed`; the package has `prepare: tsc` and dependencies `@aztec/bb.js 0.87.0`, `@noir-lang/noir_js 1.0.0-beta.11`, `@stellar/stellar-sdk ^14.2.0`, `@noble/*`, `@zkpassport/poseidon2`. Retry on a faster link in CV-005. The package is not published on npm (only aguilar1x's is, as `stellar-confidential-token-sdk` 0.1.0-0.1.9).

## Rejected as crypto backend (reference only)
| Component | Source @ commit | Licence | Reason |
|---|---|---|---|
| `aguilar1x/stellar-confidential-token-sdk` | @ `45178c4fd96d37729f6d68063e587b1673d22b4d` (npm 0.1.9) | Apache-2.0 (LICENSE and NOTICE) | Stale vs v0.8.0: 4 vector values differ, 1 file absent upstream, 2 upstream files missing, no spender circuits (PRIOR-ART). Its `apps/indexer` (INDEXER.md C1-C4 with a tamper check) is a read-only behavioural reference for CV-008; if any of its code is ever reused: Apache-2.0 attribution in `NOTICE`, `THIRD_PARTY.md`, and a change notice |

## References (read, not copied)
| What | Source | Licence | Used for |
|---|---|---|---|
| OZ primitive vectors (18 JSON files) | `OpenZeppelin/stellar-contracts@ddc327eb92d63709436da3a8455f641c2d5476c5` `packages/confidential/circuits/lib/testdata/` | MIT | `fixtures/oz-primitive-vectors/MANIFEST.json` stores names, sizes and SHA-256 only; files are downloaded to the git-ignored `.cache/` by `scripts/verify-oz-vectors.ts` |
| Event structs, wallet-state, indexer, disclosure specs | same commit | MIT | Facts and algorithm descriptions in SPEC.md (own words) |
| activity-ledger export formats | the separate `activity-ledger` project (`docs/EXPORTS.md`, `src/export/reports.ts`, `csv.ts`, `src/ledger/money.ts`, `src/pricing`) | (programme repo) | CSV header strings, escaping rule, `fmtUnits` behaviour, manual price CSV shape. `src/units.ts` and `src/books/csv.ts` are independent implementations of the same documented behaviour |

## Pattern credit
`planSeam`, the archived-record fields and the C1-C4 vocabulary come from OZ `docs/indexer.md` (MIT) as specification text; no code.

## 2026-11-08 MVP run [P]

- `.tools/sdk-brozorec` is a git clone of `brozorec/stellar-confidential-token-sdk` at `aad1706`, and `.tools/oz-stellar-contracts` is a clone of OZ `stellar-contracts` at `ddc327e` (v0.8.0). Both are git-ignored and read only as references. The decoder's wire format came from the captured bytes, cross-read against the SDK's `src/chain/events.ts`. No code was copied.
- Running the SDK (install with scripts, or `pnpm add` as a git dependency) and building the OZ contracts were not permitted on the build machine. A lockfile install with `--ignore-scripts` ran, but its tarball downloads timed out. CV-005 stays open, and `loadOzSdkBackend` throws.
- New runtime dependency: `@noble/hashes` 1.8.0 (MIT), used for SHA-256 in `src/canonical.ts` so the CLI and the browser compute identical digests. It replaces `node:crypto`. This is a library call, not hand-written cryptography (G-CRYPTO).
- Testnet captures: see `fixtures/testnet/README.md` and each `*.provenance.json`.
