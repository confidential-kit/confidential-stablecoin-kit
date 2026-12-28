<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-010 security review
2026-12-28, fresh context, read-only. Local tests used a fake session on ports 4460 to 4462, with no keys and no testnet. The live demo on 4350 was not touched, and nothing was sent to it.

**Result: no blocker, 5 should fix, 6 notes.** No secret was found outside `.demo-keys/`, and I found no way to make the issuer sign an amount that it did not check.

## Findings

| # | Severity | Where | What happens | Smallest fix |
|---|---|---|---|---|
| 1 | should fix | `web/vite.config.ts:48` (`preview`) | Another page can show this page in a frame and get the user to click in it. The click comes from the page itself, so the Host, Origin and Sec-Fetch-Site checks all pass. Reproduced in Chrome from `http://127.0.0.1:4462` and `http://localhost:4462`: a click on "Allow" in the frame reached the fake session as `setAuditor 1 true`. Not tried from a public https site | `preview.headers`: `X-Frame-Options: DENY` and `Content-Security-Policy: frame-ancestors 'none'` (a meta tag cannot set this). Add a browser test |
| 2 | should fix | `run.ts:88` (`rpc.Server` without `timeout`), `live/session.ts:61-69` | If the RPC accepts a request and never answers, `settle` does not look at its deadline while it waits. The lock stays held, the page keeps counting seconds, and the session does not stop as the contract requires. Reproduced: with a `look` that never answers, `settle` was still waiting 3 s after a deadline that had already passed. The SDK sets no timeout here; I did not measure how long Node waits before it gives up, and `withRetry` then tries up to 5 times | Give `rpc.Server` a `timeout` (for example 15 s; its error text counts as transient), and limit each `look` in `settle` to the time that is left |
| 3 | should fix | `live/session.ts:92-113`, `run.ts:246-262` | A payment that landed can be reported as "nothing was changed. Try again.", and the user then pays twice. It needs an RPC that wrongly says "not found" past the time bound, or an exception in `submit` after the transaction was found. The record is then too high, and this is noticed only after the second payment is on the ledger. Reproduced with fake steps: 2 payments on the ledger, 1 in the record; the second gave `UnknownOutcome` | Before signing, call `holds(built.from_version, s.balance())` and throw `UnknownOutcome` if it is false. This reuses the existing step |
| 4 | should fix | `live/session.ts:100-104`, `web/src/views/Send.tsx:239,381`, `web/src/model/session.ts:197` | When the contract's simulation fails for another reason (such as `PendingFull`, #302, or any RPC simulation error), the page says "The issuer refused it", "The issuer's check did not pass" and "The network never saw this payment". The issuer had approved it, and the RPC had seen it in simulation. "Nothing was signed or sent" is true | For `reason: 'other'`, say "This payment was stopped before it was signed", without naming the issuer |
| 5 | should fix | `README.md` Limits, `API.md` last line | "Another program running under your user" is too narrow. 127.0.0.1 is open to every user on the computer, and a request without browser headers is accepted (reproduced). Such a program can pay, change auditors, and read the balance and the amounts through `GET /api/session` | "Any program on this computer, also one of another user, can send such requests: it can make payments and read their amounts." |
| 6 | note | `web/src/session.ts:71-82`, `Send.tsx:215` | After a lost connection, if the session has also stopped, the page says "it may still be working. Check again" and hides the reason for the stop, because that text shows only when there is no `problem` | In `checkAgain`, clear `problem` when `state.stopped` is set |
| 7 | note | `web/src/session.ts:76-79` | After a lost connection, the first unknown transaction in the state is shown as the result of this payment. It can be one from another tab. The transaction shown is real | Also compare amount and auditor |
| 8 | note | `web/src/session.ts:100` | A tab left open from an earlier run on the same port can send to the new run, because only `refresh` compares the contract. The payment is real, but it is shown among the accounts of the old run | `refresh()` before an action, and stop on `other-run` |
| 9 | note | `run.ts:447`, `live/session.ts:108` | If the RPC returns no diagnostic events, the code `#602` shown for a refusal comes from the simulation, not from the ledger. The failure itself is from the ledger | Say so in a comment, or require the events in a live session |
| 10 | note | `live/server.ts:130` | An answer held back because of a secret does not say that the payment may have been made (also in REVIEW-SPEC, 4) | As there |
| 11 | note | `scripts/demo.mjs` | If the demo itself is killed with SIGKILL, the page server stays. It holds no key. The program with the keys ends through the ipc channel (by reading) | None needed |

## Checked and found sound
- **Other sites and ports** (through the real vite proxy, and in Chrome): 403 for a foreign, other-port or `null` Origin, for `cross-site` and `same-site`, for a foreign Host through the proxy and directly, for `localhost`, and for a preflight. 415 for a form post. Direct cross-site `fetch` calls, with and without `no-cors`, read nothing and started nothing. The proxy passes Host and Origin unchanged. Nothing listens on IPv6.
- **Secrets.** Answers are checked before sending, error texts are fixed, and printed reasons go through the same check. The four auditor keys in `.demo-keys/` are in no file under `.cache`, `work`, `web/src`, `live` or `fixtures`. Limits of the check: see the head of `secrets.ts`.
- **What the issuer signs.** The amount that it decrypted must equal the amount asked for. It signs the hash that it recomputed, and `checkAuthEntry` compares contract, function and hash. A payment to an auditor who is not allowed is sent without an issuer signature, so it cannot pass even if the grant is there after all.
- **Auditor grants.** Payments and changes share one lock, and only this program has Alice's key. Two different answers about a grant stop the payment before signing.
- **Lock.** Taken without a gap after the body is read, and released in `finally`. A second action gets 409. A closed page does not release it.
- **Unknown outcome.** A failed send, a lost answer, a late landing and a failed check after landing lead to a found transaction, a certain expiry or `UnknownOutcome`; later actions then get 503. `assembleTransaction` keeps the time bounds that `settle` needs. Exceptions: findings 2 and 3.
- **Default run.** Without `--live` the changes are error text, one extra field that is not recorded, and an error class. The program ends as before.
- **Ending.** `close()` during an action took 1 ms and the program then exits. Ctrl+C reaches both programs, with SIGKILL after 5 s.
- **Tests.** 104 of 104 passed in the live, options and net test files. All `tests.lock` files match.

## Not checked
- A public https site framing the page, and Firefox or Safari.
- A real testnet outage, or a lying RPC, during a payment: only with fake steps.
- `demo.mjs` signals in a real run: by reading only, because the running demo was not to be stopped.
- The Rust and contract code, which this ticket does not change.
