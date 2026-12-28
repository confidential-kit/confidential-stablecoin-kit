<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-006 red run
Test author, 2026-12-27. Full output: `red.log`. Run against the compile-only skeleton; everything compiles.

| Target | Tests | Fail | Pass |
|---|---|---|---|
| `crates/ce-crypto/tests/auditor_statement.rs` | 9 | 3 | 6 |
| `crates/ce-client/tests/auditor_transfer.rs` | 24 | 22 | 2 |
| `crates/ce-web/tests/open_payment.rs` | 5 | 5 | 0 |
| `crates/ce-contract/src/test_auditor.rs` | 21 | 18 | 3 |
| **New tests** | **59** | **48** | **11** |
| Tests that existed before (5 crates) | 45 | 0 | 45 |

Every failure comes from the missing feature: a skeleton function returned `FeatureUnsupported`, or `version()` is still 1. None is a compile error.

## What this run does not show
- Most tests stop at their first step, because no audited payment or key proof can be made yet. The refusal checks after that step have not run. They are only shown to work once the feature exists.
- The passing tests below are guards or declarations. They were not seen failing.
- The test-side protocol run was checked against the existing verifier for the 5-equation shape (accepted when honest, refused for each of 20 false equations). The 7-equation shape is unchecked until the verifier supports it.
- Not covered by a test here: the instruction count on testnet. The `ce` tool and the browser build were added later; see the last section.

## Failing

