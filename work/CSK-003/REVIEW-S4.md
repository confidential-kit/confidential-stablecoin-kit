<!-- SPDX-License-Identifier: Apache-2.0 -->
# Review: CSK-003 step S4 (prover profile and expectation table)
2026-12-04. Two fresh-context reviewers (spec, security). Summarised and saved by the Lead. Neither edited repo files.

**No blocking findings.** Spec reviewer: no findings; code matches SPEC 3.3 at all 16 rows, labels included.

| # | From | Severity | Finding | Disposition |
|---|---|---|---|---|
| F1 | security | low (C10) | Derived `Deserialize` on `ProverProfile` (and `VerifierId`) also accepts the map form `{"oz":null}`. Not read from any input yet. | S8a: negative test, string-only parsing for the matrix header and rows. |
| N | spec | note | `zkd-harness/src/differential.rs` still has the old "accept iff claimed" `expected_for_valid_proof`, used by `run.rs` and `zkd-report`. | S8a/S9: remove it or delegate to `sik_zkd_core::profile`. |
