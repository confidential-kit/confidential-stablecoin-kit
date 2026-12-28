<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-008 (web app and demo command)
Lead, 2026-12-27 23:40 to 23:55 UTC. Not yet reviewed by a separate pass.

| What | Result |
|---|---|
| `pnpm demo` on testnet, run 1 | failed: connection to friendbot dropped ("fetch failed") before any payment. The runner now retries dropped connections (`packages/engine-testnet/net.ts`, 3 tests) |
| `pnpm demo` on testnet, run 2 | exit of the runner 0; contract `CBEDJHD36IWUVQ4N7TYNR75OEYLD233V63GRPMIMQWHFPOC7AUZQJPHO`; 3 payments accepted, 8 refused with the expected errors; page served. This was also the first testnet run of the stricter signing check |
| Key 1 loaded in Chrome | opens 1 of 3 payments: 75.25 DUSD, tx `8d76db63…c6b0ce`, the amount the runner paid |
| Key 2 loaded in Chrome | opens 0 of 3 |
| Keys in local storage, session storage, cookies, URL, DOM, requests | not found |
| "Read from testnet" | the 3 accepted payment events are on testnet and match the run byte for byte |
| Hosts contacted by the page | 127.0.0.1 and soroban-testnet.stellar.org |
| Console errors | none |
| Key files | mode 0600, in `.demo-keys/`, ignored by git |

Logs are in `work/CSK-008/logs/` (ignored by git). The full check and the browser test on the final tree are recorded below.

## Full check on the final tree (Lead, 2026-12-27 23:53 to 23:56 UTC)
Run in a copy without the six unfinished CSK-003 test files, which do not compile.

| Command | Exit | Result |
|---|---|---|
| `scripts/check.sh` | 0 | TypeScript 91 pass; Rust 381 pass, 0 fail, 7 ignored; browser build 6 pass; web page builds; vectors and claims ok |
| `pnpm --filter ./web test:browser` | 0 | 21 checks pass |

One layout fix (`LiveRead.tsx`, `Payments.tsx`) was made at 23:54, while the check was running on its copy. After it: type check and `pnpm check` pass (91), the browser test above ran on the fixed page, and both keys were tried again on the served page.

## Separate verification
Verifier and claims auditor, 2026-12-27 23:56 to 2026-12-28 00:10 UTC. No code changed, nothing committed, no testnet writes (one read-only `getEvents` from the page).
Tree: HEAD `4bdb759` plus uncommitted changes; sha256 over the tracked and unignored files of `web packages scripts README.md fixtures crates`: `367a8e8a839c24d881ce823b722d6453c8fc129da51b53ca90551955ca961b20`.

| Command (with `pipefail`) | Result |
|---|---|
| `pnpm check` | exit 0, 91 of 91 tests |
| `pnpm --filter ./web build` (also inside `unshare -rn`, no network) | exit 0 both |
| `PLAYWRIGHT_CORE=... pnpm --filter ./web test:browser` | exit 0, 21 of 21 checks |
| `bash scripts/confidential-engine/check-claims.sh` | exit 0 (reads engine docs and crates only, not `web/` or `README.md`; those were read by hand) |
| `pnpm demo --recorded --port 4360` | served; four views and 8 refusals with all non-local requests blocked; stopped that process group only |

Own Playwright script on the page at 127.0.0.1:4330 (contract `CBEDJHD3...`):
- Key 1 opens 1 of 3 (75.25 DUSD); key 2 opens 0 of 3. CSV: header and that one payment.
- Malformed, holder key file, oversize, empty and Stellar-secret inputs give an error. A real holder key pasted as hex gives "0 of 3 opened, Named, but this key does not open it", not an error.
- Neither demo key nor the holder key found in storage, cookies, URL, DOM, input values, console or requests; key 1 hex not in a heap snapshot after Clear and GC. Only 127.0.0.1 requested until "Read from testnet".
- Keyboard: switch, choose file, export, clear, paste all work (focus drops to the page body after Clear).
- 1440 and 375 px, light and dark: no page scroll sideways. At 375 px the G-ZK header badge and three columns of "Who can read what" are inside sideways-scrolling boxes.
- Reduced and normal motion end in the same state. No console errors (apart from the one the deliberate network block causes).
- Testnet blocked: plain failure note, recording still shown. Live read: 3 events match.
- No key or Stellar secret in either run file, the four ticket logs, the built page or `web/dist`; `.demo-keys/` and `.cache/` are ignored; key files are 0600.

