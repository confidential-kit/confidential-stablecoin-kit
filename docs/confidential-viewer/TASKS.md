# confidential-viewer: TASKS

> Written for the separate project on 2026-11-08. Its web app and screenshots are not in this kit. The command line tool is now in `packages/viewer`, its fixtures in `fixtures/confidential-viewer`.

Pick the lowest-numbered `TODO` whose dependencies are `DONE`; set `IN-PROGRESS (date)`; finish with `DONE (date) note`. Definition of done: `pnpm run check` (typecheck + `node --test`) green plus the ticket's own command. Sizes `[E]`: S about half a day, M about one day, L one to two days; they are estimates, not measurements. All tickets were `TODO` at scaffold time (2026-10-31); statuses updated 2026-11-08 (MVP run).

Gates: **G-ZK** (banner everywhere; never claim privacy), **G-CRYPTO** (no hand-written crypto; conformance vectors), **G-LEGAL** (local-first; no hosted keys/decrypted data; no auditor keys), **G-LICENCE** (no copied code without NOTICE/THIRD_PARTY rows), **G-SECRETS**, **G-OUTREACH** (draft only). Testnet only (G-VALUE). Tickets that need a real key use **throwaway testnet keys generated at runtime** and never commit them.

## Cross-project requests
1. **activity-ledger** (owner of that repo; do not edit it from here): (a) add the confidential token contract address to its `ownAddresses`-style policy so a wrap (`deposit` from the holder to themselves) is not booked as a disposal; (b) optionally accept `events.csv` produced by this tool as an import for the lot engine; (c) add an `oz-confidential` protocol label. Detail in CV-042.
2. **Programme docs** (`docs/THIRD_PARTY.md`, `NOTICE`): rows for the git dependency on `brozorec/stellar-confidential-token-sdk` (MIT) once CV-005 lands; see `PROVENANCE.md`.

---

## M0: foundations (CV-001..CV-005 can start now)

### CV-001 CLI skeleton, options, exit codes
- Deps: none. Size S. Files: `src/cli.ts`, `test/banner-cli.test.ts`, new `test/cli-args.test.ts`.
- Scaffold gives: `banner`, `fixtures verify`, banner-first behaviour, key-in-argv refusal, exit codes 0/1/2/3.
- Do: real option parsing (`parseArgs`) and validation for `sync|decode|timeline|export|keys|disclose` (still delegating to NotImplemented), `--help` per command, `--strict`, `--offline`, `--out` overwrite protection.
- Acceptance: every documented option parses; unknown option -> exit 2 with usage; no command prints before the banner.
- Test: `pnpm test`. Status: PARTIAL (2026-11-08): sync, decode, timeline, export, disclose build/verify parse options with parseArgs (strict; unknown option -> exit 2) and --force overwrite protection; keys/request-keygen exit 3. Not done: per-command --help, --strict, --offline.

### CV-002 Banner conformance across all renderers
- Deps: none. Size S. Files: `src/banner.ts`, `src/books/csv.ts`, new `src/render/markdown.ts`, tests.
- Do: golden tests that every writer (JSON docs, CSV default, CSV `--csv-no-banner` + sidecar, Markdown statement, package) carries the banner; a test that fails if a new exporter is added without it (central `writeOutputFile` helper).
- Acceptance: `rg -L "G-ZK" out/*` over a generated export dir returns nothing; sidecar mode writes `BANNER.txt` + manifest.
- Test: `pnpm test`. Status: PARTIAL (2026-11-08): every CSV, BANNER.txt, manifest, timeline JSON and package carries the banner (tests in books-disclosure and banner-cli). Not done: Markdown renderer, central writeOutputFile guard.

