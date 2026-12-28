# confidential-viewer: MVP plan

> Written for the separate project on 2026-11-08. Its web app and screenshots are not in this kit. The command line tool is now in `packages/viewer`, its fixtures in `fixtures/confidential-viewer`.

<!-- SPDX-License-Identifier: Apache-2.0 -->

Written 2026-11-08 at the start of the MVP run. Tags: [P] measured or read that day, [I] inference, [E] estimate, [U] unverified.

**Gate G-ZK applies to everything below.** On-chain proofs for OZ `stellar-confidential` v0.8.0 are not zero-knowledge (the on-chain verifier implements only the non-ZK UltraHonk flavour; OZ audit finding CR-03). Amounts are encrypted from the public, not private. Testnet only, demo only, unaudited.

## 1. Current state (start of run, 2026-11-08) [P]

- Scaffold from 2026-10-31: types, schemas, banner, CLI skeleton, `planSeam`, recovery-window helpers, books CSV writers, package seal/scope checks. 40 tests.
- Every pipeline step a demo needs throws `NotImplemented`: decoder (CV-004), crypto backend and conformance (CV-005), RPC source (CV-006), replay (CV-010), books export (CV-020), journal (CV-021), disclosure build/verify (CV-031/032).
- No testnet confidential token with events inside the RPC window was known (SPEC 4.3: aguilar1x's demo token had none on 2026-10-31).
- The pinned SDK (`brozorec/stellar-confidential-token-sdk@aad1706`) had never installed: the scaffold's attempt failed on a slow link.
- A previous MVP run cloned OZ `stellar-contracts` at `ddc327e` (v0.8.0) into `.tools/` and then stopped. Nothing else was left.

## 2. MVP definition: what an investor sees in 3 to 5 minutes

A **local-first web app** (`web/`) running on the presenter's laptop, fed by data that a script captured from a **real OZ v0.8.0 confidential token that this project deployed to testnet with throwaway keys**:

1. **The problem, live.** The token's on-chain events are listed as the public sees them. Transfer amounts show as **Unknown** with the reason "no viewing key". Deposits and withdrawals show their amounts, because those are public on chain. The G-ZK notice is at the top of every screen.
2. **Load your own viewing key.** The presenter picks the holder's throwaway viewing-key file. The key is used only in the browser tab and nothing is uploaded. The timeline reconstructs: transfer amounts are decrypted, and the spendable and receiving balances are shown after each event. The final openings are checked against the on-chain commitments read at a recorded ledger, giving a pass or fail mark.
3. **Unknown stays unknown.** A "drop history before ledger N" control replays from a truncated log. Amounts that can no longer be derived turn to **Unknown** with the reason "missing history". They are not zeroed or guessed.
4. **Books.** books.csv, events.csv (activity-ledger format), unknown.csv and manifest.json are generated in the browser from the reconstructed timeline and downloaded.
5. **Selective disclosure.** A package built by the CLI holds a real D-recipient proof over one transfer, bound to an accountant's request key. The UI shows the statements, the limitations that cannot be removed, and the recipient-side verification transcript from the CLI run. It re-checks the package's SHA-256 integrity in the browser, and a "tamper with the package" button shows integrity verification failing.

Every number carries its source: "testnet capture, ledger N, date", "decrypted in this browser", or "CLI run, date".

## 3. Surface choice

**Web app only** (`web/`, Vite + React + TypeScript strict + Tailwind v4, static `dist/`). The value is interactive: you load a key and watch unknown amounts become known. A docs site would add little at MVP: README, SPEC and DEMO.md cover the CLI. The CLI (`cvw`) stays the developer surface, and the web app imports the same `src/` modules, so the browser and the CLI run the same replay code.

## 4. Tasks this run

| # | Ticket(s) | Work |
|---|---|---|
| 1 | CV-005 | Install the pinned SDK as a git dependency. Write the `CryptoBackend` adapter as thin calls into SDK `crypto/`, and `runConformance` over OZ's 18 vectors. The viewer refuses a backend that fails any vector. |
| 2 | CV-004 | Real decoder for the v0.8.0 event wire format, confirmed against real captured testnet events |
| 3 | CV-015 (+CV-016 scope) | `scripts/testnet-scenario.ts`: build the OZ v0.8.0 examples to wasm, deploy verifier, auditor, factory, allowlist and compliant token to **testnet**, using throwaway keys generated at run time and funded by friendbot. Run register, deposit, merge, transfer, withdraw and transfer back with real UltraHonk proofs from the SDK. Capture the EventLog, the on-chain commitments and the ground-truth amounts. Keys go only to `.demo-keys/` (mode 0600, git-ignored), never to fixtures. |
| 4 | CV-006 | RPC `getEvents` source with pagination, retention-gap reporting and retries (fake-fetch tests) |
| 5 | CV-010, CV-013, CV-014 | Replay per SPEC 8 (known or unknown amounts, consistency check), with a scenario corpus on a toy test-only backend plus the real testnet fixture |
| 6 | CV-020, CV-021 | Books export (CSV + manifest), journal with a manual price CSV |
| 7 | CV-031..034 (D-recipient) | `disclose request-keygen / build / verify` via SDK disclosure, with ZK-mode proofs bound to `(P_R, nu)`. Verification re-resolves the event from the captured log or RPC. |
| 8 | CV-001, CV-002, CV-046 | CLI wired for the commands above, banner on every output, label test |
| 9 | surface | `web/` app plus `pnpm demo:data`, which builds `web/public/demo-data.json` from fixtures with provenance |
| 10 | docs | DEMO.md, PITCH.md, DEPLOY.md, README status table, TASKS statuses |

## 5. Explicitly left out (and why)

- **Archive / indexer client (CV-007, CV-008) and lake source.** The demo token is younger than the RPC window. History older than about 7 days needs an archive. The CLI reports this as a gap, and it stays a TODO with the ticket named.
- **`keys derive-vk` from a Stellar signing root (CV-011).** The demo uses throwaway SDK-generated keys. Derivation from a wallet signature needs a wallet signer and careful handling of S-keys, so it is out of MVP.
- **D-sender, spender-side flows, D-balance and aggregate statements (CV-035).** The SDK does not implement D-balance or aggregate. D-sender is supported by the SDK but not needed for the 5-minute story, so it stays a ticket.
- **Proof verification in the browser.** bb.js needs cross-origin isolation and about 30 MB of wasm. Verification runs in the CLI and the web app shows the recorded transcript, labelled as such. Integrity (SHA-256) is re-checked live.
- **Hosting, npm publishing, a hosted variant.** Hosting comes later (DEPLOY.md). The hosted variant is closed by G-LEGAL.
- **Mainnet.** Closed by G-VALUE. The tool refuses non-testnet input.

## 6. Risks for this run

- Slow and flaky network: the scaffold measured about 20 KiB/s, and this run saw 13 to 340 KiB/s with npm tarball timeouts. Mitigation: retries, reuse of caches.
- Testnet resource limits for the UltraHonk verification call [U]. If the transaction does not fit, the scenario stops and records the error. The UI then shows "not yet available" for the holder view instead of anything synthetic.
- Proving time on 4 cores [U]: register, transfer and withdraw each need one UltraHonk proof.

## 7. What changed during the run (2026-11-08) [P]

The plan above assumed the pinned SDK and the OZ contracts could be built on this machine. They could not. Running third-party code was not permitted there:

- `pnpm install` inside the cloned SDK (`.tools/sdk-brozorec`): refused. A retry with `--ignore-scripts` ran, but the npm tarball fetches then timed out (`ETIMEDOUT`, 31 retries).
- `pnpm add github:brozorec/stellar-confidential-token-sdk#aad1706…` (the pinned git dependency, decision D1): refused.
- `cargo build` of the OZ v0.8.0 confidential examples: the first attempt failed because the repo's `rust-toolchain.toml` asked rustup to install `rust-analyzer`, which conflicted with the installed binary. Both retries (`RUSTUP_TOOLCHAIN=stable`, `cargo +stable`) were refused.

Workarounds that would have gone around those refusals were not attempted. Here is what changed as a result.

| Plan item | Outcome |
|---|---|
| 1 CV-005 backend + 18 vectors | **Blocked.** No backend is installed. The 18 vector files are cached and pass their SHA-256 check (`cvw fixtures verify`). `loadOzSdkBackend` and `runConformance` still throw `NotImplemented(CV-005)`. The CLI refuses a viewing key with `E_BACKEND_NONCONFORMANT`. |
| 3 CV-015 own testnet token | **Blocked** (contract build refused). **Replaced by real third-party data:** scanning testnet `getEvents` for the confidential-token symbols found four OpenZeppelin `stellar-confidential` tokens deployed by others between 2026-11-02 and 2026-11-05, each with its whole history (constructor events included) still inside the RPC window. They were captured read-only into `fixtures/testnet/` with provenance. No keys of any holder are known, so nothing is decrypted. |
| 2 CV-004 decoder | Done, confirmed against 866 real balance events: every one decodes with a strict layout check. |
| 4 CV-006 RPC source | Done, and used for the captures. |
| 5 CV-010/013/014 replay | Done. Without a key the replay shows public amounts and amounts **derived** from public data alone (register at zero, deposits, merges, withdrawals). Everything that needs the key stays `unknown(no_viewing_key)`. The key path is tested on a test-only toy backend. |
| 6 CV-020/021 books | Done. |
| 7 CV-031/032 disclosure | **Partial.** Packages hold `chain_public` statements (deposit, withdraw, clawback amounts) and are verified against chain data. `zk_disclosure` (D-recipient/D-sender) needs CV-005. Packages say so in a limitation, and the verifier fails closed on any zk statement. |
| 8 CLI | Done: `sync`, `decode`, `timeline`, `export`, `disclose build`, `disclose verify`. `keys derive-vk` (CV-011) and `disclose request-keygen` (CV-033) exit 3 with their tickets. |
| 9 web app | Done (`web/`). Decrypt and transfer-proof panels show NOT YET AVAILABLE with ticket ids. Nothing is mocked. |

The demo in section 2 changes as follows. Steps 1, 3, 4 and 5 run on real testnet data with the public-statement scope above. Step 2 (load your own key, decrypt, check against the commitments) shows "not available in this build" (CV-005), not a simulation. To unblock it, the user approves running the pinned SDK (install and import) and building the OZ contracts. Then CV-005 and CV-015 proceed as planned in section 4.

## 8. Fix pass after independent audit (2026-11-08) [P]

| Audit finding | Outcome |
|---|---|
| Horizontal page scroll at 375px (medium) | **Fixed.** Cause: the gate badges carry absolutely positioned `sr-only` text; the badge strip, nav strip and table scroller were not positioned, so that text escaped their overflow clip and widened the sticky header (468 px) and, in tables, the page. Fix: `relative` on the three header strips (`web/src/ui/kit/AppShell.tsx`) and on the table scroller (`DataTable.tsx`). A second overflow, a long unbroken address in the Timeline warning list after cutting history (586 px), is fixed with `min-w-0 break-words`. Re-measured: `scrollWidth == innerWidth` on all five views at 375, 360 and 320 px, dark and light, plus the history-cut, books-download and disclosure (as built, tampered, re-sealed) states at 375 px. |
| Footer says "nothing leaves this browser" (low) | **Fixed.** Footer now names the one optional `getHealth` call on the Evidence page. The browser made no external request in the Playwright run until that button is pressed. |
| Stray 404 (low) | **Fixed** (most likely the missing favicon): `index.html` now has an inline data-URI icon. Console errors and failed responses: none across all views, both themes, both widths. |
| "683 of 866" denominator (low) | **Fixed.** The Overview figure, `DEMO.md` and `PITCH.md` now say 683 transfers of 866 decoded balance events, and that the rest are registrations, merges, deposits and withdrawals. |
| Core value (decrypt with a viewing key) not built (medium) | **Not fixable in this pass.** Still CV-005 and CV-015, blocked on user approval to run the pinned SDK and build the OZ contracts. Unchanged and labelled in the UI, README, DEMO and PITCH. |
| Evidence window degrades after 2026-11-09, 1.39 MB bundle (low) | Unchanged. Live steps stay optional in the demo script. Bundle size is accepted for a static demo. |

Screenshots (not copied into this kit) were retaken on 2026-11-08 (dark and light at 1440 px, plus `*-375-*` at 375 px full page) with Playwright and system Chrome. Not run: `pnpm audit` (hangs on the network here) and supply-chain, constant-time and zeroize checks.
