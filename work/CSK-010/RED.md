<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-010 red run
Test author, 2026-12-28. Node 24.24.0, no testnet; HTTP on 127.0.0.1 only. `packages/engine-testnet/live/` does not exist yet, and `options.ts` is unchanged.

```
set -o pipefail
node --test --test-reporter=spec packages/engine-testnet/test/live-requests.test.ts packages/engine-testnet/test/live-server.test.ts packages/engine-testnet/test/options-live.test.ts
```

Exit code 1. 78 tests: 78 fail, 0 pass.

| File | Tests | Fails with |
|---|---|---|
| `test/live-requests.test.ts` | 41 | `ERR_MODULE_NOT_FOUND`: `live/requests.ts` |
| `test/live-server.test.ts` | 29 | `ERR_MODULE_NOT_FOUND`: `live/server.ts` |
| `test/options-live.test.ts` | 8 | `Unknown option '--live'` or `'--page-port'` |

The modules are imported inside each test, so each test fails by itself. The type check of the kit also fails until the modules exist.

## Failing tests and what they guard
| Tests | Guards against |
|---|---|
| `parseAmount`: 12 fixed amounts, 2,013 amounts written with 7 decimals; 32 refusals | floating-point rounding, a limit off by one stroop, 64-bit wrap, exponents, values that are not strings |
| `parsePay`, `parseSetAuditor`: good values, unknown auditors, unknown and missing fields, bodies that are not objects | a field that is ignored in silence, `"false"` taken as true |
| Good path of the 3 routes; the page's own requests | wrong stroops or auditor passed on, a changed answer, a refusal reported as an error |
| 400, 413, 415 | signing on malformed input; a body limit counted in characters or skipped without `Content-Length`; a form post from another site |
| 403: 10 other `Host` values and none, 9 other `Origin` values, `Sec-Fetch-Site: cross-site` | DNS rebinding, another site or local program's page using the session |
| 405, 404, `OPTIONS`; no `access-control-*` header and `Cache-Control: no-store` in every reply | an action started by a link; another site allowed to read |
| 409: second action, two at the same moment, page gone during an action; a refused request does not block the next | two payments built on one state; a lock lost or never released |
| 500: session error, secret in an answer, secret in an error (answer and log) | leaking keys, stacks or input |
| Unknown outcome: 503 for later actions, `stopped` set, also when the page is gone | paying twice after a lost answer |
| Listens on 127.0.0.1 only; ports; `close()` | reachable from the network; a demo that does not end |
| `--live`, `--page-port` | half a configuration, a system port, keys without `--demo-keys` |

## Check of the tests themselves
In the red run the tests stop at the import or the option, so their later checks did not run. To see that they can be met, they were run in a scratch folder against a throwaway stand-in for `live/` and `options.ts`: 86 of 86 passed (these 78 and the 8 of `options.test.ts` and `options-quantum.test.ts`), 15 more runs in a row passed, and the types checked. Of 29 altered stand-ins, 28 made at least one test fail. The one that did not (no forced close of connections) still behaves correctly, because Node closes idle connections by itself. The stand-in is not in the kit and was not given to the implementer.

## Conflict to settle before the code
`API.md` gives `RunOptions.live: {...} | null`. The **locked** `test/options-quantum.test.ts` compares whole results. With `live: null` in the result, two of its four tests fail (tried): "turns the ML-DSA issuer on and nothing else" and "goes with --out and --demo-keys, in any order". The contract says that locked tests are unchanged. Two ways out:
1. Leave the field out when there is no live session (`live?: { port, pagePort }`). No existing test changes, locked or not. Recommended; tried, all pass.
2. The user approves a change to the locked file.

`options-live.test.ts` reads the default as `live ?? null`, so it holds for both.

## Decided here, where the contract or API is silent
- Methods other than GET and POST on a known path: 405. `OPTIONS`: any 4xx.
- A request without `Host` (HTTP/1.0): 403. `localhost` is not an allowed `Host`.
- 1 KiB is 1024 bytes: 1024 is accepted, 1025 is refused. More than 7 decimals is refused also when the last ones are zero.
- The request whose outcome is unknown is itself answered 500 or 503. That answer, the later ones and `stopped` contain "restart". The server sets `stopped`; the session need not.
- A closed page does not cancel its action or free the lock.
- `startLive` rejects when the port is in use.

Not tested because it is open: amounts such as `1.`, `.5`, `007` or ` 1`; `application/json; charset=utf-8`; `Sec-Fetch-Site: same-site`; an empty `Origin`; a query string; whether the session stops after an answer was held back because of a secret; `close()` during an action.

## What these tests do not show
- **The real session.** Balance, issuer refusals, signing, the ledger and `holder-check` need the testnet run. The session here is a fake.
- **That `run.ts` throws `UnknownOutcome`** when testnet does not answer, and passes its real secret check. The check here looks for a fixed text.
- **Secrets in files and in what `run.ts` prints.** Only what the server prints through `console` and stderr is looked at.
- **The page, its proxy and the browser's own rules.** They need the browser check.
- **Other programs on the same computer.** A local program can send any header and use the session. The contract does not claim otherwise.
