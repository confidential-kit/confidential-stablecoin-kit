<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-008: one web app for payer, public, auditor and issuer
Tier: C        Milestone: hackathon entry (part of M14)        Date: 2026-12-27
Plan steps 6 and 7, approved with the plan. Any deploy needs the user's separate approval.

## Goal
In under a minute, a visitor sees one list of real testnet payments as four parties see it, and an auditor with a key opens only the payments that name them.

## What it shows
1. **Payments (landing view).** One list, one switch: Public, Payer, Auditor, Issuer. Switching changes what is readable: the public sees "Encrypted", the named auditor's payment opens for the auditor and the others stay closed, the issuer sees every amount. Refused payments are in the list with their reason, including the one naming a revoked auditor. Every row links to the transaction.
2. **Open as auditor.** Load a key file or paste a key; the page opens payments with the `ce-web` module in the browser. The key stays in page memory: never stored, sent, logged or put in a URL, and cleared by a button and on leaving the page. The page says whether the auditor named on the payment is the address of the loaded key, whose registered key is read from the contract or from the recorded run. Results: opened; not named; named but cannot be opened (wrong key, or a part of the amount is out of range). CSV export of opened payments, made in the browser.
3. **Payment data** comes from the recorded run `fixtures/confidential-engine/testnet-run-v2/latest.json`, labelled as recorded, or read live from the contract's events on testnet when they are still available. Live failure falls back to the recording and says so.
4. **How it works and limits.** The issuer sees every amount; the payer chooses the auditor, so this is disclosure and not supervision; the named auditor is public; a revoke affects future payments only; unaudited; testnet only. Costs with and without an auditor.

## Demo command
`pnpm demo` from a clean checkout: builds what is needed, makes one fresh testnet run with throwaway keys, writes the two auditor keys to `.demo-keys/` (git-ignored) so that a person can load them in the page, and serves the app. `pnpm demo --recorded` skips the network and shows the recording. Without `--demo-keys` the testnet runner still discards every key.

## Acceptance criteria
- [ ] The four views work from the recorded run with no network. Every figure carries its source.
- [ ] With a key made by the demo command, the right payment opens in the browser with the exact amount; the second auditor's key opens nothing; a holder key or a malformed file gives a plain error.
- [ ] The key does not appear in local storage, session storage, cookies, the URL, the console or any network request (checked in a browser test).
- [ ] The CSV holds only opened payments, and cells cannot start a spreadsheet formula.
- [ ] Works at 375 px and 1440 px, light and dark, with keyboard only; no horizontal page scroll; no console errors.
- [ ] Copy follows `docs/design/DESIGN.md` section 12 and the G-ZK wording.
- [ ] `web` is part of `pnpm check` (types) and builds offline once dependencies are installed.

## Gates touched
G-LEGAL: keys and decryption stay on the auditor's machine; no hosted decryption. G-SECRETS: demo keys are made at run time, only in `.demo-keys/`, only when asked for. G-ZK: exact wording. G-VALUE: testnet only.

## Reuse
The kit design components and view code of `../confidential-engine/web` (written before the hackathon; listed as earlier work in the README).

## Out of scope
Making payments from the browser, wallets, accounts, hosting, the OZ viewer views, quantum-safe approval.

## Lead notes (2026-12-28)
- The page does not compare the loaded key with the auditor's registered key: the browser module has no public-key export, and curve code in the page is not allowed. It says what the key file claims, and says "Opened" only when decryption works. A holder key pasted as hex therefore gives "this key does not open it", not a special error.
- A demo page keeps the G-ZK sentence in the footer; on a phone the fourth header badge needs a sideways scroll.