| Test | Fails with |
|---|---|
| `ce-crypto` `auditor_and_epoch_must_agree` | matching auditor and epoch: FeatureUnsupported |
| `ce-crypto` `context_hash_matches_the_python_reference` | assertion `left == right` failed: "context_hash/transfer_account_auditor" left: Err(FeatureUnsupported) rig... |
| `ce-crypto` `hash_covers_the_auditor_address` | called `Result::unwrap()` on an `Err` value: FeatureUnsupported |
| `ce-client` `altered_auditor_key_proof_is_refused` | auditor key proof: FeatureUnsupported |
| `ce-client` `audited_wire_lengths` | audited transfer: FeatureUnsupported |
| `ce-client` `auditor_copy_replaced_after_proving_is_refused` | audited transfer: FeatureUnsupported |
| `ce-client` `auditor_copy_uses_fresh_randomness` | audited transfer: FeatureUnsupported |
| `ce-client` `auditor_copy_with_another_amount_is_refused` | assertion `left == right` failed left: Err(FeatureUnsupported) right: Ok(()) |
| `ce-client` `auditor_key_hides_its_secret` | called `Result::unwrap()` on an `Err` value: FeatureUnsupported |
| `ce-client` `auditor_key_proof_is_bound_to_context_and_key` | auditor key proof: FeatureUnsupported |
| `ce-client` `auditor_key_swapped_at_verification_is_refused` | audited transfer: FeatureUnsupported |
| `ce-client` `copy_encrypted_to_another_key_is_refused` | assertion `left == right` failed left: Err(FeatureUnsupported) right: Ok(()) |
| `ce-client` `each_equation_is_checked` | assertion `left == right` failed: auditor: true left: Err(FeatureUnsupported) right: Ok(()) |
| `ce-client` `each_proof_field_altered_is_refused` | audited transfer: FeatureUnsupported |
| `ce-client` `errors_that_cancel_across_equations_are_refused` | assertion `left == right` failed left: Err(FeatureUnsupported) right: Ok(()) |
| `ce-client` `holder_and_auditor_key_proofs_do_not_mix` | auditor key proof: FeatureUnsupported |
| `ce-client` `identity_and_off_curve_auditor_points_are_refused` | audited transfer: FeatureUnsupported |
| `ce-client` `issuer_check_of_an_audited_transfer` | audited transfer: FeatureUnsupported |
| `ce-client` `issuer_check_without_auditor_matches_the_old_one` | assertion `left == right` failed left: Err(FeatureUnsupported) right: Ok(IssuerDecision { proof_ok: true, l... |
| `ce-client` `key_and_copy_must_come_together` | audited transfer: FeatureUnsupported |
| `ce-client` `out_of_range_limb_does_not_open` | assertion `left == right` failed left: Err(FeatureUnsupported) right: Ok(Some(7)) |
| `ce-client` `proof_length_must_match_the_shape` | audited transfer: FeatureUnsupported |
| `ce-client` `round_trip_over_boundary_amounts` | audited transfer: FeatureUnsupported |
| `ce-client` `sampled_byte_flips_are_refused` | audited transfer: FeatureUnsupported |
| `ce-client` `verifier_follows_the_spec_equations` | assertion `left == right` failed left: Err(FeatureUnsupported) right: Ok(()) |
| `ce-web` `opens_with_the_right_key_only` | audited transfer: FeatureUnsupported |
| `ce-web` `refuses_a_payment_without_an_auditor_copy` | audited transfer: FeatureUnsupported |
| `ce-web` `refuses_malformed_points_in_the_copy` | audited transfer: FeatureUnsupported |
| `ce-web` `refuses_wrong_lengths` | audited transfer: FeatureUnsupported |
| `ce-web` `refuses_zero_and_non_canonical_secrets` | audited transfer: FeatureUnsupported |
| `ce-contract` `a_grant_counts_for_its_own_account_only` | auditor key proof: FeatureUnsupported |
| `ce-contract` `a_grant_does_not_change_unaudited_payments` | auditor key proof: FeatureUnsupported |
| `ce-contract` `an_auditor_registers_once` | auditor key proof: FeatureUnsupported |
| `ce-contract` `audited_payment` | auditor key proof: FeatureUnsupported |
| `ce-contract` `auditor_swapped_after_the_issuer_signed_is_refused` | auditor key proof: FeatureUnsupported |
| `ce-contract` `grant_and_revoke` | auditor key proof: FeatureUnsupported |
| `ce-contract` `grant_and_revoke_need_the_accounts_signature` | auditor key proof: FeatureUnsupported |
| `ce-contract` `grant_refusals` | auditor key proof: FeatureUnsupported |
| `ce-contract` `granting_twice_keeps_the_first_ledger` | auditor key proof: FeatureUnsupported |
| `ce-contract` `inconsistent_auditor_encodings_are_refused` | auditor key proof: FeatureUnsupported |
| `ce-contract` `interface_version_is_2` | assertion `left == right` failed left: 1 right: 2 |
| `ce-contract` `register_auditor_is_blocked_while_paused` | auditor key proof: FeatureUnsupported |
| `ce-contract` `register_auditor_needs_the_auditors_signature` | auditor key proof: FeatureUnsupported |
| `ce-contract` `register_auditor_refuses_bad_keys_and_proofs` | auditor key proof: FeatureUnsupported |
| `ce-contract` `register_auditor_stores_the_key_and_gives_no_access` | auditor key proof: FeatureUnsupported |
| `ce-contract` `revoke_works_while_paused_or_frozen` | auditor key proof: FeatureUnsupported |
| `ce-contract` `unregistered_ungranted_and_revoked_auditors_are_refused` | auditor key proof: FeatureUnsupported |
| `ce-contract` `wrong_copy_is_refused_on_chain` | auditor key proof: FeatureUnsupported |

## Passing already

| Test | Why it passes |
|---|---|
| `ce-crypto` `audited_proof_sizes` | constants are already declared |
| `ce-crypto` `auditor_key_statement_absorbs_every_public_value` | statement struct is already complete in the skeleton |
| `ce-crypto` `auditor_register_op_code` | op code is already declared; hash without an auditor works |
| `ce-crypto` `auditor_tag_is_distinct_and_prefix_free` | tag is already declared |
| `ce-crypto` `hash_without_auditor_is_the_recorded_version_1_hash` | unchanged version-1 behaviour |
| `ce-crypto` `transfer_statement_absorbs_auditor_key_and_copy` | transcript already absorbed both fields in version 1 |
| `ce-client` `recorded_version_1_payments_still_verify` | unchanged version-1 behaviour |
| `ce-client` `unaudited_transfer_is_unchanged` | unchanged version-1 behaviour |
| `ce-contract` `auditor_error_codes` | codes are already declared |
| `ce-contract` `error_helper_reads_contract_codes` | checks the test helper itself |
| `ce-contract` `unaudited_payment_still_works` | unchanged version-1 behaviour |

## Added later: `ce` tool and browser build
Run at the end of `red.log`, 2026-12-27, before the feature existed: the library sources had the same hashes as in the run above.

| Target | Tests | Fail | Pass |
|---|---|---|---|
| `crates/ce-client/tests/ce_cli.rs` | 8 | 7 | 1 |
| `crates/ce-web/tests/browser.test.mjs` | 6 | 6 | 0 |

With these, the ticket has 73 new tests: 61 seen failing, 12 passing already.

**`ce` tool.** The 7 failures are all `FeatureUnsupported`, from the tool or from the library. The one that passes, `transfer_without_an_auditor_is_unchanged`, is a guard.

**Browser build.** All 6 were seen failing, but only because the wasm file does not exist. The skeleton has no browser exports, so nothing past loading the file has run yet: neither the checks nor the test's own memory handling.

- Run: `node --test crates/ce-web/tests/browser.test.mjs`, after building `sik-ce-web` for `wasm32-unknown-unknown` with profile `release-wasm` and the native `ce` tool in `target/debug`. `CE_WEB_WASM` and `CE_BIN` override the paths. `cargo test` does not run this file; `scripts/check.sh` has to.
- **Failing randomness is not tested.** It cannot be seen from outside: none of the three exports asks for randomness. The test shows only that the module has no imports, so it has no outside source, and that it offers no other call. That the built-in source always fails needs a check inside the crate or a review of the code.
- Not tested: that copies of the secret are wiped from the module's memory.

## Added after the security review (S3, S4, N1, N2)
Run at the end of `red.log`, 2026-12-27. The feature existed by then; the fixes for these findings did not.

| File | Finding | Tests | Fail | Pass |
|---|---|---|---|---|
| `crates/ce-client/tests/issuer_range.rs` | S3 | 2 | 0 | 2 |
| `crates/ce-contract/src/test_auditor_payload.rs` | S4 | 1 | 0 | 1 |
| `crates/ce-client/tests/ce_cli_auditor_checks.rs` | N1, N2 | 4 | 3 | 1 |

**Failing, each for its finding**

| Test | Fails with |
|---|---|
| `verify_uses_the_auditor_key` | a valid audited payment gives `ok: false`, `FeatureUnsupported` |
| `issuer_check_refuses_other_auditor_epochs` | epoch 2 gives a decision (exit 0) instead of an error (exit 2) |
| `issuer_check_names_the_auditor_it_checked` | the answer has no `auditor` field |

**Guards, never seen failing**

- `issuer_refuses_an_out_of_range_limb_without_auditor` and `..._with_auditor`: the issuer's check already refused these payments. For each limb the value 65,535 is approved, and 65,536, 65,537 and 66,536 are refused for the range while the proof is valid. With a 17-bit table the value is found, so only the range check itself can refuse it.
- `payload_must_carry_the_auditor_key_even_when_void`: a payload without the key was already refused `BadEncoding`.
- `verify_without_an_auditor_is_unchanged`.

**What the range tests also state:** the verifier the contract runs accepts a payment with a limb of 65,536 or more. This is the documented stage-1 limit (CRYPTO-SPEC 6.2 and 8), not a new finding. An issuer that signs without this check lets such a payment through, and the named auditor cannot open it.

With these, the ticket has 80 new tests: 64 seen failing, 16 passing when first run.

## Added after the spec review (challenge order, `ctx` checks)
Run at the end of `red.log`, 2026-12-27. The code was already correct, so all 6 tests passed on their first run: they are guards.

| File | Tests | Fail | Pass |
|---|---|---|---|
| `crates/ce-crypto/tests/challenge_order.rs` | 4 | 0 | 4 |
| `crates/ce-client/tests/ce_cli_verify_context.rs` | 2 | 0 | 2 |

**`challenge_order.rs`** (rules T5, C3), with and without an auditor:

- `omega_depends_on_every_response_byte`: every response byte, one at a time; `e` stays, `omega` changes.
- `both_challenges_depend_on_every_commitment_byte`: every commitment byte; both change.
- `both_challenges_depend_on_the_auditor_key_and_copy`: another key, no key, each of the 8 points of the copy, no copy; both change.
- `verifier_absorbs_the_whole_proof_before_omega`: records what the verifier itself hashes, and checks the order and that each step is chained to the one before.

**Shown able to fail:** with the line that absorbs `proof_responses` removed in a scratch copy, the first and the last of these fail. Every other `ce-crypto` test still passes there. Output: `logs/omega-mutation.log`. The tests stop at the first failure, the shape without an auditor; both shapes use the same line.

**`ce_cli_verify_context.rs`**: `ce verify` gives exit 2 and no `ok` field when any `ctx` field, `context_hash` or the ciphertexts do not belong together. A key without a copy, or a copy without a key, gives exit 2 with `ctx`, and `ok: false`, `FeatureUnsupported` without it. No mutation was run for this file.

With these, the ticket has 86 new tests: 64 seen failing before the code was written, 22 passing when first run.
