# confidential-viewer: SPEC (normative)

Status 2026-10-31. Tags: [P] primary source read or measured by the scaffold author on 2026-10-31; [S] secondary; [I] inference; [E] estimate; [U] unverified. Ticket ids are in `TASKS.md`. MUST/SHOULD per RFC 2119. Upstream pin: `OpenZeppelin/stellar-contracts` tag `v0.8.0` = commit `ddc327eb92d63709436da3a8455f641c2d5476c5` (crate `stellar-confidential`, testnet only).

## 1. Purpose and non-goals

**Purpose.** A holder-side, local-first tool for a person or company that holds a balance in an OZ confidential token on **testnet**: (1) decode the token's events from RPC, an archive or a file; (2) reconstruct the holder's own balance timeline using the holder's own viewing key, marking every amount it cannot derive as **"unknown amount"**; (3) export books (CSV, including the activity-ledger `events.csv` and `journal.csv` formats); (4) produce a **selective-disclosure package**: a self-contained, verifiable statement for an accountant or auditor, scoped by period and counterparty.

**Non-goals (hard):** no hosted service, no upload of keys or decrypted data (G-LEGAL: the hosted variant is closed pending counsel); no auditor-key handling, no auditor console; no spending, signing or sending of any transaction; no mainnet (G-VALUE); no UI; no new cryptography (G-CRYPTO: all curve/hash arithmetic lives behind `CryptoBackend`, implemented by an upstream library); no claim that balances are private (G-ZK).

## 2. Gate G-ZK banner (mandatory in every output)

Text: `src/banner.ts` (`GZK_BANNER_LINE`, `GZK_BANNER_LINES`). It states that on-chain proofs are not zero-knowledge until a ZK verifier is merged and audited (OZ audit finding CR-03), that amounts are encrypted from the public and not private, that this is testnet-only unaudited tooling, and that nothing is uploaded. Where it MUST appear:

| Output | Form |
|---|---|
| Every CLI invocation | `GZK_BANNER_LINES` on **stderr** first, before any other output (tested) |
| `banner` command | block on stdout as well |
| JSON documents (EventLog, BalanceTimeline, BooksManifest, DisclosurePackage, DisclosureRequest) | `banner` field, containing `G-ZK` (schema `pattern`) |
| CSV files | first line `# <GZK_BANNER_LINE>` (default). `--csv-no-banner` removes it for importers that cannot skip comments, and then `BANNER.txt` and `manifest.json` in the same directory are mandatory and the CLI prints the banner |
| Markdown / text statements | banner block at the top |
| DisclosurePackage | `banner` field AND as the first entry of `limitations` (verification fails if either is missing) |

The tool MUST NOT use the words "private", "hidden" or "zero-knowledge" about on-chain balances except inside the banner's negation. (OZ's off-chain disclosure proofs are ZK-mode proofs [P: SDK README] and may be called that, with the sentence "this does not make on-chain balances private".)

## 3. Pipeline

```
RPC getEvents / archive (indexer.md C1-C4) / file / (lake, CV-007)
        |  RawChainEvent[]  (verbatim XDR, ids, order keys)
        v
EventLog  (sorted, de-duplicated, coverage + gaps)                          schema cvw-event-log/1
        |  decode (specs.ts) + replay with ViewKey + CryptoBackend
        v
BalanceTimeline  (entries with Amount = known | unknown(reason); consistency vs chain)   cvw-balance-timeline/1
        |                                   \
        v                                    v
BooksExport (books.csv, events.csv,       DisclosurePackage (statements + bundles)      cvw-disclosure-package/1
 journal.csv, unknown.csv, manifest)         built against a recipient's DisclosureRequest
```
Types: `src/model/*.ts`. JSON Schemas (2020-12): `schemas/*.schema.json`. A unit test keeps each schema's `required` lists in sync with the TypeScript shapes; CV-003 adds full validation.

## 4. EventLog

### 4.1 Event wire specification [P: lib.rs and compliance/mod.rs at the pin]
topic[0] is the event-name Symbol (snake_case struct name). `#[topic]` fields follow, then the remaining fields are the data payload. `src/decode/specs.ts` is the machine-readable table; unit tests check it.

