# confidential-viewer

> Written for the separate project on 2026-11-08. Its web app and screenshots are not in this kit. The command line tool is now in `packages/viewer`, its fixtures in `fixtures/confidential-viewer`.

**DEMO-ONLY. TESTNET-ONLY. Unaudited. Not a privacy product.** Gate **G-ZK**: on-chain proofs for OpenZeppelin's `stellar-confidential` token are **not zero-knowledge** until a ZK verifier is merged upstream and audited (OZ audit finding CR-03). Amounts are encrypted from the public, not private, and proofs already published stay exposed. Every output of this tool carries that notice.

Status: **testnet MVP (2026-11-08): decode, replay without a key, books export, public-amount disclosure, web demo. Decryption with a viewing key is NOT built (CV-005 blocked; see below).** A holder-side, **local-first** tool for OZ `stellar-confidential` (v0.8.0, testnet only):

1. decode the token's events from RPC, an archive or a file;
2. reconstruct **your own** balance timeline with **your own viewing key**; amounts it cannot derive are shown as **"unknown amount"**, never guessed;
3. export books: `books.csv`, `events.csv` and `journal.csv` in the **activity-ledger** formats (`../activity-ledger` is read-only here), plus `unknown.csv` and a manifest;
4. build a **selective-disclosure package**: a self-contained, verifiable statement for an accountant or auditor, scoped by period and counterparty, using OZ's D-recipient / D-sender disclosure proofs plus public on-chain facts.

No key leaves the machine. No hosted service, no auditor keys, no hosted decrypted data (gate G-LEGAL). No hand-written cryptography (G-CRYPTO): curve and hash arithmetic sits behind a `CryptoBackend` port and is delegated to a pinned upstream library after it passes OZ's 18 published primitive vectors.

## Data model
`RawChainEvent` -> **EventLog** (ordered, de-duplicated, with coverage and gaps) -> **BalanceTimeline** (`known | unknown(reason)` amounts, consistency vs the on-chain commitments) -> **BooksExport** (CSV + manifest) and **DisclosurePackage** (statements + bundles + scope + integrity + mandatory limitations). Types in `src/model`, schemas in `schemas/`, normative rules in `SPEC.md`.

## Dependency decision (D1)
Depend on `brozorec/stellar-confidential-token-sdk` (MIT, v0.3.0, commit `aad1706...`), pinned by commit, behind the port; not vendored; **no third-party code is copied at scaffold stage**. Its 18 test vectors are byte-identical to OZ v0.8.0's. `aguilar1x/stellar-confidential-token-sdk` (Apache-2.0) is **not** usable as the backend: it is stale against v0.8.0 (4 vector values differ, 1 file absent upstream, 2 upstream files missing) although it remains a useful read-only reference for the indexer C1-C4 behaviour. Evidence, fallback (vendor with attribution) and install-probe result: `PROVENANCE.md`, `PRIOR-ART.md`, ticket CV-005.

## Status (2026-11-08, checked in the original project)

| Capability | Ticket | Status | Evidence |
|---|---|---|---|
| Strict event decoder (v0.8.0 map layout) | CV-004 | Working | 866/866 balance events in 4 real testnet captures decode; `pnpm run fixtures:check`; `docs/event-layout.md` |
| Read-only RPC source (paging, retries, retention-gap report) | CV-006 | Working | fake-fetch tests; used for the captures; live `cvw sync` reproduced 15/15 events |
| Testnet captures with provenance | CV-004 | Working | `fixtures/testnet/` (4 third-party tokens, whole history from deployment) |
| Replay: public, derived and unknown amounts, missing history, warnings | CV-010, CV-013 | Working without a key | `test/replay.test.ts` on real captures |
| Replay key path (openings, checkpoints, consistency check) | CV-010, CV-014 | Logic tested on a TEST-ONLY toy backend only | scenario corpus; no real decryption anywhere |
| Books export (books, events, journal, unknown CSV + manifest) | CV-020, CV-021 | Working | `test/books-disclosure.test.ts`, CLI `export` |
| Disclosure package: public statements, seal, scope, verify against chain data | CV-031, CV-032 (partial) | Working | tamper and re-seal detected; CLI `disclose build/verify` |
| CLI `sync decode timeline export disclose build/verify` | CV-001 (partial) | Working | `test/banner-cli.test.ts` end to end |
| Web demo (`web/`) | n/a | Not in this kit. In the original project: working, builds offline; no horizontal scroll at 375/360/320 px, dark and light | `pnpm demo:data && pnpm --dir web build`; not moved into this kit yet |
| Crypto backend (pinned brozorec SDK) + 18-vector conformance | CV-005 | **Blocked**: running the SDK (install/import) was not permitted on the build machine | vectors cached and hash-checked (`cvw fixtures verify`); `loadOzSdkBackend` throws |
| Decrypt with the holder's viewing key | CV-005 | **Not built** | CLI refuses a key with `E_BACKEND_NONCONFORMANT`; web shows NOT YET AVAILABLE |
| Transfer disclosure proofs (D-recipient/D-sender), request keygen | CV-030..034 | **Not built** (needs CV-005) | verifier fails closed on any zk statement |
| Own testnet token with known ground truth | CV-015 | **Blocked**: OZ contract build not permitted on the build machine | third-party captures used instead |
| Archive/indexer, lake, `keys derive-vk` | CV-007, CV-008, CV-011 | Not built (out of MVP) | stubs throw with ticket ids |

