<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-010 spec review
Spec reviewer, 2026-12-28. Read-only: no cargo, no install, no use of the live session. Evidence read: the diff against csk-009, `logs/live-api.log`, `logs/check.log`, `logs/browser.log`, the six transactions on testnet, 7 screenshots. The live demo on port 4350 was still running when this was written, so its result is not used here.

**Verdict: no blocker in the code. Four should-fix findings, all about what the page says in rare states. One release blocker outside the code: origin/main does not hold this work yet.**

## Findings
| # | Severity | Where | Evidence | Smallest fix |
|---|---|---|---|---|
| 1 | should fix | `web/src/session.ts:69-82`, text at `web/src/views/Send.tsx:91` | After a lost answer to "Allow auditor", `checkAgain` looks only for new payments. Reproduced with the real `session.ts` and a stub fetch: the state reads `allowed: true`, yet the problem becomes `answersAgain: true`, which prints "shows no new change so far". The row above it then says "Allowed". `browser.mjs` covers a lost answer for payments only | In `checkAgain`, for an auditor action: if the state now has the wanted value, clear the problem. Add a browser check |
| 2 | should fix | `packages/engine-testnet/live/session.ts:103`; `Send.tsx:239` and `:381`; `web/src/model/session.ts:197`; `Payments.tsx` group title | A contract limit (255 waiting payments, paused, frozen, any simulation error but #602) comes back as `refused-by-issuer` / `other`. The page then says "The issuer refused it", "The issuer's check did not pass" and "The network never saw this payment". In fact the issuer's check passed, and a testnet simulation gave the refusal. "Nothing was signed or sent" is true. By reading the code; not produced live | For `other`: title "Stopped before signing. Nothing was signed or sent.", reason "A check before signing did not pass. The terminal that runs pnpm demo shows which one.", transaction "None.". Payments group: "Refused before signing in this session" |
| 3 | should fix | `live/session.ts:124`, `live/server.ts:108` | A payment that is on the ledger but could not be checked is answered "It is not certain what the last action did". The runner knows that it is on the ledger and has its hash. Reproduced in the page's model: the balance falls from 100 to 90, no payment is listed, no reason is given. Only the terminal shows the hash | Let `UnknownOutcome` carry an optional `tx`; if set, answer "The payment is on the ledger (transaction ...), but it could not be checked", with the same stop text. The locked test needs only "restart" and 503 |
| 4 | should fix | `live/server.ts:130`, `web/src/session.ts:72` | An answer held back after a payment (500) says only that it was held back. The payment was made, but the page does not say so, and adds "Your amount is still in the field". Reproduced: the state holds the payment, the result stays empty | Add "What you asked for may have been done; see Payments." to the held-back text. If the state cannot be read either, the page says "does not answer", which is also not exact |
| 5 | note | `web/src/views/LiveRead.tsx:48` | After "Read from testnet" the chip says "Raw event bytes compared with the recording. Amounts still come from the recording", also when session payments were compared | Use `s.session` there too, as `liveText` does |
| 6 | note | `Send.tsx:35` | "Sending, up to a minute". A payment that testnet does not include can take the 120 s time bound and more (`run.ts` `setTimeout(120)`, `settle`). Seen: 8 to 21 s | "Sending, usually under a minute." |
| 7 | note | `scripts/demo.mjs` `need()` | Checks that the Stellar CLI exists, not its version. 25.2.0 is the only version tried. README names it | Print the version found if the contract build fails |
| 8 | note | `work/CSK-010/` | No `EVIDENCE.md` yet. The API part of `live-api.log` ran at 07:27Z to 07:30Z; `run.ts`, `net.ts` and `live/session.ts` were edited at 07:34Z. Its six transactions therefore come from slightly older code | Record the demo that is running now as the final evidence |

## Acceptance criteria
| Criterion | Result | Evidence |
|---|---|---|
| Payment without auditor, in a browser on testnet | met | live-api.log, browser part: 2.25, accepted; API: 3287d8d5 |
| Names an allowed auditor; that key opens it, the other does not | met | browser: key 1 opens 3 of 7, key 2 opens 0 of 7; `ce auditor-decrypt` on 5d5e5cae: 75000000 and null |
| Names an auditor who is not allowed: refused on the ledger | met | 9de9034c, 1ee2a424 |
| Allow and remove change the next result | met through the API; **remove not shown in a browser on testnet** | API: allow, 5d5e5cae accepted, remove, 1ee2a424 refused. The browser log on testnet has one `/api/auditor` call, an allow |
| Over the balance: issuer refuses, nothing sent | met | 900000 (API), 99999 (browser); `live-session.test.ts` "over balance" |
| No secret in any response, log, file or page | met as far as the check reaches | `server.ts:129`, tests "500: an answer with a secret", "a secret in a session error"; browser log: "auditor key or S... key in answers false" |
| Only 127.0.0.1, only the page's address, one at a time | met | `server.ts:70-77,146`; locked tests 403, 409, "listens on 127.0.0.1"; live 403 and 409 |
| Balance equals the issuer's record and the contract state | met for every accepted payment | `live/session.ts:118` stops the session if `holder-check` fails; none stopped |
| Recording format, default run and locked tests unchanged | met | see "Unchanged" |

## Refusal rows
All met. Locked tests in `live-server.test.ts` and `live-requests.test.ts`: 400 amounts, auditors, fields and JSON; 413; 415; 403 Host, Origin and cross-site; 405; 404; 409; 500 session error; 500 secret; 503 unknown outcome. Live on testnet as well: 403 three times, 400 `1e3`, 409. The 503 row has no live run; `settle` is tested with fakes only.

## Transactions read back from testnet
RPC `getTransaction`, read only. All call `confidential_transfer`.
| Hash | Status | Ledger | Contract | Signature entries | Error |
|---|---|---|---|---|---|
| 3287d8d5 | SUCCESS | 6483841 | CBWUBS42...JJI46ACS | 2 | none |
| 9de9034c | FAILED, trapped | 6483843 | same | 1 (issuer did not sign) | contract 602 |
| 5d5e5cae | SUCCESS | 6483847 | same | 2 | none |
| 1ee2a424 | FAILED, trapped | 6483851 | same | 1 (issuer did not sign) | contract 602 |
| 492164cb | SUCCESS | 6483853 | same | 2 | none |
| 7add8f42 | SUCCESS | 6483875 | CBK4ZAZJ...XM4T3TKF (ML-DSA run) | 2, with `__check_auth` and `verify` | none |

Order, status, contract and code match `live-api.log`.

## Unchanged
- `fixtures/` is identical to csk-009. All five `tests.lock` files check OK.
- Payments and refusals: the ed25519 live run has the same 28 steps, order and statuses as the recording. One label is worded differently ("proof taken from another payload"); that wording was already in csk-009. The ML-DSA live run equals its recording, 33 of 33.
- `check.log`: 259 tests pass, "all checks passed". `browser.log`: 40 checks passed.

## Words
`demo.mjs` closing text and README are true, given the evidence above. No "private", "secure", "audited" or "quantum-safe" claim; "zero-knowledge" only as "not zero-knowledge" or for other tools; "first" in the UI only as "The first 24 of ... bytes". No long dashes in `web/src`, `demo.mjs`, `live/` or README.

## A judge on a clean clone
- **Today: no.** origin/main (4bdb759) has no `scripts/demo.mjs`, `web/`, `crates/ce-web`, `testnet-run-v2` or `live/`. Release step for the user: commit and push all of it, untracked files included.
- After that, likely yes, but not shown: every demo here ran in this folder with packages and Rust caches present. Try it once in a real fresh clone.
- What can stop it: no `rustup` (a plain `cargo` does not fetch the pinned 1.97.1 and its two wasm targets); no or an older Stellar CLI; no C linker; friendbot or testnet down; for `--quantum-issuer`, the pq-kit contracts no longer live on testnet (the runner checks this before funding). The README's four minutes do not include the build of the Rust code on a clean computer.

## Not checked
Paused, frozen and 255 waiting payments on testnet; a real lost answer from testnet; Windows and macOS; security (separate review).
