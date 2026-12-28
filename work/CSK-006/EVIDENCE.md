<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-006 (payer-chosen auditor)

Verifier, 2026-12-27 UTC. DEMO-ONLY, testnet only, unaudited. Amounts are encrypted from the public; visible to the issuer; not zero-knowledge.

**Result:** every command below that should pass did pass. Six of the seven acceptance criteria are met as written. Criterion 6 (browser build) departs from its wording in two places, which the user has to accept or reject. All 9 refusal-table rows have a test that passes. The ticket is not marked done.

## Tree

- `HEAD` `4bdb75959dfb0c3c28f60cccd78f996e4d597a71`, uncommitted changes on top.
- SHA-256 of the file manifest (349 files: tracked and untracked, without `work/`): `a9a496cdfdc1cceae5f405b9bc235998b2a5f2fe8de6aff7eba44b256c87c859`. Manifest: `logs/tree-verifier.sha256`. The same before and after the runs.
- Latest source edit: `packages/engine-testnet/run.ts`, 23:00:34 UTC. Testnet run 23:01:34 to 23:05:19 UTC. Verifier runs from 23:06 UTC.

## The check ran in a copy, not in the repo folder

`scripts/check.sh` fails in the repo folder because six untracked test files of an unfinished ticket (CSK-003) do not compile. I did not reproduce that failure. The files stay where they are. The copy was refreshed with:

```
rsync -a --delete --exclude=/target --exclude='/adapters/*/target' --exclude=/.git \
  --exclude=/crates/zkd-cli/src/run_matrix_cell_guard_tests.rs \
  --exclude=/crates/zkd-cli/tests/report_cell_guard.rs \
  --exclude=/crates/zkd-core/tests/cell_input_sha256_parse.rs \
  --exclude=/crates/zkd-core/tests/forgery_pins_loader_hardening.rs \
  --exclude=/crates/zkd-core/tests/forgery_role_enum.rs \
  --exclude=/crates/zkd-report/tests/cell_guard.rs  <repo>/ <scratch>/kit-check/
```

`diff -rq` (without `target`, `.git`, `node_modules`) then showed those six files as the only differences. The copy's `target` folders are links to the repo's build folders, so compiled output from earlier runs was reused; command 2 repeats the engine crates from an empty build folder.

## Commands

| # | Command (with `set -o pipefail`) | Exit | Start (UTC) | Result | Log |
|---|---|---|---|---|---|
| 1 | `CARGO_NET_OFFLINE=true bash scripts/check.sh` (copy) | 0 | 23:06:18 | TypeScript 63 pass; Rust 381 pass, 0 fail, 7 ignored (zk-diff-harness); fmt, clippy `-D warnings`, pins, claims check, vector regeneration and schema, browser test 6 pass, four adapters `cargo check` | `logs/check-verifier.log` |
| 2 | engine crates, empty `CARGO_TARGET_DIR`: clippy `-D warnings`, `cargo test`, browser build and test | 0, 0, 0 | 23:12:20 (ended 23:25:38) | clippy clean; 125 Rust tests pass, 0 fail; browser test 6 pass | `logs/engine-clean-build-verifier.log` |
| 3 | `sha256sum -c work/CSK-006/tests.lock` | 0 | 23:06 | 16 of 16 OK | not kept |
| 4 | `git diff HEAD --quiet -- 'fixtures/confidential-engine/testnet-run/*.json'` | 0 | 23:06 | no difference; the folder's only change is a new `README.md` labelling version 1 | not kept |
| 5 | `stellar contract build --package sik-ce-contract --profile release-wasm` into an empty target folder (CLI 25.2.0, rustc 1.97.1) | 0 | 23:08 | SHA-256 `97cf01e5…2db265`, 62,324 B | `logs/wasm-rebuild-verifier.log` |
| 6 | `node rpc-verifier.mjs` (read only: `getTransaction`, `getEvents`, `getLedgerEntries`) | 0 | 23:07 | see "Testnet" | `logs/rpc-verifier.log` |
| 7 | `python3 -I secrets-scan-verifier.py` and an ed25519 seed check | 0 | 23:10 | no secret found, see "Testnet" | `logs/secrets-scan-verifier.log` |
| 8 | randomness probe in a second copy: `cargo build --target wasm32-unknown-unknown --profile release-wasm -p sik-ce-web` with one added call to `getrandom` | 101, as expected | 23:10 | does not link: `undefined symbol: __getrandom_custom` | `logs/random-probe-verifier.log` |

Wasm hash: `target/wasm32v1-none/release-wasm/sik_ce_contract.wasm` in the repo, the clean rebuild (5), `latest.json` `wasm.sha256` and the contract instance on the ledger are all `97cf01e5af550d270a334eae07d5b220bfad73653d50fe2cae52bbf1a32db265`.