| name | topics after name | data fields (in order) |
|---|---|---|
| `register` | account | auditor_id u32 |
| `deposit` | from, to | amount i128 |
| `merge` | account | (none) |
| `withdraw` | from, to | amount i128, r_e_point 64B, sigma 32B, b_tilde 32B, b_tilde_aud_s, r_tilde_aud_s |
| `transfer` | from, to | r_e_point, v_tilde, sigma, b_tilde, v_tilde_aud_r, r_tilde_aud_r, v_tilde_aud_s, b_tilde_aud_s, r_tilde_aud_s |
| `spender_transfer` | spender, from, to | r_e_point, v_tilde, sigma_a_new, v_tilde_aud_r, r_tilde_aud_r, v_tilde_aud_s, a_tilde_aud_s, r_tilde_aud_s |
| `set_spender` | account, spender | live_until_ledger u32, r_e_point, sigma, b_tilde, v_tilde_aud_s, b_tilde_aud_s, r_tilde_aud_s, r_a_tilde_aud_s |
| `revoke_spender` | account, spender | a_tilde, allowance_salt |
| `clawback` (compliance ext.) | account | amount i128, destination Option<Address> |
| config/compliance: `underlying_asset_set`, `verifier_set`, `auditor_set`, `address_as_field_set`, `frozen`, `unfrozen`, `compliance_config_changed` | | archived, not used for balances |

[P 2026-11-08, CV-004] The data payload is an ScMap keyed by field name (the `#[contractevent]` default); `None` options are omitted from the map. Confirmed on 866 real testnet events; see `docs/event-layout.md`. Points are flat 64-byte `x||y`; `amount` is `i128`.

### 4.2 Decoding rules
1. Total: malformed XDR throws `E_DECODE`; a known config symbol is returned as `skipped: config_event`; an unknown symbol as `skipped: unknown_symbol` and raises warning `W_UNSUPPORTED_EVENT` in the timeline. Nothing is dropped silently.
2. Attribution of an event to an account uses the **topics only**, never the transaction source (indexer.md "Account attribution").
3. Auditor-channel fields (`*_aud_*`) are kept verbatim in `Ciphertexts.auditor` and never used.

