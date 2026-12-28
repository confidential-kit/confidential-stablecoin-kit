<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-009: the issuer approves payments with a quantum-resistant signature
Tier: A (key path)        Milestone: hackathon entry        Date: 2026-12-28
Approved by the user: 2026-12-28 ("yes", to this contract and to installing `@noble/post-quantum` 0.7.1 and `@noble/hashes` 2.4.0 with their dependencies)
Signed off by the user: 2026-12-28 ("yes, i approve"), for the quantum-resistant issuer approval with the limits put to them: only the issuer's approval is quantum-resistant; programs on the same computer can use the demo's test accounts while it runs; the reviews were done by AI agents.

## Goal
On testnet, the issuer approves registrations, payments and unwraps from a smart account whose only signer is an ML-DSA-65 key (FIPS 204). The engine contract does not change: it already asks an address for approval, and that address may be a contract account.

## Design
1. **Account.** The runner creates an OpenZeppelin smart account (stellar-accounts 0.8.0) from the Wasm that `pq-kit` already put on testnet (sha256 `f83ced64…8072`). Its one default rule has one signer: `pq-kit`'s ML-DSA verifier `CC3EHXEG…ZOXZ2` with the key's 33-byte commitment. No ed25519 key can approve for it.
2. **Engine.** The wrapper's constructor gets that account as `issuer`. No `ce-*` crate changes; the contract Wasm hash stays `97cf01e5…2db265`.
3. **Signing.** Before signing, the runner makes the checks it makes today (contract, function, approved hash, no sub-calls). Then it signs OpenZeppelin's digest with ML-DSA.
4. **Code reuse.** `mldsa.ts` and the needed part of `oz.ts` are copied from `pq-kit` (Apache-2.0) into `packages/engine-testnet/pq/`, with source commit and hashes. Signing is `@noble/post-quantum` 0.7.1; we write no cryptography.
5. **Switch.** `--quantum-issuer` turns it on. Without it the runner behaves as today, so this step can be dropped without touching the rest.
6. **Record.** The run is saved as its own recording. The page's Issuer view and "How it works" say which kind of signature approved the payments.
7. **Credit.** The README names `pq-kit` with a link, under "Built before the hackathon".

## Acceptance criteria
- [ ] One full testnet run with the ML-DSA issuer: registrations, three payments (one naming an auditor) and an unwrap succeed; the existing eight refusals still hold.
- [ ] The issuer on chain is the smart account, and its rule holds only the ML-DSA signer (read back from the contract).
- [ ] Engine Wasm hash unchanged; all existing tests pass; `work/CSK-006/tests.lock` intact.
- [ ] Cost of an approved payment with ML-DSA is recorded next to the ed25519 one, measured, not predicted.
- [ ] The ML-DSA seed is made at run time, kept in memory, and never written, logged or put in the recording.
- [ ] README and page state the limits below.

## Refusal tests (written before the code)
| Case | Expected |
|---|---|
| Payment approved with another ML-DSA key | refused on chain, no amount moves |
| One bit of the ML-DSA signature flipped | refused on chain |
| Approval signed for another payment's hash | refused on chain |
| Issuer entry signed with an ed25519 key | refused on chain |
| Runner asked to sign for another contract, function, hash or sub-call | the runner refuses to sign (unit test) |

## What we may say, and may not
- May: "The issuer can approve payments with a quantum-resistant signature (ML-DSA)."
- May not: "quantum-safe payments", "quantum-safe amounts".
- Limits to state: the amounts use elliptic-curve encryption, so a future quantum computer could read recorded ones. Payer, auditor and admin accounts, transaction fees and the network itself still use ed25519. `pq-kit`, its verifier and this kit are unaudited.

## Needs the user's approval
- This contract.
- Installing `@noble/post-quantum` 0.7.1 and `@noble/hashes` 2.4.0, with their own dependencies, from npm. `pq-kit` already pins the same versions.

## Out of scope
Quantum-resistant encryption of amounts, payer or auditor accounts, key rotation, hybrid rules, mainnet.

## Lead decisions after the tests were written (2026-12-28)
- `test/options.test.ts` compares the whole options object in two tests. Their expected values get `quantumIssuer: false` and nothing else. This is an exception to "all existing tests pass" unchanged; it is listed in EVIDENCE.
- Without `--out`, a `--quantum-issuer` run is recorded in `fixtures/confidential-engine/testnet-run-ml-dsa/`. It never writes to `testnet-run-v2/`.
- `pnpm demo --quantum-issuer` passes the switch on. The default demo and the page's committed recording stay as they are.

## Lead decisions after the reviews (2026-12-28)
- Without the switch the runner is no longer exactly "as today", on purpose. A default testnet run failed because testnet never included a transaction that offered the minimum fee and was sent once. The runner now offers up to 1,000,000 stroops for inclusion and sends the same signed transaction again until it lands. It also checks its output and run file for whole secret keys, in both modes.
- The page says which signature approved the payments for every recording, also the ed25519 one (design item 6). This replaces the earlier note that the page stays as it is.
- `net.test.ts` and `web/test/model.test.ts` got added tests; nothing in them was removed or loosened.
- `signIssuerEntry` accepts the two address credential kinds (`Address` and `AddressV2`, which testnet returns today) and refuses every other kind.