`logs/` is ignored by git (`.gitignore`), so the logs will not be committed with this file.

## Acceptance criteria

| # | Criterion | Verdict | Shown by |
|---|---|---|---|
| 1 | `register_auditor`, `auditor_info`, `grant_auditor`, `revoke_auditor`, `is_auditor_granted` and three events work as in SPEC 14 | Met | `register_auditor_stores_the_key_and_gives_no_access`, `an_auditor_registers_once`, `register_auditor_refuses_bad_keys_and_proofs`, `register_auditor_needs_the_auditors_signature`, `register_auditor_is_blocked_while_paused`, `grant_and_revoke`, `granting_twice_keeps_the_first_ledger`, `grant_refusals`, `grant_and_revoke_need_the_accounts_signature`, `revoke_works_while_paused_or_frozen`, `auditor_error_codes`; testnet register `741c7f2a`, grant `428bc06a`, revoke `c9f59019`, and their events |
| 2 | A payment with a granted auditor verifies; that auditor recovers the exact amount; another auditor's key recovers nothing | Met | `audited_payment`, `round_trip_over_boundary_amounts`, `opens_with_the_right_key_only`, browser `another key does not open it`; testnet `2959adea` (accepted on the ledger) |
| 3 | A payment without an auditor behaves as before: 1,280 B, 1,664 B, unchanged context hash; all 45 existing engine tests pass; edits listed | Met | `unaudited_transfer_is_unchanged`, `unaudited_payment_still_works`, `a_grant_does_not_change_unaudited_payments`, `hash_without_auditor_is_the_recorded_version_1_hash`, `recorded_version_1_payments_still_verify`, `transfer_without_an_auditor_is_unchanged`; testnet `2d2c1261` (1,280 B and 1,664 B). The 45 = ce-bench 1, ce-client 15, ce-contract 9, ce-crypto 17, ce-testvectors 3 |
| 4 | `interface version` becomes 2; the 2026-11-08 run stays byte-identical and labelled version 1 | Met | `interface_version_is_2`, `interface_version_is_stable`; command 4 |
| 5 | The Python reference generates a context-hash vector with an auditor and the Rust code matches it | Met | `context_hash_matches_the_python_reference` (`context_hash/transfer_account_auditor`, `..._contract_auditor`); check.sh regenerates the vector and compares it |
| 6 | A browser build opens a recorded payment with a test key generated in that test; asking it for randomness fails | **Departs from the wording** | (a) The browser test opens payments that the `ce` tool makes during the test, not a recorded one. A recorded payment cannot be opened by a key made in the test, and the testnet auditor secrets were discarded. Test `the named auditor opens the exact amount` passes. (b) Randomness: there is no run-time failure and no permanent test. A request does not link at all (command 8). The test `needs nothing from the page and offers only the three calls` shows the module has no imports and three functions |
| 7 | Contract builds; a testnet simulation of an audited payment is under 400M instructions; figure recorded | Met | command 5; simulated 46,375,934, on the ledger 44,541,739 |

## Refusal table

All tests passed in commands 1 and 2.