Open findings (none blocks the key-handling criteria):
- Medium: `scripts/demo.mjs:20,82` every demo run builds into the same `.cache/demo/site`, so `pnpm demo --recorded` replaced the page of the running 4330 demo (observed; the folder was then restored).
- Medium: `web/src/views/How.tsx` limits do not say that wrap and unwrap amounts are public.
- Medium: the section above says the final check and browser test "are recorded below", but no record followed (logs `check-final.log` and `browser.log` show both passing); no "Not run" or "What a green result does not establish" there.
- Low: `How.tsx:28` "can always open" against the out-of-range case (SPEC 14.6) and short RPC event retention; `Payments.tsx:25` "No payment names auditor 2" while a refused one does; the page does not read the auditor's registered key from contract or run (CONTRACT item 2), `Open.tsx:46` trusts the key file's address; `Open.tsx:160-175` a second input while the module loads can leave old results beside the new error; `Open.tsx:172` a failed module load shows "Failed to fetch"; `demo.mjs:82` `--recorded` keeps an inherited `SIK_RUN`; `README.md:14,24` are out of date.

Not run, and why: `pnpm demo` with a testnet run (no testnet writes allowed to this role); `scripts/check.sh` (not in this task; the Lead's log shows it passed and no file read for this ticket is newer); a clean checkout (nothing is committed); Firefox, Safari, a real phone, a screen reader.

What a green result here does not establish: the soundness of the proofs or of the Wasm module, that no key copy stays in browser memory in every browser, or anything about mainnet.

## Fixes after the separate verification (Lead, 2026-12-28)
| Finding | Now |
|---|---|
| Every demo built into one folder | `--recorded` builds into `site-recorded`; the keys of an earlier demo stay until a new run succeeds |
| Wrap and unwrap amounts are public | said in "Who can read what" and under Limits; the Public view says "Never the amount of a payment" |
| "can always open", "No payment names auditor 2" | reworded |
| Second input while the module loads; "Failed to fetch"; focus after Clear | an older attempt is dropped; plain message; focus goes to the paste field |
| Key file's address trusted | the page now says what the key file claims; the rest is a known limit (CONTRACT, Lead notes) |
| `--recorded` kept an inherited `SIK_RUN` | cleared |
| Phone: byte column missing, no scroll cue | column shown, cue added |
| README out of date | updated |

After the fixes: `pnpm check` 91 pass, browser test 21 checks pass, both keys tried again on the served page (1 of 3 and 0 of 3; keys not in storage, URL, DOM or requests), `check-claims.sh` ok. These fixes were not seen by the separate verifier, and the three `Open.tsx` changes have no test of their own.

Not run: Firefox, Safari, a real phone, a screen reader.
A green result here does not establish that the proofs are sound, and says nothing about mainnet.

## Full check on a clean checkout, after the fixes (Lead, 2026-12-28 00:04 to 00:10 UTC)
HEAD `4bdb759` plus exactly the files to commit. `scripts/check.sh` exit 0: TypeScript 91 pass; Rust 381 pass, 0 fail, 7 ignored; browser build 6 pass; web page builds; claims ok.
A first attempt stopped at the type check: `pnpm install --offline` lacked one locked package in this computer's cache. The packages were then copied from the working folder (they match the lockfile), so a fresh `pnpm install` was not tested.
`pnpm demo --recorded` ran beside the live demo and did not replace its page.
Changed since: this file, the other two evidence files, and one line of the viewer's README.