### CV-003 Schema validation
- Deps: none. Size S. Files: `package.json`, `schemas/*`, `test/schemas.test.ts`, `fixtures/examples/*.json`.
- Do: add a JSON-Schema 2020-12 validator (`ajv` 8 `ajv/dist/2020`; note: `pnpm add -D ajv` timed out on the scaffold author's link, retry or choose another validator) and validate example documents of every shape (EventLog, BalanceTimeline, BooksManifest, DisclosurePackage) plus negative examples (extra property, missing banner, non-testnet).
- Acceptance: valid examples pass, each negative example fails with the expected keyword.
- Test: `pnpm test`. Status: TODO.

### CV-004 Spike + decoder: real event layout, first testnet capture
- Deps: none. Size L. Files: `src/decode/decode.ts`, `src/decode/specs.ts`, `scripts/capture-testnet-events.ts`, `fixtures/testnet/*`, `docs/event-layout.md`.
- Question [U]: are the `#[contractevent]` data payloads ScMaps keyed by field name or vectors? What does RPC `getEvents` give for tx application order? Decision rule: decode a real event and trust the bytes over this document; update `specs.ts` and SPEC 4.1 if different.
- Do: pick a testnet confidential token that has events inside the current RPC window (testnet window about 7 days; aguilar1x's demo token already had none on 2026-10-31, so it may need CV-016 to produce events), capture raw events (read-only RPC) into an EventLog fixture with provenance (`RPC URL`, ledger range, `getHealth.oldestLedger`, date); implement `decodeEvent` with `@stellar/stellar-sdk` (`xdr.ScVal.fromXDR`, `scValToNative`), total behaviour per SPEC 4.2.
- Acceptance: every captured event decodes; unknown symbols are `skipped`; round-trip `decode -> specs` field count matches; fixtures have provenance and no key material.
- Test: `pnpm test` (fixture-backed) and `node scripts/capture-testnet-events.ts --check`. Status: DONE (2026-11-08) data is an ScMap keyed by field name; 866/866 balance events in 4 real testnet captures decode strictly; docs/event-layout.md; `node scripts/capture-testnet-events.ts --check`.

### CV-005 Spike + adapter: crypto backend and conformance vectors
- Deps: none. Size L. Files: `package.json`, `src/crypto/oz-sdk.ts`, `src/crypto/conformance.ts`, `scripts/build-oz-vector-manifest.ts`, `PROVENANCE.md`, `docs/backend-decision.md`.
- Question: can `brozorec/stellar-confidential-token-sdk@aad17069714713bcb36fa376d0f2a87743e8e2a7` be a pinned dependency (git, `prepare: tsc`) without dragging in the proving stack the viewer does not need? It pulls `@aztec/bb.js 0.87.0`, `@noir-lang/noir_js 1.0.0-beta.11`, `@stellar/stellar-sdk ^14.2.0`, and builds on install. The scaffold author's `pnpm add github:...#aad1706` ran 4m40s at about 20 KiB/s and ended in `Failed` [P: tool output; cause not diagnosed], so retry on a decent link first.
- Decision rule: (1) if it installs and exposes the primitives needed by the port (key-agnostic: ECDH-derived opening, checkpoint opening, commit, matches) -> adapter + dependency pinned by commit; (2) if it installs but is too heavy -> deep-import only the `crypto/` and `state/` modules or vendor those files with attribution (programme-doc request for NOTICE/THIRD_PARTY first, G-LICENCE); (3) if nothing works -> stop and ask the user. Do NOT write Grumpkin/Poseidon2 code here.
- Do: implement `loadOzSdkBackend()`; implement `runConformance()` over the 18 vectors (inputs documented in the upstream `testdata/README.md`: `sk=0xdead, addr_f=0xbeef, ...`); regenerate the manifest with the script; keep `E_BACKEND_NONCONFORMANT` fail-closed.
- Acceptance: `node scripts/verify-oz-vectors.ts --download` 18/18 (already true); `runConformance` passes 18/18 for the chosen backend; decision written with evidence; a test proves the viewer refuses a backend that fails one vector.
- Test: `pnpm test && node src/cli.ts fixtures verify`. Status: BLOCKED(permission: executing the pinned SDK was refused in the 2026-11-08 session; `pnpm add github:brozorec/...#aad1706` and `pnpm install` in the clone were both denied as third-party code execution). Vectors cached and hash-checked. Needs the user to approve running the SDK.

## M1: sources and replay, end to end

### CV-006 RPC event source
- Deps: CV-004. Size M. Files: `src/sources/rpc.ts`, tests with a fake `fetch`.
- Do: `getEvents` pagination by cursor, topic/contract filters, `getHealth` window check, exponential backoff, `startLedger` below `oldestLedger` -> `E_RETENTION_GAP` with the gap recorded, never a silent truncation; confirm whether the event id carries the tx application order [U].
- Acceptance: fake-server tests for pagination, gap, 429/5xx retry, malformed JSON; live read against `https://soroban-testnet.stellar.org` returns events for a known active contract (`--live` test, skipped by default).
- Test: `pnpm test`. Status: DONE (2026-11-08) cursor paging through empty pages, retention margin + gap report, retries on network/429/5xx/malformed JSON, RPC errors surfaced; transactionIndex gives tx application order [P]. Used live for the captures and `cvw sync`.

### CV-007 Spike: public testnet ledger lake / long-term history
- Deps: none. Size M. Files: `docs/lake-testnet.md`.
- Question [U]: is there a public Galexie lake (or other bulk archive) for **testnet**, what is its layout, and can it supply the same events beyond the RPC window? Mainnet lake: `s3://aws-public-blockchain/v1.1/stellar/ledgers/pubnet/` [P: activity-ledger SPEC]. Decision rule: if a testnet bucket exists, specify a `LakeEventSource` reading it (pattern from activity-ledger `src/sources/lake.ts`, read-only reference, no code copying); if not, record that history older than the RPC window can only come from an indexer or captured files, and make the CLI say so.
- Acceptance: written answer with commands and URLs tried. Status: TODO.

### CV-008 Archive (indexer.md) client with seam and tamper checks
- Deps: CV-004. Size L. Files: `src/sources/indexer.ts`, `src/sources/hybrid.ts`, tests.
- Do: C1-C4 client; refuse rows without `tx_application_order` for ordered replay (or flag `W_ORDER`); `complete: false` or `ingested_through < seam` -> gap; multiple archives with cross-check (same event ids must carry identical XDR, otherwise `E_SOURCE_UNAVAILABLE` and a finding); re-verify archive history by the on-chain commitment check (integrity fails closed). Reference implementation to compare behaviour (read only): aguilar1x `apps/indexer`.
- Acceptance: tests with two fake archives, one lying about an event (detected), one with a gap (reported); hybrid plan matches `planSeam`.
- Test: `pnpm test`. Status: TODO.

### CV-009 On-chain commitments and token metadata
- Deps: CV-004. Size M. Files: `src/sources/chain.ts`, tests.
- Do: read `confidential_balance(account)` (spending/viewing public keys, `spendable_commitment`, `receiving_commitment`, `auditor_id`) and the underlying asset's `decimals`/`symbol` via read-only simulation or `getLedgerEntries`; no signing, no fee-bearing call.
- Acceptance: fake-RPC unit tests; live test against a known testnet contract (skipped by default). Status: TODO.

### CV-010 Replay (EventLog -> BalanceTimeline)
- Deps: CV-004, CV-005 (fake backend suffices to start), CV-009. Size L. Files: `src/replay/replay.ts`, `test/replay.test.ts`.
- Do: implement SPEC section 8 exactly, including unknown propagation, gap handling, consistency check, warnings; deterministic; never emit openings.
- Acceptance: all scenarios in CV-014 pass; the timeline of a no-key run lists public events and marks all confidential amounts `unknown(no_viewing_key)`; timeline JSON validates against the schema (CV-003).
- Test: `pnpm test`. Status: DONE (2026-11-08) for the no-key path on real data; key path implemented and tested only on the test-only toy backend (real backend: CV-005). Schema validation of the timeline still CV-003.

### CV-011 `keys derive-vk` (spike + command)
- Deps: CV-005. Size M. Files: `src/keys/derive.ts`, `docs/key-derivation.md`.
- Question: which upstream function derives `vk` from the Stellar signing key per `SDK key-derivation.md` (the chain is `msg = "openzeppelin/confidential-token/v1/sk" ... root = Ed25519-Sign(...)`; `sk` then `vk`) and can it run without exposing `sk` beyond the process? Decision rule: if it needs the Stellar secret key, accept it only from a file (0600) or stdin, print nothing secret, write `vk` to a 0600 file, and document that the holder must run it on a machine they control; if a hardware/wallet signer path exists in the SDK, document that instead and do not read S-keys at all.
- Acceptance: derives the same `vk` as the upstream test vector chain (`sk_derivation_chain.json`, reference only); test shows secrets never reach stdout/stderr. Status: TODO.

### CV-012 `sync` command and EventLog assembly
- Deps: CV-006, CV-008. Size M. Files: `src/cli.ts`, `src/sources/assemble.ts`.
- Do: combine sources per the seam plan, sort/de-duplicate, fill `coverage`, write `EventLog` with banner; `--strict` fails on gaps.
- Acceptance: golden EventLog from fake sources; digest stable across runs. Status: TODO.

### CV-013 Thin end-to-end without a key
- Deps: CV-004, CV-010. Size S. Files: tests, `fixtures/testnet/*`.
- Do: `decode -> timeline (no key) -> export` on the CV-004 fixture, proving the pipeline with stubs replaced by thin real code.
- Acceptance: books.csv lists public events with amounts and confidential events as `unknown amount`; banner present. Status: DONE (2026-11-08) decode -> timeline (no key) -> export on token-cceb (test/banner-cli.test.ts, test/replay.test.ts).

### CV-014 Replay scenario corpus with a fake backend
- Deps: CV-010. Size M. Files: `test/replay.scenarios.test.ts`, `test/helpers/fake-backend.ts`.
- Do: a test-only `CryptoBackend` with toy additive "commitments" (clearly marked NOT cryptography) to exercise replay logic: deposit, incoming transfer, merge, outgoing transfer (checkpoint diff), self-transfer, set/revoke spender, clawback, gap before checkpoint, order ambiguity, mismatch, range-check failure, spender-side activity.
- Acceptance: each scenario asserts amounts, unknown reasons, warnings and consistency flags. Status: DONE (2026-11-08) test/replay.test.ts: deposit/merge/incoming/outgoing/withdraw with consistency match, commitment mismatch, decrypt_failed taint, withdraw mismatch, set/revoke spender, spender activity, clawback, missing history. Not covered: same-ledger order ambiguity scenario.

### CV-015 Ground-truth scenario on testnet (throwaway keys)
- Deps: CV-005, CV-004. Size L. Files: `scripts/testnet-scenario.ts` (writes to testnet only), `fixtures/testnet/scenario-*.json`.
- Do: with **throwaway keys generated at runtime and funded by friendbot**, deploy or reuse a testnet confidential token (OZ example factory), register two accounts, deposit, transfer, merge, withdraw; record the true amounts (the script knows them) and capture the events within the window; commit only the EventLog, the ground truth amounts and the VK of the throwaway holder? **No: the viewing key of a throwaway testnet account may be committed as a test fixture only if the provenance states it is a throwaway with no value; default is to commit the ground truth and a test that skips without the key.** Decide with the user (G-SECRETS).
- Acceptance: replay with the key reproduces every known amount and passes the on-chain consistency check. Status: BLOCKED(permission: building the OZ v0.8.0 contracts was refused in the 2026-11-08 session; also still needs the user decision on committing a throwaway key). Interim: 4 third-party testnet tokens captured read-only (fixtures/testnet/).

## M2: books

### CV-020 Books export
- Deps: CV-010. Size M. Files: `src/books/export.ts`, `src/books/rows.ts`, tests.
- Do: books.csv, events.csv, unknown.csv, manifest.json, BANNER.txt per SPEC 9; SHA-256 per file; deterministic ordering.
- Acceptance: golden files for a synthetic timeline; manifest counts add up; unknown rows never produce amounts. Status: DONE (2026-11-08) src/books/rows.ts (pure, used by CLI and web) + export.ts; manifest with SHA-256 per file; amount_status adds `derived` (computed from public amounts only).

### CV-021 Journal export and manual price CSV
- Deps: CV-020. Size M. Files: `src/books/journal.ts`, `src/books/prices.ts`.
- Do: `journalRows` per SPEC 9.3; manual price provider with longest-prefix matching (same CSV shape as activity-ledger `asset,iso_prefix,usd_price`); integer micro-USD only.
- Acceptance: property test: for random known+priced timelines debits equal credits exactly; unknown/unpriced entries produce no lines and are counted. Status: DONE (2026-11-08) journalRows + manual price CSV (longest prefix); pairs balance (test). Property test over random timelines not written.

### CV-022 Format conformance against activity-ledger (read-only reference)
- Deps: CV-021. Size S. Files: `test/activity-ledger-format.test.ts`, `docs/activity-ledger-compat.md`.
- Do: compare our `events.csv`/`journal.csv` headers, escaping and USD rendering with activity-ledger's `src/export/reports.ts`, `csv.ts`, `money.ts` and `EXPORTS.md` (read-only); record any divergence; if the sibling repo is absent, the test is skipped with a message.
- Acceptance: identical headers and rendering on shared samples. Status: TODO.

### CV-023 Unknown-amount suggestions
- Deps: CV-020. Size S. Files: `src/books/unknown.ts`.
- Do: for each unknown entry compute a suggestion (for example "outgoing transfer, previous spendable unknown: provide an earlier history range", or "request a D-recipient disclosure from <counterparty>") and add a disclosure-request template line.
- Acceptance: golden `unknown.csv`. Status: TODO.

### CV-024 Accountant-readable statement (Markdown)
- Deps: CV-020, CV-002. Size S. Files: `src/render/markdown.ts`.
- Do: period statement with banner, a table of entries, totals computed only from known amounts, an explicit "excluded: N events with unknown amount" line, and the limitations list.
- Acceptance: golden Markdown; no sentence says "private" or "hidden" outside the banner. Status: TODO.

## M3: selective disclosure

### CV-030 Spike: disclosure requirements and circuits
- Deps: CV-005. Size L. Files: `docs/disclosure-spike.md`.
- Questions: which key does each disclosure need (viewing key only, or an ephemeral scalar derived from it; OZ wallet.md says disclosability must be determined by test); where do the D-recipient/D-sender circuits live (OZ v0.8.0 specifies them in `docs/selective-disclosure/*` but its `circuits/` has only the six core circuits; brozorec builds them in `circuits/disclosure/noir/` and aguilar1x in `circuits/disclose_*`); how is the VK pinned and verified; what does the recipient need from chain state. Decision rule: use the circuits and verifier of the chosen SDK, pin their VK hashes, and never write circuits here (G-CRYPTO). Record which statement kinds are possible for the holder (received transfers, sent transfers, spender transfers by the spender only).
- Acceptance: a table "event type x holder role -> available statement"; VK hashes recorded; open items listed. Status: TODO.

### CV-031 Build a package
- Deps: CV-030, CV-010, CV-033. Size L. Files: `src/disclosure/package.ts`, `src/disclosure/build.ts`.
- Do: `buildPackage`: select events by scope; `chain_public` statements for deposit/withdraw/clawback; `zk_disclosure` bundles through the backend for transfer/spender_transfer; compute claims; attach mandatory limitations; `seal`.
- Acceptance: package validates (schema, integrity, scope); no plaintext amount for `zk_disclosure`; no key/opening anywhere (test greps the serialised package for known secret values). Status: PARTIAL (2026-11-08) chain_public statements, claims, scope check, seal; request may be null for public-only packages (SPEC 11). zk_disclosure needs CV-005/CV-030.

### CV-032 Verify a package (recipient side)
- Deps: CV-031. Size L. Files: `src/disclosure/verify.ts`.
- Do: SPEC 11.6 in order; fails closed; prints only verified statements; chain access via CV-006/CV-009.
- Acceptance: tampering with any field, a swapped VK hash, an out-of-scope statement, a wrong recipient key, a replayed bundle for another request -> non-zero exit with `E_PROOF_INVALID`/`E_PACKAGE_INTEGRITY`. Status: PARTIAL (2026-11-08) integrity, banner/limitations, scope, chain_public re-check against the recipient's own EventLog or RPC read; tamper and re-sealed lies detected. zk statements fail closed (CV-005).

### CV-033 Recipient request and key generation
- Deps: CV-005. Size M. Files: `src/disclosure/request.ts`.
- Do: `disclose request-keygen`: recipient key `r_R` generated through the backend, written to a 0600 file only; `DisclosureRequest {pR, nu}` JSON with banner.
- Acceptance: the secret never appears on stdout; two runs give different keys and nonces; file mode is checked. Status: TODO.

### CV-034 Disclosure CLI, example packages, golden fixtures
- Deps: CV-031, CV-032, CV-033. Size M. Files: `src/cli.ts`, `fixtures/disclosure/*`.
- Acceptance: end-to-end script (build with a fixture holder, verify with the recipient) passes offline using fixtures. Status: TODO.

### CV-035 Spike: balance and aggregate statements
- Deps: CV-030. Size M. Files: `docs/balance-disclosure.md`.
- Question: D-balance and aggregate circuits are specified by OZ but not implemented in the SDK we depend on. Decision rule: do **not** implement circuits here; record the gap, put it in the package limitations ("no balance statement"), and write a draft question for upstream in `drafts/` (G-OUTREACH, never sent). Revisit when the SDK ships them.
- Acceptance: note + draft exist. Status: TODO.

## M4: hardening and upkeep

### CV-040 Threat model and no-egress tests
- Deps: CV-010. Size M. Files: `docs/THREAT-MODEL.md`, `test/no-egress.test.ts`.
- Do: written threat model (G-CRYPTO requirement for anything that might later hold value; here it covers key handling, outputs, supply chain of the SDK); tests that stub `fetch`/`net.connect` and assert offline commands make zero connections and that outputs contain no secret values.
- Acceptance: tests pass; model reviewed by the user. Status: TODO.

### CV-041 Key-handling review
- Deps: CV-011. Size S. Files: `docs/KEY-HANDLING.md`.
- Do: document and test: no keys in argv/env by default, file mode check, no keys in crash dumps where controllable, shell-history and swap caveats, JS bigint non-zeroisation.
- Acceptance: checklist in the doc with a test per item that can be tested. Status: TODO.

### CV-042 Activity-ledger integration request
- Deps: CV-022. Size S. Files: `docs/activity-ledger-integration.md`.
- Do: precise request text for the activity-ledger owner (`ownAddresses`, import of `events.csv`, label); show a before/after example; no edits to that repo.
- Acceptance: the doc exists; the user forwards it (G-OUTREACH). Status: TODO.

### CV-043 Performance
- Deps: CV-010. Size S. Files: `scripts/bench-replay.ts`.
- Do: 10k-event synthetic replay with the fake backend; report decode and replay time; note that real backend cost dominates and measure it with CV-005 (Pedersen openings are scalar multiplications).
- Acceptance: numbers recorded in `TESTING.md` tagged [E] or measured. Status: TODO.

### CV-044 Packaging and runtime checks
- Deps: CV-001. Size S. Files: `package.json`, `src/cli.ts`.
- Do: Node version check at start (`>=22.18`), `pnpm pack` smoke, `bin` entry works via `node src/cli.ts`.
- Acceptance: clear error on old Node. Status: TODO.

### CV-045 Upstream drift watch
- Deps: CV-004. Size S. Files: `scripts/diff-upstream-events.ts`.
- Do: compare `EVENT_SPECS` against the Rust event structs at a new OZ tag (read-only fetch); also record the conditions under which the G-ZK banner text may change (a ZK verifier merged, released, adopted by the token, audited: `docs/GATES.md`) so nobody edits it early.
- Acceptance: exits non-zero on a field change; documented in README. Status: TODO.

### CV-046 DEMO/TESTNET labelling check
- Deps: none. Size S. Files: `test/labels.test.ts`.
- Do: test that `package.json` description and README begin with the DEMO-ONLY/TESTNET-ONLY label and G-ZK statement (G-CRYPTO labelling rule).
- Acceptance: test fails if either is removed. Status: TODO.
