<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-009 (issuer approval with ML-DSA)
Lead, 2026-12-28, times in UTC. Written code reviewed by two separate passes: `REVIEW-SECURITY.md`, `REVIEW-SPEC.md`.

| What | Result |
|---|---|
| Tests before the code | 53 written, 52 failing (`RED.md`), locked in `tests.lock` |
| `scripts/check.sh` on the final code | exit 0: TypeScript 164 pass, Rust 381 pass (7 ignored), browser build 6 pass, page builds, claims ok |
| `pnpm --filter ./web test:browser` | exit 0, 21 checks |
| ML-DSA recording, 06:47 to 06:52 | exit 0. Contract `CBZQIKIJN2YSD6CWCLSIAV3UHPFD7NIHKH6PLAXWBQ3MZVZSFFWPR4AV`; three payments and an unwrap accepted; 12 refused (8 as before, 4 new); one rule with only the ML-DSA signer at the start and the end |
| `pnpm demo --quantum-issuer` | ran to the end and served its page. In Chrome: key 1 opens 1 of 3, key 2 opens 0; neither key kept in the page or sent; live read matches |
| Default run on the final code | exit 0, 8 refused as before |
| Engine Wasm | sha256 unchanged, `97cf01e5…2db265` |
| Locks of CSK-006 and CSK-009 | intact |

Cost of one payment, ed25519 (27 December recording) against ML-DSA-65 (28 December recording), two separate runs:

| | Instructions | Transaction bytes | Fee, stroops |
|---|---|---|---|
| No auditor | 35,175,866 / 38,657,650 | 7,736 / 13,320 | 41,125 / 53,579 |
| One auditor | 44,541,739 / 48,043,463 | 10,400 / 15,984 | 51,256 / 63,717 |

Failures on the way:
- The first full check failed in `recorded_version_1_payments_still_verify`: the shared build folder held a test program built from a deleted copy of the kit, with that path compiled in. After a rebuild from this copy it passed.
- One default run stopped because testnet never included a transaction. The runner now offers a higher maximum fee and sends the same transaction again; four tests cover this. Later runs passed, which does not prove that a drop can no longer happen.

Changed existing tests: `options.test.ts` (new field in two expected objects); `net.test.ts` and `web/test/model.test.ts` (additions only).

Not done: rebuilding pq-kit's Wasm from source (trusted by hash), Firefox, Safari, a real phone, a screen reader. The reviews were not done by an outside cryptographer.
A green result here does not establish that the proofs, pq-kit or OpenZeppelin's account are sound, and does not make the amounts quantum-resistant.
