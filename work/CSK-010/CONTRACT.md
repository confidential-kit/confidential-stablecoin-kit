<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-010: send a payment yourself, on testnet, from your own computer
Tier: A (keys sign on request) with a Tier C screen        Milestone: hackathon entry        Date: 2026-12-28
Approved by the user: 2026-12-28 ("yes, build the send a payment screen"), for this scope as put to them: type an amount and send it from Alice to Bob on testnet; choose auditor 1, auditor 2 or none; allow or remove an auditor and see the next payment pass or be refused; open the new payment with the auditor's key straight away; only on the user's computer, throwaway accounts, keys in the local program and not in the page.
Signed off by the user: 2026-12-28 ("yes, i approve"), for the send screen with the limits put to them: only the issuer's approval is quantum-resistant; programs on the same computer can use the demo's test accounts while it runs; the reviews were done by AI agents.

## Design
1. After its run, `pnpm demo` keeps the runner alive. Alice, Bob, the issuer and the auditors keep their throwaway keys in that process's memory. Ctrl+C ends it and the keys are gone, except the two auditor key files that the demo already writes.
2. The runner listens on 127.0.0.1 only. The page reaches it through its own address (`/api/...`), so the page's content policy does not change.
3. A payment takes the same path as in the run: build and prove, the issuer decrypts and checks, the issuer signs that exact payment, the contract checks.
4. **Refusals are real.** More than Alice's balance: the issuer refuses, nothing is signed or sent. An auditor who is not allowed: the contract refuses, and the failed transaction is on the ledger.
5. The page adds "Send a payment". New payments also appear under "Payments" and can be opened under "Open as auditor".
6. `pnpm demo --recorded` and a plain build have no live session. The screen then says how to start one.

## Acceptance criteria
- [ ] In a browser against testnet: a payment without auditor; one naming an allowed auditor, which that auditor's key opens and the other does not; one naming an auditor who is not allowed, refused on the ledger; allow and remove change the next result; an amount over the balance refused by the issuer with nothing sent.
- [ ] No Stellar, issuer, holder or auditor secret in any response, log line, file or page (checked with the run's own secret check, and in the browser).
- [ ] The API answers only on 127.0.0.1, only to the page's own address, one action at a time.
- [ ] Alice's balance shown after each payment equals the issuer's record, and the contract state matches it (`holder-check`).
- [ ] The recording format, the default run's payments and refusals, and all locked tests are unchanged.

## Refusal tests (written before the code)
| Case | Expected |
|---|---|
| Amount empty, zero, negative, not a number, more than 7 decimals, exponent, over 1,000,000, not a string | 400, plain message, session not called |
| Unknown auditor, unknown field, body not JSON, body over 1 KiB, wrong content type | 400, 413 or 415, session not called |
| `Host` other than the page's or the API's own 127.0.0.1 address (DNS rebinding) | 403 |
| `Origin` of another site, or `Sec-Fetch-Site: cross-site` | 403 |
| GET on an action, POST on a read, unknown path | 405, 404 |
| A second action while one is running | 409, first one unaffected |
| A session error | 500 with a plain message, no stack, no input repeated, no secret |
| A response that would contain a secret | not sent; 500 |
| An action whose result is unknown (testnet did not answer) | the session stops taking actions and says to restart the demo |

## Out of scope
Any network but testnet; other receivers; wrap, unwrap and merge; more than one browser session; hosting. No new packages.
