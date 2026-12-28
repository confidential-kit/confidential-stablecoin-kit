<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-009 security review
Reviewer: agent, fresh context, 2026-12-28. Read-only: source, saved run, testnet RPC reads. Not an audit.

**Result: no blocker in the code. Three things to fix before the ticket closes (S1 to S3); seven notes.** Nothing was found that accepts an invalid approval.

## Should fix
**S1. The saved full check is red.** `work/CSK-009/logs/check.log:259-271`: `recorded_version_1_payments_still_verify` fails with file not found. The fixture is present. `target` in this copy is a link to the parent's `target`, and the test program `auditor_transfer-f8864b58bce6cc29` has the path of a deleted checkout compiled in (`(a temporary folder)`). So this is most likely an old build, not this change. `cargo test` stopped there, so later Rust tests and steps did not run. Fix: run the whole check again with its own target folder (`CARGO_TARGET_DIR`), and record that run.

**S2. The limits leave out the asset's own issuer.** `README.md:83` and `web/src/views/How.tsx:36` list payer, auditor and admin accounts as ed25519. With `--quantum-issuer` the account that issues DUSD is a separate ed25519 account (`run.ts:550,567`; `parties.asset_issuer` in the recording). Whoever held that key could create DUSD. A reader will take "the issuer" to mean that account. Fix: add "the account that issues DUSD" to both lists.

**S3. The default testnet run did not finish.** `work/CSK-009/logs/run-default.log` ends after the wrapper was deployed, with `timeout waiting for f20e5e7f…f66d5f9`. RPC and Horizon do not know that transaction, so it was sent but, as far as they show, never included in a ledger. The runner waits 60 seconds (`run.ts:167-174`), while transactions stay valid for 120. The wait limit is the same as in the parent. A testnet drop is likely but not shown. No default run has got as far as an issuer approval with this code. Fix: run it again to the end and record it.

## Notes
- **N1. "Signature from another payment" is not told apart on chain.** It gives the same error as the flipped bit, `Error(Crypto, InvalidInput)`. The chain shows the issuer's public key and a signature that does not verify for this payment; that it was valid for the other payment rests on `pq/refusals.ts:37-48`. Fix: check it with `verifyLocal` against the other payment's digest before sending, and record that payment's context hash.
- **N2. One issuer approval is missing from `issuer_log`.** The 60 DUSD payment is approved and signed (`run.ts:838-845`) but not logged. Its signature is public in the refused transaction. Its payload is not, it needs Alice's approval, and its `from_version` is stale after the first payment. Fix: log it as "approved, never sent".
- **N3. The 13-secret check is narrow** (`run.ts:1094-1102`). It runs only with `--quantum-issuer`, and after the transactions are sent. It looks at the record only, not at console output, errors or transactions. It does not look for the expanded ML-DSA secret key, base64 inside a longer value, or byte lists. `seed.fill(0)` clears the seed only: the signer keeps its secret key until exit, and a failed run clears nothing. Fix: run it in both modes, and add the expanded key.
- **N4. Newer credential kinds are signed.** `signIssuerEntry` signed `AddressV2` and `AddressWithDelegates` entries (tried offline, empty delegate list, right call). The call is still checked, and this account never uses delegates. Fix: accept only the kind that the runner expects.
- **N5. The rule is a Default rule.** The ML-DSA key could later add another signer, also an ed25519 one. The runner never signs such a call, and reads the rule once, after creation. Fix: read it again at the end of the run.
- **N6. The account's Wasm is trusted by hash.** The link from `f83ced64` to pq-kit's source was not rebuilt here.
- **N7. `pq/chain.ts` and `pq/refusals.ts` have no unit tests.** Only the testnet run covers them.

## Answers
1. **Who can approve.** Only the ML-DSA key. The constructor adds one rule. Every function that changes rules, signers or policies, and `execute`, asks for the account's own approval (`smart_account/mod.rs`). The deployer has no role. The Wasm on chain exports no upgrade or admin function and does not import the host's upgrade functions. The read-back is enough for this Wasm: one rule, Default, no expiry, no policy, one external signer with our key. `Config` is written only in the wrapper's constructor. Read today: count 1, next rule id 1, next signer id 1, so nothing was added since.
2. **Signing path.** All issuer approvals go through `cosignEntry` or `badApprovals`, and both use `signIssuerEntry` when the switch is on. Altered inputs (`execute`, `add_signer`, another function, source credentials) were refused with the key unused. On the default path the ledger number is now fetched before the check; the check still comes before the signature, so this does not matter.
3. **Copied files.** Same logic. The diff is removed functions, the header and one import; source hashes match. No hand-written cryptography. Signing uses fresh randomness (`extraEntropy` not set, so `randomBytes(32)`). Package hashes match pq-kit's lockfile.
4. **Secrets.** No path found by which the seed reaches a file, log or error. No Stellar secret key in the recording, logs or source. See N3.
5. **The four refusals.** Read from RPC, and the signatures checked again offline:

| Case | Cause on chain | Checked offline |
|---|---|---|
| Another key | verifier returned false, #3003 | valid signature, but not the issuer's key |
| One bit flipped | ML-DSA check failed in the host | valid again when the bit is flipped back |
| Another payment | ML-DSA check failed in the host | issuer's key, not valid for this payment (N1) |
| ed25519 | #3002, before any verifier call | valid ed25519 signature, signer not in the rule |

   All approvals in the successful transactions verify with the issuer's key.
6. **Wasm.** The account's hash is fixed at creation. The verifier's hash is checked before the run and matches. Neither imports an upgrade function, so neither can be upgraded.
7. **Claims.** Approval only, amounts, fees, network and unaudited are stated on both README and page; the cost figures match the recordings. Gap: S2.

## Not checked
A completed default run (S3), the page in a browser, a rebuild of any Wasm, `cargo audit` or npm advisories, timing of `@noble/post-quantum`, OpenZeppelin's code beyond the smart account files, and the engine's proof.
