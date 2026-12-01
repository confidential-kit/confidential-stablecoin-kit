# Witness source decision (ZKD-005)

<!-- SPDX-License-Identifier: Apache-2.0 -->

Date: 2026-11-08. Status: decided, in use. Tags: [P] measured here.

## Decision
**Option (B), automated:** for each circuit, read the happy-path tuple OpenZeppelin pinned in the circuit's own `src/tests.nr` (`fn matches_fixture`) at the pinned commit and write it as `Prover.toml`. Code: `crates/zkd-driver/src/witness.rs` (`fixture_inputs`, `to_prover_toml`), CLI `zkd circuits witness`, used by `BbProofGenerator` with `WitnessSource::OzFixture`.

The parser follows exactly two shapes found at `v0.8.0` and refuses anything else with a message naming what it did not understand:
- `matches_fixture() { main(GLOBAL, ...) }` (register, withdraw, clawback);
- `matches_fixture() { run_fixture() }`, `run_fixture() { run_main(GLOBAL, ...) }`, `run_main(p..) { main(p_i, ...) }` with a reordering between `run_main` and `main` (transfer, set_spender, spender_transfer). The reordering is followed parameter by parameter (unit test `run_main_indirection_follows_the_reordering`).

Every argument must resolve to an OZ `global NAME: Field = <literal>;` or a literal; an expression is an error, never evaluated.

## Why
- No cryptography in this repo (G-CRYPTO): OZ computed and pinned every derived value (commitments, ciphertexts, curve points) and asserts them in its own tests (`transfer_fixtures_match_lib`, etc.). `nargo execute` re-checks every constraint.
- Synthetic only (G-SECRETS): the values are OZ's published test vectors, for example `sk = 0xdead`, `addr_f = 0xbeef`.
- Option (A) (the TS SDK) needed a slow git install of a third-party package; (C) needed new Noir code. (B) needed neither.
- Nothing from OZ is committed: `Prover.toml` files are written into the git-ignored scratch directory (`.cache/zk-diff-harness/witnesses/` by default). Reports store only SHA-256 hashes of the inputs.

## Evidence [P, 2026-11-08, Fedora 43 x86-64, nargo 1.0.0-beta.11 + bb 0.87.0]
- `cargo test -p sik-zkd-driver --test native -- --ignored native_all_prove_and_verify_both_flavours`: for all six circuits and both flavours, `nargo execute` solved the witness, `bb prove` wrote a 14,592-byte (non-ZK) or 16,224-byte (ZK) proof, public inputs had the expected length (6, 16, 25, 25, 26, 11 words), `bb verify` accepted the proof with the matching flavour flag and rejected it under the other. 93.6 s for the 12 proofs.
- The same run is repeated inside every `zkd run` (see `reports/latest/run.json`, `witness_source`).

## Limits
One witness per circuit. The witness-hiding statistic proves the same witness repeatedly, which is what it needs; broader witness coverage (for example OZ's `full_balance_transfer` tuples, which use expressions) is not covered and would need option (C).
