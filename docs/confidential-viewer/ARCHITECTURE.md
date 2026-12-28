# confidential-viewer: ARCHITECTURE

## 1. Module layout (`src/`)

```
cli.ts                      cvw entry; banner first; exit codes
banner.ts  errors.ts  config.ts  canonical.ts  units.ts  net.ts
model/                      EventLog, BalanceTimeline, BooksExport rows, DisclosurePackage (types only)
sources/
  source.ts                 EventSource interface, planSeam (RPC/archive hybrid plan)       [implemented]
  rpc.ts                    Soroban RPC (getHealth real; getEvents CV-006)
  indexer.ts                OZ indexer.md C1-C4 client (CV-008); hasTotalOrder                [partly]
  file.ts                   offline EventLog reader + structural checks                     [implemented]
  lake.ts                   Galexie lake (spike CV-007)
decode/
  specs.ts                  machine-readable event wire table (topics/data)                 [implemented]
  decode.ts                 RawChainEvent -> ConfidentialEvent (CV-004)
keys/viewkey.ts             ViewKey (redacted), key file mode check, argv refusal            [implemented]
crypto/
  port.ts                   CryptoBackend interface (the ONLY crypto seam)                   [implemented]
  oz-sdk.ts                 adapter over brozorec/stellar-confidential-token-sdk (CV-005)
  conformance.ts            manifest + cached-vector hash check [implemented]; runConformance (CV-005)
replay/
  structure.ts              order, dedupe, attribution, checkpoint/T0 finding                [implemented]
  replay.ts                 EventLog -> BalanceTimeline (CV-010)
books/
  csv.ts                    CSV writers, banner row, headers identical to activity-ledger    [implemented]
  journal.ts                fmtUsdMicro, valueMicro, pair [implemented]; journalRows (CV-021)
  export.ts                 directory export + manifest (CV-020)
disclosure/package.ts       seal, verifyIntegrity, checkScope, mandatory limitations [implemented]; build/verify (CV-031/032)
```
Dependencies: only `@stellar/stellar-sdk` (XDR, strkey) at scaffold time. The crypto backend dependency is added by CV-005.

## 2. Data flow and trust boundaries

```
 (untrusted, public)                         (trust boundary: the holder's machine)
 RPC / archive / file  ----events---->  decode -> replay ----> BalanceTimeline ----> exports
                                            ^        |                                  |
                                       ViewKey (file/stdin only)                        v
                                            |        v                         DisclosurePackage -> out-of-band to recipient
                                       CryptoBackend (upstream library)
```
Nothing inside the boundary is sent out except what the holder explicitly exports. The archive is trusted for availability only; replay ends with a check against on-chain commitments, so a lying or incomplete archive produces a detectable mismatch, not a wrong balance that verifies [P: OZ indexer.md "Integrity fails closed"].

## 3. Decisions

**D1. Crypto by dependency behind a port.** See SPEC 7 and `PROVENANCE.md`. The viewer's own code never touches curve points or Poseidon2. This is the G-CRYPTO position: prototype code that uses audited primitives, vectors from an independent implementation (OZ's Noir library), and no hand-written cryptography.

**D2. Viewing key only.** The tool is designed to run on `vk`, which decrypts but cannot spend. The one command that needs the spending root (`keys derive-vk`) is separate and optional. This limits the blast radius of a leaked file and keeps the tool on the right side of G-LEGAL (no custody, no spending authority).

**D3. Unknown is a first-class value.** `Amount = known | unknown(reason)` flows through replay, books, packages. Printing "0" or an estimate for something not derivable would be an accounting error; the type system makes it hard.

**D4. Local-first, no service.** Files in, files out. Network only for read-only chain data. No daemon, no telemetry, no hosted component (G-LEGAL).

**D5. TypeScript, no build step.** Node 24 type stripping (`erasableSyntaxOnly`), `node --test`, same tsconfig as `activity-ledger`. Replay is bounded by the backend's scalar multiplications, not by XDR decoding (XDR for a single token's events is small compared to the 4-8 s/ledger the activity ledger measured for full `LedgerCloseMeta`, which is not used here) [I]; if profiling says otherwise CV-043 opens a Rust option (ADR-0004 allows it).

**D6. Same-shape exports as activity-ledger.** `events.csv` and `journal.csv` use activity-ledger's headers and formatting so the books can be merged by an accountant today and imported by the engine later (CV-022, CV-042). The viewer does not do lots or gains.

**D7. Disclosure follows OZ's protocol, not a bespoke scheme.** Per-event D-recipient/D-sender proofs bound to a recipient key and nonce, verified by the recipient against the public log. The package is the container plus scope plus integrity plus honest limitations. We do not invent a proof system.

**D8. Fail closed on conformance.** A backend that fails any OZ vector is refused; a package missing the banner or a limitation does not verify; a non-testnet network is rejected.

**D9. Event wire spec is data.** `decode/specs.ts` is the single table the decoder, tests and drift watch (CV-045) use.

## 4. Extension points
- New source: implement `EventSource` (a lake, another archive).
- New backend: implement `CryptoBackend`; it must pass `runConformance`.
- New export: add a writer through the central output helper (CV-002) so the banner cannot be forgotten.
- New event: add to `EVENT_NAMES`, `EVENT_SPECS`, the decoder, replay and the schemas together; the tests that cover each list will fail until all are updated.

## 5. Not here
No UI; no hosted anything; no signing; no mainnet; no auditor role; no lots/gains (activity-ledger).
