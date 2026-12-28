<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-009 spec, verification and claims review

2026-12-28, state of the tree at 07:55. The reviewer did not write the code.

The tree changed during this review (runner, `net.ts`, new `secrets.ts` and tests, README, How.tsx, and a new ML-DSA recording at 07:52). The results below were redone on the later state. SHA-256 (first 16): `run.ts` 838106a59b98f9d0, `pq/issuer.ts` d94552e3804d9db5, `pq/refusals.ts` de93b881b300e45e, `net.ts` aa6b0bf0ee9f6bd7, `README.md` f2032f49a4b90a6a, `latest.json` e4442f909a4eee62.

## Acceptance criteria
| Criterion | Result | Evidence |
|---|---|---|
| Full ML-DSA run: registrations, 3 payments (1 with auditor), unwrap; the 8 earlier refusals hold | Met | All 33 transactions read back over RPC: status and ledger match; 21 SUCCESS, 12 FAILED; error codes in the ledger diagnostics |
| Issuer is the smart account; its rule holds only the ML-DSA signer | Met | Wrapper `Config.issuer` = `CC7YOLRZ…UDUHDD`; rule count 1; rule 0 Default, no expiry, no policy, one External signer on `CC3EHXEG…`, key = recorded commitment; rule 1 does not exist; account Wasm f83ced64…, verifier Wasm 03086a66… |
| Engine Wasm unchanged; existing tests pass; CSK-006 lock intact | Met, see F4 | Wrapper Wasm on chain 97cf01e5…; `pnpm check` exit 0, 164/164; locks CSK-003 28/28, 005 3/3, 006 16/16, 009 2/2 |
| Cost recorded next to ed25519, measured | Met | 38,657,650 / 13,320 B / 53,579 and 35,175,866 / 7,736 B / 41,125 match the two recordings; README says two separate runs and links both |
| Seed made at run time, never written, logged or recorded | Met as far as checked | Code reading; runner's own check; none of the 64-hex values in the recording or `record-ml-dsa.log` derives the committed key. Other encodings and the expanded key were not searched by me |
| README and page state the limits | Met | All listed limits, plus the DUSD issuing account, in both |

## Refusal rows
| Case | Result | Evidence from the ledger envelope |
|---|---|---|
| Another ML-DSA key | Met | FAILED, `#3003`; signature valid under its own key, key does not match the commitment |
| One bit flipped | Met | FAILED, `Crypto InvalidInput`; issuer's key, signature does not verify |
| Another payment's approval | Met | FAILED, `Crypto InvalidInput`; the signature does not verify for this payment and does verify for the recorded other hash |
| ed25519 key | Met | FAILED, `#3002`; 64-byte signature through another verifier |
| Runner refuses to sign another contract, function, hash, sub-call | Met in unit tests | See mutation check. That `run.ts` calls `signIssuerEntry` and `checkIssuerRule` is shown by reading it, not by a test |

The issuer's approval in all 6 successful transactions that carry one (2 registrations, 3 payments, 1 unwrap) verifies with noble over the OZ 0.8 digest, with the committed key. Entries are CAP-71 `addressV2`.

Mutation check in a copy of `packages/engine-testnet` (baseline 49/49): removing `checkAuthEntry` 6 fail; checking after signing 6; no account check 1; `checkIssuerRule` no-op 28; no signer count 3; no key compare 4; no verifier compare 1; no policy check 1.

## Findings
- **F1, medium. Without the switch the runner does not behave as before** (CONTRACT design 5). `run.ts:85` raises the fee bid from 100 to 1,000,000 stroops on Soroban transactions (317, 342, 388, 491, 525, 598, 617, 656, 801); `run.ts:222` with `net.ts:65` replaces polling by resending; the secret check now runs on every run and prints a new line (`run.ts:1116-1117`); the ed25519 recording gains `issuer_approval`. The contract does not list these and API.md still says `net.ts` is unchanged. Record the decision in CONTRACT and EVIDENCE.
- **F2, medium. The final runner has no default testnet run or full check.** `run-default-2.log` has no `checked:` line, so it ran the code from before the 07:46:45 edit of `run.ts`. `check-2.log` (07:44) also predates later edits. Run both again before EVIDENCE claims them.
- **F3, low. The page with the old recording changed.** Built both ways and compared: Public and Open-as-auditor are identical in text and pixels; the Issuer view (`web/src/views/Payments.tsx:38`) and How step 3 (`How.tsx:12`) each gain a sentence saying ed25519. Design 6 asks for this; the later Lead note says the recorded page stays as it is. Lead to decide.
- **F4, low. Existing tests edited beyond the contract's list:** `packages/engine-testnet/test/net.test.ts` and `web/test/model.test.ts` (import and new cases only; no old assertion changed). List them in EVIDENCE. `pq-offline.test.ts` and `secrets.test.ts` were written after the code and are not locked.
- **F5, low. "Fee charged" can now vary a lot between runs.** In the 07:52 recording, "transfer from an unregistered account" was charged 1,036,141 stroops against about 36,000 for similar refusals: the higher bid is paid when testnet is busy. The compared payments were charged normally. Check the README and page fee figures after any new recording.
- **F6, low. "issuer of DUSD"** (`Payments.tsx:34`) sits beside "it approved them with a quantum-resistant signature", but the account that issues DUSD is ed25519; the approver is the smart account. The limits say so; the label does not.
- **F7, low. `pq-kit` has no LICENSE file** at 76bb8ef (only `"license": "Apache-2.0"` in package.json), and this kit copies code from it under that licence. The owner of `pq-kit` may want to add one.
- **Note.** The first full check, `check.log`, has one Rust failure (`recorded_version_1_payments_still_verify`, file not found, `auditor_transfer.rs:407`); `check-2.log` ends "all checks passed". I did not find the cause. Record both.

## Without and with the switch
Default is `quantumIssuer: false`. With `--quantum-issuer` and no `--out`, the only repository path written is `fixtures/confidential-engine/testnet-run-ml-dsa/` (`run.ts`, one `dir` choice; `--demo-keys` needs `--out`). `run-default-2` (older code) matched the 27 December recording in transaction labels, statuses and fields, except one label that had already changed before this ticket.

## Page, ML-DSA run
Issuer view, How it works and refusals at 1440 and 375 px, light and dark: no console errors, no sideways page scroll, no overflowing cells. "Read from testnet" confirmed the three payments (on the 06:33 recording). "See the limits" opens How it works. Screenshots: session (a temporary folder) `shots-pq/`.

## Wording
No "quantum-safe", no claim of "private", "secure", "audited", "zero-knowledge" or "first", no dash punctuation in UI text; no AI tool names, home paths or secret keys found in the files to be committed. `scripts/confidential-engine/check-claims.sh`: ok. The `pq-kit` link answered 200.

## Not checked
Rust tests and `scripts/check.sh` (the Lead's); the red run; `demo.mjs` end to end (the Lead's run); the stellar.expert pages themselves; anything on the security review's findings as such. EVIDENCE.md did not exist yet. `--quantum-issuer` depends on pq-kit's testnet entries, live to ledger 9,252,096 (about 160 days) unless testnet is reset.
