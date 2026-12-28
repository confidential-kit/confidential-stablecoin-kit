# confidential-viewer: TESTING

## Commands
`pnpm install` (once), `pnpm run typecheck`, `pnpm test` (`node --test test/*.test.ts`, no build step), `pnpm run check` (both), `node src/cli.ts fixtures verify`, `node scripts/verify-oz-vectors.ts --download` (network, read-only).

## Layers
| Layer | Where | Needs | At scaffold |
|---|---|---|---|
| Unit | `test/*.test.ts` | nothing | 40 tests: banner + CLI, canonical JSON, units, replay structure (order, dedupe, attribution, checkpoint/T0), CSV + journal arithmetic, package integrity and scope, seam planning, spec table, key redaction, vector manifest, schema drift guard, stub tickets |
| Fixture-backed | `fixtures/**` | captured files | OZ vector manifest only (18 files referenced, not copied) |
| Replay scenarios with a fake backend | CV-014 | nothing | planned |
| Real-crypto replay | CV-005, CV-015 | backend dependency, throwaway testnet account | planned |
| Live read-only | `--live` tests | testnet RPC | planned, skipped by default |

## Fixtures
- Captured by script, with a sibling `*.provenance.json` (source URL/RPC, ledger range, `getHealth.oldestLedger`, tool version, date, SHA-256 of each file). Mainnet is not used. No keys. Throwaway testnet keys are generated at runtime and never committed unless the user decides otherwise (CV-015).
- **OZ primitive vectors are referenced, not copied.** `fixtures/oz-primitive-vectors/MANIFEST.json` pins 18 upstream files by name, size and SHA-256 at commit `ddc327eb...`; `scripts/verify-oz-vectors.ts --download` caches them in `.cache/oz-vectors/` (git-ignored) and checks the hashes (18/18 on 2026-10-31). The discovery notes and the brief say "17": that is aguilar1x's snapshot; v0.8.0 has 18 (see the manifest's `count_note`).
- Testnet event fixtures age out of RPC after about 7 days: capture and commit them immediately (`scripts/capture-testnet-events.ts`, CV-004).
- Capture procedure: set `RPC`, run the capture script, review the provenance file, run `pnpm test`.

## Test conventions
- No network in default tests. Fakes for `fetch`.
- The fake `CryptoBackend` used for replay logic is arithmetic on toy numbers and is labelled NOT cryptography; it cannot be selected at runtime.
- Property tests use a seeded generator, print the seed on failure.
- Every new exporter/renderer gets a banner test (CV-002).
- Secrets: tests assert that known secret values never appear in any produced file, log line or error text.
- Golden files are updated deliberately and reviewed.

## What the tests do not establish
That the upstream SDK is correct (it is unaudited); that replay matches a real wallet on mainnet (testnet only); that a disclosure package is legally sufficient for anything; that balances are private (they are not, G-ZK).