Demo: `DEMO.md`. Brief: `PITCH.md`. Later-phase hosting/publishing: `DEPLOY.md`. Plan and what changed: `MVP-PLAN.md`.

## Layout
```
src/{cli,banner,errors,config,canonical,units,net}.ts
src/model/        EventLog, BalanceTimeline, Books rows, DisclosurePackage types
src/sources/      EventSource, planSeam, rpc, indexer (OZ indexer.md C1-C4), file, lake
src/decode/       specs.ts (event wire table from the Rust structs), decode.ts
src/keys/         ViewKey (redacted), file mode check, argv refusal
src/crypto/       port.ts (CryptoBackend), oz-sdk.ts (adapter), conformance.ts
src/replay/       structure.ts (order, dedupe, attribution, checkpoint/T0), replay.ts
src/books/        csv.ts, journal.ts, export.ts
src/disclosure/   package.ts (seal, integrity, scope, limitations)
schemas/          cvw-event-log, cvw-balance-timeline, cvw-books-manifest, cvw-disclosure-package
fixtures/         oz-primitive-vectors/MANIFEST.json (reference, not copies); testnet/ (4 real captures + provenance)
scripts/          verify-oz-vectors.ts, capture-testnet-events.ts (read-only capture), demo-data.ts, build-oz-vector-manifest.ts (stub, CV-005)
web/              Vite + React demo (runs src/replay, src/books, src/disclosure in the browser)
docs/             event-layout.md
README SPEC ARCHITECTURE TASKS TESTING RISKS PRIOR-ART SOURCES PROVENANCE
```

## Commands
```bash
pnpm install
pnpm run check                                   # tsc --noEmit + node --test
pnpm run fixtures:check                          # strict decode of every testnet capture
node src/cli.ts banner                           # the G-ZK notice
node src/cli.ts fixtures verify                  # cached OZ primitive vectors vs fixtures/oz-primitive-vectors/MANIFEST.json
node src/cli.ts sync --contract C.. --out log.json [--from LEDGER]       # read-only testnet RPC
node src/cli.ts decode --log log.json
node src/cli.ts timeline --log log.json --account G..|C.. --symbol XLM --out tl.json [--history-from LEDGER]
node src/cli.ts export --timeline tl.json --out books/ [--price-csv prices.csv]
node src/cli.ts disclose build --timeline tl.json --out pkg.json
node src/cli.ts disclose verify --package pkg.json --log log.json | --rpc URL
node scripts/capture-testnet-events.ts --contract C.. --label token-xxxx   # read-only capture with provenance
pnpm demo:data && pnpm --dir web install && pnpm --dir web build          # web demo -> web/dist
```
Pins: Node >=22.18 (24.x here), pnpm 10.22.0, TypeScript ^7.0.2, `@stellar/stellar-sdk` ^17.3 (17.4.0 resolved), `@noble/hashes` 1.8.0 (SHA-256, shared by CLI and browser). Web: Vite 8.3.6, React 19.3.1, Tailwind 4.3.5 (kit design tokens copied into `web/src/styles/kit`, components into `web/src/ui/kit`).

## Verified on 2026-11-08 (Fedora 43, Node 24.18.0, pnpm 10.22.0)
- `pnpm run check`: typecheck OK, all tests pass (63). `pnpm run fixtures:check`: 4 captures decode. `pnpm --dir web build`: OK.
- Live: `cvw sync` against `https://soroban-testnet.stellar.org` for `CCEBMJKQ…` returned 15 events (same as the capture).
- **Not run:** any decryption, any proof, any testnet write. This project has deployed nothing.

## Where to start
`TASKS.md`. CV-001..CV-005 can start immediately; CV-004 (real event layout + first testnet capture) and CV-005 (backend + conformance) are spikes with decision rules.