| Case | Expected | Tests | Testnet |
|---|---|---|---|
| Auditor registers with a proof made for another account or key | `ProofInvalid` | `register_auditor_refuses_bad_keys_and_proofs` (also another operation, another contract) | not run |
| Auditor registers twice / identity key | `AuditorAlreadyRegistered` / `PointNotOnCurve` | `an_auditor_registers_once`; `register_auditor_refuses_bad_keys_and_proofs` | not run |
| Payment names an unregistered / never granted / revoked auditor | `AuditorNotRegistered` / `AuditorNotGranted` / `AuditorNotGranted` | `unregistered_ungranted_and_revoked_auditors_are_refused` | never granted `1cb882a8` #602; revoked `cca6269f` #602; unregistered not run |
| Company B's payment uses company A's grant | `AuditorNotGranted` | `a_grant_counts_for_its_own_account_only` | not run |
| Auditor's copy holds a different amount, in each of the 4 parts | `ProofInvalid` | `auditor_copy_with_another_amount_is_refused`, `auditor_copy_replaced_after_proving_is_refused`, `wrong_copy_is_refused_on_chain` | not run |
| Copy encrypted to a different key than the auditor named | `ProofInvalid` | `copy_encrypted_to_another_key_is_refused`, `auditor_key_swapped_at_verification_is_refused`, `wrong_copy_is_refused_on_chain` | simulation only (`issuer_log`, #200): an honest issuer does not sign this payment |
| Sampled proof bytes, each equation's commitment, each response changed | refused | `sampled_byte_flips_are_refused` (every 13th byte), `each_equation_is_checked`, `each_proof_field_altered_is_refused` (28 commitments, 16 responses), `errors_that_cancel_across_equations_are_refused` | one bit, no auditor: `62a32ccc` #200 |
| Auditor named but copy missing, or copy present with none named | `BadEncoding` | `inconsistent_auditor_encodings_are_refused` (14 mixed shapes); native layer: `key_and_copy_must_come_together` (`FeatureUnsupported`) | not run |
| Auditor swapped after the issuer signed | issuer authorisation fails | `auditor_swapped_after_the_issuer_signed_is_refused`, `issuer_check_names_the_auditor_it_checked` | `9b8b0579` auth `invalid_action` |

## Testnet (the Lead's run, checked independently)

Contract `CA7L5S6DMI6LCYOTGA7E3L6XXGFTNZH76GBFSUDSDIJM3H2L2EI7N4GH`, protocol 30, `fixtures/confidential-engine/testnet-run-v2/latest.json`. For each transaction below the ledger's status, ledger number, error and instruction count equal the file's.

| Transaction | Ledger | Status on the ledger |
|---|---|---|
| `0a0e145c` transfer without issuer co-signature | 6477790 | FAILED, auth `invalid_action` |
| `62a32ccc` one proof bit flipped | 6477791 | FAILED, #200 |
| `e8b301cb` replay | 6477795 | FAILED, #202 |
| `3673989e` unregistered account | 6477796 | FAILED, #300 |
| `1cb882a8` auditor named without a grant | 6477800 | FAILED, #602 |
| `428bc06a` grant auditor 1 | 6477801 | SUCCESS |
| `3a868faa` grant auditor 2 | 6477802 | SUCCESS |
| `8fca8087` proof taken from another payload (made for auditor_2's key). It shows that a foreign proof is refused; the recording's label "proof made for another auditor's key" says more than this transaction shows | 6477804 | FAILED, #200 |
| `9b8b0579` auditor swapped after the issuer signed | 6477805 | FAILED, auth `invalid_action` |
| `2959adea` payment naming auditor 1 | 6477806 | SUCCESS |
| `c9f59019` revoke auditor 1 | 6477807 | SUCCESS |
| `cca6269f` payment naming a revoked auditor | 6477808 | FAILED, #602 |

That is the 8 refused transactions, the payment, both grants and the revoke. Also checked: registrations `741c7f2a`, `1175d7b2` and the two payments without an auditor (all SUCCESS).

- The event of `2959adea`, read with `getEvents`: auditor = auditor 1 (`GAZLZCIU…RL2BPD`), `auditor_epoch` 1, 1,792 B of ciphertexts, the same bytes as in the file. All 14 events returned match the file's count.
- Ledger entries: both `Auditor` entries hold the recorded keys; `AuditorGrant(alice, auditor_1)` is absent (revoked); `AuditorGrant(alice, auditor_2)` is present; the instance runs wasm `97cf01e5…`.
- In the swapped transaction the payload names auditor 2 while the issuer signed the same hash (`630c7e91…`) as for the payment naming auditor 1. That the proof in `8fca8087` was made for auditor 2's key comes from the script; the chain only shows that it was refused.
- Secrets: 16 files scanned (the two run files and the ticket logs). No Stellar secret seed; none of the standalone 32-byte hex values is the secret behind a recorded public encryption key or account. Encodings other than hex and Stellar seeds were not searched for. `run.ts` writes no secret into the record.
- Not checked: that auditor 1 opens `2959adea` and auditor 2 does not. Their secrets were discarded, so this rests on the Lead's run (`auditor_log`). The tests above cover opening with other keys.

## CPU figures (instructions)

| Call | Simulated | On the ledger |
|---|---|---|
| Payment naming an auditor (`2959adea`) | 46,375,934 | 44,541,739 |
| Payment without (`2d2c1261`) | 36,617,856 | 35,175,866 |
| Payment without (`e1025183`) | 36,644,055 | 35,201,058 |
| `register_auditor` | 4,318,572 | 4,144,039 |
| `grant_auditor` | 1,218,343 | 1,152,660 |
| `revoke_auditor` | 996,547 | 940,791 |

The limit in criterion 7 is 400,000,000. On-ledger figures were read from the transactions' diagnostic events; simulated figures are the run's record.

## Edits to tests and vectors that already existed

- `crates/ce-contract/src/test.rs`:
  - `interface_version_is_stable` now asserts 2 instead of 1 (the only changed assertion);
  - `auditor: &[]` added in `ctx_off` and `auditor: None` in `build_transfer` (the new field);
  - `World` and its fields, `Built` and its fields, and the helpers `params`, `world`, `client`, `xdr`, `sha`, `ctx_off`, `register`, `fund`, `build_transfer`, `avail`, `unwrap_data`, `err_of`, `error_name` made `pub(super)` so the new test modules can use them.
- `crates/ce-crypto/src/sigma.rs` test module: one `use crate::types::ElGamalCt;` line removed.
- `vectors/confidential-engine/noncrypto-v1.json` and its generator: the new domain tag appended to the tag list.
- Outside tests: `crates/ce-crypto/Cargo.toml` gains dev-dependencies (`sik-ce-client`, `serde_json`); `scripts/check.sh` gains the new vector and the browser test.

## Red run (before implementation)

From `RED.md` and `red.log`; recorded by the Test author and the Lead, not re-run by me.

- 86 new tests (80 Rust, 6 browser). All 86 pass now.
- **64 were seen failing** before their code or fix existed: 48 of the initial 59, 7 `ce` tool tests, 6 browser tests, 3 added after the security review.
- **22 passed on their initial run** and are guards, never seen failing: 11 of the initial 59, 1 `ce` tool test, 4 added after the security review, 6 added after the spec review. For 2 of the last 6 (`challenge_order.rs`) a recorded mutation shows they can fail (`logs/omega-mutation.log`); the 2 in `ce_cli_verify_context.rs` have no mutation run.
- Most of the failing tests stopped at their opening step (no proof with an auditor could be made yet), so the refusal checks after that step were not seen failing. The 6 browser tests failed only because the wasm file did not exist.
- The test files match `tests.lock` now. With no commits, I cannot show they are byte-identical to the files of the red run; the lock was extended as tests were added.

## Reviews

I checked that the dispositions marked "fix" have a change in the tree: the new tests pass, `THREAT-MODEL.md`, `CRYPTO-SPEC.md` and `RISKS.md` R22 are updated, `SPEC.md` 14.3 and 14.6 state S4 and S2. No reviewer re-check of the fixes is recorded. Still open by plan: the page wording for S2 and the page requirement N3 (no page yet). For S2 the `ce` tool returns `{"amount": null}` with no message of its own.

## Not run, and why

- `scripts/check.sh` in the repo folder: it includes CSK-003's six files, which do not compile.
- Mutation testing (C6), trapdoor tests (C7), a second implementation of the proof (C8), fuzzing (C12): not in this ticket (M12).
- No transaction was built, signed or sent by the Verifier; `version()` was not called on the ledger (the wasm hash is compared instead).
- Full adapter builds (weekly job) and the ignored zk-diff-harness tests.
- A claims audit beyond `check-claims.sh` (step 8, Claims auditor).
- TTL extension and archival of auditor and grant entries.
- The user's approval of the contract and of the locked tests is taken from `CONTRACT.md`; I cannot verify it.

## What a green result here does not establish

- That the proof design is sound. No outside cryptographer has reviewed it.
- That an out-of-range amount part is refused on chain: in stage 1 only the issuer checks the range.
- Anything about mainnet, or about holding value.
- That an auditor keeps what it opened to itself, or that a payer names an auditor when it should.

## After the Verifier's run (Lead, 2026-12-27)
A separate claims audit found false or loose wording here and in the docs; it is corrected. Source changes since the Verifier's run: one doc comment in `crates/ce-client/src/keys.rs`, and in the viewer (CSK-007) two comment or message strings and two path strings. No logic changed.

| Command | Exit | Result |
|---|---|---|
| `cargo test --offline --no-fail-fast` on the six `sik-ce-*` crates, 23:33 UTC | 0 | 125 pass, 0 fail |
| `scripts/confidential-engine/build-wasm.sh` | 0 | same contract hash, `97cf01e5…2db265` |
| `cargo fmt --check`; clippy `-D warnings` on `sik-ce-client`; `check-claims.sh`; `tests.lock` | 0 | clean |

`scripts/check.sh` has not been repeated since these edits. It runs again on the final tree with CSK-008, which also changes `packages/engine-testnet/run.ts` (security review O1 and O2), followed by a new testnet run.

Deviations from criterion 6, for the user to accept or reject: the browser test opens payments made during the test, not a recorded one (that would need a stored secret); and a request for randomness fails at link time, with no permanent test.

## Full check on a clean checkout (Lead, 2026-12-28 00:04 to 00:10 UTC)
`scripts/check.sh` exit 0 on HEAD `4bdb759` plus exactly the files to commit: TypeScript 91 pass, Rust 381 pass (7 ignored), browser build 6 pass. The JavaScript packages were copied from the working folder (they match the lockfile); a fresh `pnpm install` was not tested.
