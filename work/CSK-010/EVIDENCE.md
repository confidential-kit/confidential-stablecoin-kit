<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-010 (send a payment from the page)
Lead, 2026-12-28, times in UTC. Written code reviewed by two separate passes: `REVIEW-SECURITY.md`, `REVIEW-SPEC.md`. Their findings were fixed or recorded in `API.md` before the runs below.

| What | Result |
|---|---|
| Tests before the code | 78 written, 78 failing (`RED.md`), locked in `tests.lock` |
| `scripts/check.sh` on the final code, 08:05 to 08:07 | exit 0: TypeScript 271 pass, Rust 381 pass (7 ignored), browser build 6 pass, page builds, claims ok |
| `pnpm --filter ./web test:browser` | exit 0, 49 checks |
| Locks of all tickets | intact |
| `pnpm demo` from a clean clone with these commits (packages and Rust build folder copied, not fetched) | ran to the end and served its page |

Payments sent through that page in Chrome, contract `CCDTDCCY55IM25OWKKVTE47FOK54SMOQONMJ3TGJZKY62VE5OIVYEGJ7`:

| Action | Result | Seconds | Transaction |
|---|---|---|---|
| 12.5, no auditor | accepted | 13.8 | `9fcfca9bbd4b32333f2c699f26952da2d8f9375bc11c92efa9a155fb9f1eb1cd` |
| 20, auditor 1 not allowed | refused by the contract | 14.7 | `01840d6fb77e7e9c1024379baa553e4095edd54bbbec926fec59ffd57ca16a44` |
| allow auditor 1, then 20 | accepted | 22.3 | `0fba692b43968a00d67d914bff862d0616ad99e2e8379bff24383a2c02c2349d` |
| remove auditor 1, then 7 | refused by the contract | 13.2 | `6927568652a075b180c864a40e3a2ad8cf282a58739dedbd7c126d035affaed1` |
| 90,000 | refused by the issuer, nothing signed or sent | 33.0 | none |

After these, auditor 1's key opened 2 of 5 payments and auditor 2's key none. "Read from testnet" matched all 5. No auditor key was in the page's storage, address or traffic, and no Stellar secret key was in the traffic. The page contacted only its own address and testnet, with no console errors.

With `--quantum-issuer`, through the API, contract `CAKQ4ZTGKRDLCSLYSLIMHQDWJTC3P7TDPUBVJNGCD6TT6EZK3NEWMWCF`: accepted `31631bfd08171de5cc36505897c9658d3446035a757d064bbf4c4883f9799a43` and, naming an allowed auditor, `543745291acbacb032686c88119a26f24d8e080e50b46b104ddba070046d44bf`; refused by the contract `84552f5e013895c3700a690e84db2eaf4903aade705a691296522823dab34a74`; over balance refused by the issuer. SIGTERM ended the program.

Failures on the way: one early demo run stopped on a testnet RPC error. Reads are now tried again; two later runs of the final code went through, which does not prove that it can no longer happen.

Not done: a real testnet outage during a payment (timeouts, a missed payment and unknown outcomes are tested with fakes); 255 waiting payments, a frozen or a paused contract; a fresh package install and Rust build on another computer; Firefox, Safari, a real phone, a screen reader. The reviews were not done by an outside cryptographer.
A green result here does not establish that the proofs are sound, or that the session is safe from other programs on the same computer (see Limits in the README).
