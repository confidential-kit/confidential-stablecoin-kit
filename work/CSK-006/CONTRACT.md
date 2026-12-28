<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-006: the payer picks the auditor, per payment
Tier: A        Milestone: hackathon entry (engine interface v2)        Date: 2026-12-27
Approved by the user: 2026-12-27 ("approved, start on the tests and proof code")
Signed off by the user: 2026-12-28 ("signed off,"), including the two deviations from the browser criterion listed at the end of EVIDENCE.md: the browser test opens payments made during the test, not a recorded one; and asking the browser build for randomness fails at link time, with no permanent test.

## Goal
A company can let a named auditor open some of its confidential payments and not others, and can stop doing so for future payments. The chain checks that the auditor's copy holds the same amount as the payment itself.

## Design (normative text: `docs/confidential-engine/SPEC.md` section 14)
1. **Register.** An auditor registers a key for its own account and proves it holds the secret. One key per auditor in this version.
2. **Grant / revoke.** A registered company grants or revokes an auditor for its own account. Revoke works even while the contract is paused.
3. **Pay.** A payment names one granted auditor, or none. Naming an auditor who is not granted, or was revoked before the payment lands, is refused.
4. **Proof.** With an auditor, each 16-bit part of the amount gets one more encrypted copy and two more checked equations. The format was already reserved in SPEC 3.2 and 3.3. Payments without an auditor keep today's ciphertext and proof bytes.
5. **Issuer approval.** The hash the issuer signs also covers the auditor's address when there is one.
6. **Open.** The auditor decrypts with its own key, on its own machine or in the browser, using the engine's existing Rust code compiled for the browser.

## Acceptance criteria
- [ ] `register_auditor`, `auditor_info`, `grant_auditor`, `revoke_auditor`, `is_auditor_granted` and three events work as in SPEC 14.
- [ ] A payment with a granted auditor verifies; that auditor recovers the exact amount; another auditor's key recovers nothing.
- [ ] A payment without an auditor behaves as before: 1,280 B ciphertexts, 1,664 B proof, unchanged context hash. All 45 existing engine tests still pass; any test edited only for the new field is listed in EVIDENCE.
- [ ] `interface version` becomes 2. The recorded 2026-11-08 run stays byte-identical and labelled as version 1.
- [ ] The Python reference generates a context-hash vector with an auditor, and the Rust code matches it.
- [ ] A browser build opens a recorded payment with a test key generated in that test. Asking it for randomness fails.
- [ ] Contract builds; a testnet simulation of an audited payment stays under the 400M instruction limit. The figure is recorded, not predicted.

## Refusal tests (written before the code)
| Case | Expected |
|---|---|
| Auditor registers with a proof made for another account or key | `ProofInvalid` |
| Auditor registers twice / identity key | `AuditorAlreadyRegistered` / `PointNotOnCurve` |
| Payment names an unregistered / never granted / revoked auditor | `AuditorNotRegistered` / `AuditorNotGranted` / `AuditorNotGranted` |
| Company B's payment uses company A's grant | `AuditorNotGranted` |
| Auditor's copy holds a different amount, in each of the 4 parts | `ProofInvalid` |
| Copy encrypted to a different auditor's key than the one named | `ProofInvalid` |
| Any sampled proof byte changed; each equation's commitment and each response changed | refused |
| Auditor named but copy missing, or copy present with no auditor named | `BadEncoding` |
| Auditor swapped after the issuer signed | issuer authorisation fails |

## Files in scope
`crates/ce-crypto`, `crates/ce-contract`, `crates/ce-client`, new `crates/ce-web`, `Cargo.toml`, `Cargo.lock`, `reference/confidential-engine`, `vectors/confidential-engine`, `docs/confidential-engine/{SPEC,CRYPTO-SPEC}.md`, `packages/engine-testnet/run.ts`.

## Gates touched
- G-CRYPTO: extends the existing DEMO-ONLY proof with equations already in CRYPTO-SPEC 6.1; curve and hash code stays in arkworks and the Soroban host. Stays closed.
- G-ZK: wording unchanged. G-VALUE: testnet only. G-SECRETS: keys made at run time, never written.
- G-LEGAL: local tools only. No hosted decryption; this project never holds an auditor's key.

## Crypto rules covered (ENGINEERING section 6)
C1 (statement struct owns the transcript), C3 (batching weight drawn after the whole proof is absorbed), C4 (new tag for the auditor key proof, in the prefix-free test), C5, C6 (refusal test per new equation and response), C8 (context hash only), C10, C13, C15.

## Dependencies
No new third-party package. `ce-web` turns on the `custom` feature of `getrandom` 0.2.17, already in the lockfile, so that randomness requests fail in the browser build.

## What these checks cannot catch
- A design flaw in the proof. No outside cryptographer has reviewed it, and tests cannot replace that.
- Mutation testing (C6), trapdoor tests (C7), a second implementation of the proof (C8) and fuzzing (C12) are not in this ticket; they stay in M12.
- An auditor who shares what they opened, or a payer who names no auditor when they should.

## Out of scope
Auditor key rotation, more than one auditor per payment, auditors chosen by the receiver, balances shown to auditors, range proofs, quantum-safe amounts, `zk-diff-harness`.

## Lead notes during the build (2026-12-27)
- `interface_version_is_stable` in `crates/ce-contract/src/test.rs` asserts version 1. The approved contract raises the version to 2, so that one number changes. No other existing assertion changes.
- `ConfidentialTransfer` leaves the `auditor` key out when there is none (soroban-sdk 29 omits `None` fields). Readers must accept a missing key.
- `register_auditor` binds `issuer_epoch = 0` (SPEC 14.2), unlike `register_key`, which binds 1.
- A key proof of the wrong length reverts `BadEncoding`. The issuer check returns a refusal, not an error, when key and copy do not match.
- The new vector file needs a step in `scripts/check.sh` (Lead).
- Randomness in the browser build: nothing is registered with `getrandom`, so code that asks for randomness does not link. This is stricter than the run-time failure the criterion describes, and it keeps the module's exports to three. The Implementer saw the link fail with a temporary probe; no permanent test covers it.
- `rust-toolchain.toml` gains the `wasm32-unknown-unknown` target, and `scripts/check.sh` gains the new vectors and the browser test (Lead).
- Files touched beyond the list above, for the review findings: `docs/confidential-engine/{THREAT-MODEL,RISKS,README,TASKS,AUDIT-PLAN}.md`.