### 4.3 Order, de-duplication, coverage
- Total order `(ledger, txApplicationOrder, eventIndex)` [P: indexer.md "Ordering"]. Sources that cannot supply `txApplicationOrder` (RPC `getEvents` gives tx index in the event id [U: confirm in CV-006]; some archive prototypes omit it) yield `null`; replay then flags ledgers where several transactions have unknown order (`W_ORDER`) and marks the amounts that depend on order `unknown(order_ambiguous)`.
- Duplicates by event id `(ledger, txHash, eventIndex)` are dropped (at-least-once ingestion; RPC/archive seam).
- `coverage.requested`, `served[]`, `gaps[]`, `complete`. `complete` is true only if every requested ledger was covered by a source vouching for it: RPC inside its retention window, or an archive response with `complete: true` (C3) whose `ingested_through` (C4) reaches the seam. A gap is **never** hidden: replay marks everything after a gap `unknown(missing_history)` until the next anchor the holder's opening can be rebuilt from (checkpoint), and the CLI exits with `E_INCOMPLETE_HISTORY` as a warning (exit 0) unless `--strict`.
- Retention fact [P: testnet `getHealth` 2026-10-31]: `ledgerRetentionWindow` 120,960 ledgers (about 7 days); `oldestLedger` 5,367,055 vs `latestLedger` 5,488,014. A public testnet token deployed in August already had **no** events left in the RPC window (checked: aguilar1x's demo contract `CBFOJTAL...`, `getEvents` from the oldest ledger returned 0 events). So history older than a week needs an archive (OZ indexer.md) or captured files.

## 5. Keys

- The tool needs only the per-deployment **viewing key** `vk = Poseidon2(domain, sk, contract)`: it can decrypt, it cannot spend [P: OZ keys-and-commitments, via notes]. The spending root is never required except by the one-off `keys derive-vk` command (CV-011), run by the holder on their own machine, which prints `vk` to a file the holder names (mode 0600) and never to a terminal log.
- Sources of `vk`: `--vk-file PATH` (refused unless mode is 0600-ish: no group/other bits on POSIX) or `--vk-stdin`. **Never argv** (`--vk`, `--viewing-key`, `--sk`, `--seed`, `S...` strkeys are rejected with `E_KEY_IN_ARGV` and the value is not echoed).
- `ViewKey` is an opaque class: `toString`, `toJSON` and `util.inspect` print `<redacted>`. The value is exposed only to the `CryptoBackend`.
- No key, opening `(v, r)`, blinding factor or ciphertext-derived secret may appear in any file the tool writes, in logs, or in error messages (schemas define no field that could hold one; a test enforces it). JS `bigint` values cannot be zeroised; the tool says so in `--help` and recommends running on a machine the holder controls.
- Remote proving or any network egress of witness material is not implemented and not allowed (OZ SDK spec: opt-in only; here: never).

## 6. Sources

| Source | Use | Notes |
|---|---|---|
| Soroban RPC `getEvents` (testnet default `https://soroban-testnet.stellar.org`, override `--rpc`) | recent tail | window about 7 days [P]; `startLedger` below `oldestLedger` is rejected by the node |
| Archive implementing OZ indexer.md (`--indexer URL`, repeatable) | older history | C1 checkpoint (optional), C2 ordered history, C3 `complete`, C4 ingested-through. Multiple independent archives are SHOULD (indexer.md). Row sets without `tx_application_order` do not give a total order and are flagged |
| File (`--log FILE`) | air-gapped / tests / captured fixtures | `assertEventLog` checks schema, testnet, banner |
| Galexie lake | bulk history | does a public **testnet** lake exist? [U] spike CV-007 |
| `getLedgerEntries` | `confidential_balance(account)` commitments for the consistency check | latest state only |

Hybrid read follows the indexer "seam": archive below RPC `oldestLedger`, RPC above, `planSeam` (tested) computes the plan and the gaps.

## 7. CryptoBackend and conformance

`src/crypto/port.ts`. Methods: `openIncoming(vk, {rE, vTilde, sigma})`, `openCheckpoint(vk, {bTilde, sigma})`, `openRevoked(vk, {spender, aTilde, allowanceSalt})`, `commit(opening)`, `matches(commitment, opening)`, `fieldOrder`, `info()`. `Opening` is in-memory only. A backend MUST return `null` rather than a wrong opening when a derived value fails the range check `[0, 2^127)`.

**Decision D1 (dependency vs vendoring): depend, pinned by commit, behind the port; do not vendor; add no copied code at scaffold.** Candidate is `brozorec/stellar-confidential-token-sdk` (MIT, v0.3.0 = commit `aad17069714713bcb36fa376d0f2a87743e8e2a7`, last push 2026-10-24, unaudited): its `test/fixtures/*.json` are **byte-identical** to OZ's 18 v0.8.0 vectors (git blob SHAs compared) [P]. `aguilar1x/stellar-confidential-token-sdk` (Apache-2.0, last push 2026-08-08, npm 0.1.9) is **not usable as the crypto backend**: its 17 vectors differ from v0.8.0 in 4 files, include one file upstream no longer has and miss two upstream files, and it has no spender circuits [P]. Fallback if the git dependency cannot be installed or breaks: vendor the needed files into `vendor/` with attribution, `NOTICE` and `docs/THIRD_PARTY.md` rows first (G-LICENCE) via a programme-doc request. Details and evidence: `PROVENANCE.md`, `PRIOR-ART.md`.

**Conformance gate (G-CRYPTO).** `fixtures/oz-primitive-vectors/MANIFEST.json` references OZ's 18 primitive vectors (name, size, SHA-256; files NOT copied; `scripts/verify-oz-vectors.ts --download` caches them in `.cache/`, checked 18/18 on 2026-10-31). `runConformance(backend)` (CV-005) MUST pass every vector the backend can be asked about; any failure sets `E_BACKEND_NONCONFORMANT` and the viewer refuses to replay. Every run raises `W_UNAUDITED_BACKEND`.

## 8. Replay (EventLog -> BalanceTimeline)

Per OZ `docs/protocol/wallet-state.md` "Update rules" and "Recovery" (v0.8.0). State: `W_spend`, `W_recv`, each `known{v,r}` or `unknown(reason)`.

1. Select the account's events by topics; order them; find the recovery window with `findRecoveryWindow` (implemented): latest **checkpoint** for the account (`withdraw` or `transfer` with `from = account`, or `set_spender`), and **T0** = latest `merge`/`clawback` at or before it, else `register`.
2. If a checkpoint exists and `vk` is present: `W_spend = backend.openCheckpoint(vk, {bTilde, sigma})`; else if none since `register`, `W_spend = (0,0)`.
3. `W_recv = (0,0)` as of T0; replay every later event with these rules:
   - `deposit` to account: `W_recv.v += amount` (public amount, `amountIsPublic`); `deposit` from account to another: no confidential change, direction `out`, amount public.
   - `transfer`/`spender_transfer` with `to = account`: `openIncoming` (use `sigma_a_new` for spender transfers) and add `(v_t, r_t)` to `W_recv`; the entry amount is `v_t`.
   - `transfer` with `from = account`: it is a checkpoint; entry amount = previous `W_spend.v` minus new `W_spend.v` if the previous value is known, else `unknown(missing_history)`.
   - `withdraw` from account: checkpoint; entry amount is the public `amount`; the derived difference MUST equal it (else `W_MISMATCH`).
   - `merge`: `W_spend += W_recv; W_recv = 0`. `set_spender`: checkpoint; entry direction `internal`, amount = previous minus new spendable if known. `revoke_spender`: `W_spend += backend.openRevoked(...)`. `clawback`: merge, then subtract the public amount.
   - `spender_transfer` with `from = account` (the spender moved the holder's allowance): spendable unchanged; amount `unknown(not_decryptable_by_holder)` and warning `W_SPENDER_ACTIVITY` (only the spender can disclose it; the owner cannot D-sender it [P: OZ d-sender.md via SDK types]).
   - Events where the account is only the spender: listed with direction `none`, not part of the balance.
4. An opening that fails the range check yields `unknown(decrypt_failed)` for that entry and taints `W_recv` (`unknown(opening_mismatch)`) until the next `merge`.
5. **Consistency check (step 7 of Recovery).** If on-chain commitments were supplied, `backend.matches(C_spend, W_spend)` and `matches(C_recv, W_recv)`; the result is stored as booleans on `onChain` and per entry `consistency`. A mismatch NEVER changes amounts silently: it raises `W_MISMATCH`, marks entries `mismatch`, and the books manifest records it.
6. Without `vk`: every confidential amount is `unknown(no_viewing_key)`; public events (deposit/withdraw/clawback) still carry their amounts; warning `W_NO_KEY`. Refinement 2026-11-08: values that follow from public data alone stay known without a key (balances start at zero at `register`; public deposits add to receiving; `merge` moves a known receiving value; a public withdraw lowers a known spendable value). They turn `unknown(no_viewing_key)` at the first step that needs the key. Blinding factors are never known without a key, so no consistency check runs.
7. Never emit a blinding factor, an opening, or a key. `eventLogDigest = digestOf(EventLog)`.

**"Unknown amount" contract.** An amount is `known` only if derived by the rules above or public on chain. Never estimate, interpolate, zero-fill or net it out. Renderers print the literal `unknown amount` (`UNKNOWN_AMOUNT`). Unknown amounts are excluded from journal lines and totals, counted in the manifest, and listed in `unknown.csv` with a reason and a suggestion (for example "ask the counterparty for a D-recipient/D-sender disclosure").

## 9. Books export

Directory `OUT/`: `books.csv`, `events.csv`, `journal.csv`, `unknown.csv`, `manifest.json` (`cvw-books-manifest/1`), `BANNER.txt`.

### 9.1 books.csv
`date,ledger,tx,event_index,kind,direction,counterparty,amount,amount_status,asset,balance_after,note`. `date` ISO-8601 UTC; `amount` decimal whole units (no float; `fmtUnits`) or `unknown amount`; `amount_status` in `public|derived|decrypted|unknown` (`derived` = computed from public amounts only, without a key, e.g. a merge of a receiving balance funded by deposits; added 2026-11-08); `balance_after` = spendable + receiving in whole units or `unknown amount` or empty when the key is absent.

### 9.2 events.csv (activity-ledger format)
Header identical to activity-ledger `EXPORTS.md`: `id,time,ledger,tx,kind,protocol,confidence,legs,usd_value_of_legs,counterparty,note`. Mapping: `protocol = oz-confidential`; incoming transfer/deposit-from-other -> `transfer_in`, outgoing -> `transfer_out`; `confidence = exact` for known amounts, `unknown` otherwise (then `legs` is empty); `legs` as `in:12.5 SYM` / `out:...`; own-account wraps (deposit/withdraw with `from = to = account`) are omitted (they are reclasses, see journal). `id = <txhash>:<event_index>`.

### 9.3 journal.csv (activity-ledger format, read-only reference)
Header identical to `reports.ts` `journalCsv`: `date,account,debit_usd,credit_usd,memo,ref`; USD amounts rendered like activity-ledger's `fmtUsd` (6-decimal integer micro-USD, trailing zeros trimmed). Priced from a manual CSV `asset,iso_prefix,usd_price` (longest prefix wins; same as activity-ledger's `ManualProvider`). Rules: only **known and priced** entries produce lines; each entry produces exactly one balanced debit/credit pair; unknown or unpriced entries produce none (counted in the manifest `pricing`). Accounts: wrap `Assets:Crypto:<SYM>:Confidential` Dr / `Assets:Crypto:<SYM>` Cr (unwrap reversed); incoming from third parties `Assets:Crypto:<SYM>:Confidential` Dr / `Clearing:Confidential receipts` Cr; outgoing the reverse with `Clearing:Confidential payments`. This is a **supporting schedule, not a trial balance** (same caveat as activity-ledger's journal); acquisitions and gains belong to activity-ledger's lot engine, which should ingest `events.csv` (cross-project request in TASKS: add the confidential token contract to `ownAddresses` so wraps are not treated as disposals).

### 9.4 unknown.csv and manifest
`date,ledger,tx,kind,counterparty,reason,suggestion`. Manifest: file list with SHA-256 and row counts, counts of public/decrypted/unknown, pricing counts, `eventLogDigest`, limitations (including "amounts shown as unknown could not be derived with the supplied key and history"). Accounting policy defaults are activity-ledger's `ACCOUNTING-POLICY.md` (not tax advice); this tool applies none of its own.

## 10. CLI and error codes

`cvw banner | fixtures verify | sync | decode | timeline | export | keys derive-vk | disclose request-keygen|build|verify` (usage text in `src/cli.ts`). Exit codes: `0` ok; `1` error; `2` usage; `3` not implemented (ticket named on stderr). Codes (`src/errors.ts`): `E_USAGE, E_NETWORK_NOT_TESTNET, E_KEY_SOURCE, E_KEY_PERMISSIONS, E_KEY_IN_ARGV, E_SOURCE_UNAVAILABLE, E_RETENTION_GAP, E_INCOMPLETE_HISTORY, E_DECODE, E_UNKNOWN_EVENT, E_BACKEND_NONCONFORMANT, E_CONSISTENCY_MISMATCH, E_SCOPE, E_PACKAGE_INTEGRITY, E_PROOF_INVALID, E_SCHEMA`. Non-testnet networks are rejected with `E_NETWORK_NOT_TESTNET`.

## 11. Selective-disclosure package

Basis: OZ `docs/selective-disclosure` (D-recipient, D-sender; also D-balance, aggregate, D-auditor) at v0.8.0 [P: README read]. Proofs are produced client-side by the holder with the viewing key, are bound to a recipient `(P_R, nu)`, and are **verified off-chain by the recipient against the public event log**; the value is sealed so only the recipient opens it. They are ZK-mode proofs and are not affected by the on-chain verifier gap; the underlying on-chain amounts are still not private.

Amendment 2026-11-08 (CV-031 partial): a package carries `asset {symbol, decimals, underlying}`, and `request` MAY be `null` when the package holds only `chain_public` statements (public facts need no recipient binding). Until CV-005 lands, packages carry an extra limitation saying transfer statements are not included, and the verifier fails closed on any `zk_disclosure` statement.

### 11.1 Flow
1. **Recipient** (accountant/auditor), on their own machine: `cvw disclose request-keygen --label L --out request.json --secret-out recipient.key` -> `DisclosureRequest {pR, nu}`; `recipient.key` (0600) holds `r_R` and never leaves them.
2. **Holder**: `cvw disclose build --log … --vk-file … --request request.json --from-ledger A --to-ledger B [--counterparty G…]… [--kinds transfer,deposit,…] --out package.json` -> `DisclosurePackage`.
3. **Recipient**: `cvw disclose verify package.json --recipient-key recipient.key [--rpc URL | --indexer URL]` -> verified statement table, exit 0 only if everything verifies.

### 11.2 Statements
Each statement names one event id and is proven by one of: `chain_public` (deposit, withdraw, clawback: the amount is on chain in the clear; the recipient re-reads the event and compares; no proof) or `zk_disclosure` (transfer, spender_transfer: D-recipient if the holder is the recipient, D-sender if the holder is the originator: `from` for a Transfer, the **spender** for a SpenderTransfer). For `zk_disclosure` the package carries a `DisclosureBundle {circuitId, refE, proofHex, rDisc, vTildeDisc, vkSha256}` and **no plaintext amount** (`amount: null`); the event payload and public inputs are NOT included, the verifier rebuilds them from chain state (OZ trust-boundary rule). A holder cannot D-sender a transfer whose ephemeral was not derived by the wallet's own derivation; disclosability is determined by test, not by flag [P: OZ wallet.md].

### 11.3 Scope
`scope.period` (ledger and time bounds), `scope.counterparties` (list the holder agrees to name, or null), `scope.kinds`, `scope.includeBalance` (D-balance circuit; not available in the SDK yet, CV-035). `checkScope` (implemented, tested) rejects any statement outside the scope, duplicates, a `zk_disclosure` without bundle or with a plaintext amount, and a `chain_public` with a bundle or without an amount.

### 11.4 Integrity
`integrity.sha256 = sha256(canonicalJson(package without integrity))`, canonicalisation `cvw-canonical-json/1` (sorted keys, bigint as decimal string, no whitespace; `src/canonical.ts`). `verifyIntegrity` also requires the banner and every mandatory limitation. Integrity is tamper-evidence for the file, not authenticity: the package carries no signature; the holder may sign it out of band with their own tool.

### 11.5 Mandatory limitations (cannot be removed)
G-ZK banner line; completeness is not proven (the holder can omit events); statements prove single events, not the account balance, unless a balance statement is included; "unknown amount" events are not covered; `zk_disclosure` statements prove nothing without the recipient key and chain access; testnet only and unaudited tooling.

### 11.6 Verification (recipient side)
In order: schema; integrity; banner and limitations; `checkScope`; `chain_public` statements re-read and compared; for each bundle: VK identity (`vkSha256` equals the pinned VK for `circuitId`), rebuild public inputs from chain state, verify the proof, open `vTildeDisc` with `r_R`, compare with the holder's `text`. Any failure -> `E_PROOF_INVALID` and exit 1. The verifier prints only what verified.

## 12. Security and privacy invariants
- I1 No network egress except read-only GETs/JSON-RPC to hosts the user named (or the testnet default). No telemetry. No uploads.
- I2 Keys: file/stdin only, redacted wrapper, never in outputs (tests).
- I3 Banner in every output (tests).
- I4 Unknown stays unknown (tests in CV-010).
- I5 Package never contains an opening, key, or blinding factor (schema + test).
- I6 Testnet only (guard + tests).
- I7 No hand-written cryptography in `src/` outside the `CryptoBackend` adapter; the adapter is a thin call into the pinned upstream.

## 13. Out of scope
Spending/proving transfers; spender wallet role; auditor role (single-event auditor decryption exists in the OZ SDK and is deliberately not exposed); clawback proving; hosted indexer; mainnet; price discovery beyond a manual CSV; tax computation.
