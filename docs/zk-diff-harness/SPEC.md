# zk-diff-harness: SPEC (normative)

Status 2026-10-31. Tags: [P] primary source read or measured by the scaffold author on 2026-10-31, [S] secondary, [I] inference, [E] estimate, [U] unverified. Ticket ids are in `TASKS.md`. "MUST/SHOULD" per RFC 2119.

## 1. Purpose, claims, non-claims

**Purpose.** Produce reproducible evidence about third-party **ZK-flavour UltraHonk verifiers for Soroban**, tested against OpenZeppelin's six confidential-token circuits (`stellar-contracts` tag `v0.8.0`). The evidence is a Markdown report and a JSON result matrix meant for the reviewers who decide whether a verifier is merged (Nethermind, for `rs-soroban-ultrahonk`) and adopted (OpenZeppelin, for `stellar-confidential`'s verifier dependency).

**Claims this project may make** (when the matrix supports them): verifier V accepted / rejected input X on circuit C at commit R with toolchain T; V and the native `bb` reference agree or disagree on X; V's CPU and memory for the call were N and M in the Soroban test host; ZK proofs of one witness differed and non-ZK proofs did not.

**Non-claims (MUST appear in every report, see `sik_zkd_core::EVIDENCE_NOTICE`):**
1. Not an audit. Not a proof of soundness, completeness or zero-knowledge of any verifier or of Barretenberg's `--zk` mode.
2. The statistical check (section 7) is a witness-hiding **sanity** check. Differing proofs are necessary for zero-knowledge, not sufficient.
3. Gate **G-ZK stays closed** until a ZK verifier is merged upstream, released, adopted by the token in use, and independently audited (`docs/GATES.md`). Nothing here opens it.
4. **Adoption needs Nethermind and OZ.** OZ's mechanism is "depend on Nethermind's published crate" [P: OZ issue #823, PR #943]; a harness result cannot change that. The harness exists to make their review cheaper and to show what has not been checked.
5. Budget numbers come from the Soroban test host on the machine that ran them, not from a network.

**Out of scope:** writing or porting a verifier; exploit, forgery, key-recovery or CR-03 analysis code (negative tests are verification-rejection tests only); recursive proofs; Poseidon2 or Starknet transcripts; flavours other than `UltraKeccak` and `UltraKeccakZK`; bb versions other than 0.87.0 in the main matrix (ticket ZKD-031 covers a second matrix); mainnet anything; contacting anyone (G-OUTREACH: text goes in `drafts/` and the user sends it).

## 2. Pinned inputs

All pins live in `pins/*.json`, are embedded into the binaries, and are cross-checked by tests (`cargo test -p sik-zkd-core pins`, `zkd pins check`).

### 2.1 Circuits (`pins/circuits.json`)
Repo `https://github.com/OpenZeppelin/stellar-contracts` (MIT), tag `v0.8.0` = commit `ddc327eb92d63709436da3a8455f641c2d5476c5`, Nargo workspace `packages/confidential/circuits`. Six circuits:

| id | nargo package | on-chain `CircuitType` | log2 size | VK `public_inputs_size` | caller public inputs |
|---|---|---|---|---|---|
| register | `circuit_register` | 0 | 13 | 22 | 6 |
| withdraw | `circuit_withdraw` | 1 | 14 | 32 | 16 |
| transfer | `circuit_transfer` | 2 | 14 | 41 | 25 |
| spender_transfer | `circuit_spender_transfer` | 3 | 14 | 41 | 25 |
| set_spender | `circuit_set_spender` | 4 | 14 | 42 | 26 |
| clawback | `circuit_clawback` (compliance extension) | 100 | 13 | 27 | 11 |

Source of the numbers: header words of the committed `vks/<name>.vk.bin` (four big-endian u64: `circuit_size, log_circuit_size, public_inputs_size, pub_inputs_offset`) and the 16 pairing-point fields that bb adds [P: read from the six files at the tag; `PAIRING_POINTS_SIZE = 16` in Nethermind `types.rs`]. SHA-256 of each `.vk.bin` is pinned in `pins/circuits.json`.

### 2.2 Toolchain (`pins/toolchain.json`, `scripts/zk-toolchain.sh`)
| profile | nargo | bb | use |
|---|---|---|---|
| `oz` (default) | 1.0.0-beta.11 | 0.87.0 | what OZ CI uses (`noir.yml` at v0.8.0) |
| `nethermind` | 1.0.0-beta.9 | 0.87.0 | what Nethermind's verifier and Perch document |

Release assets are pinned by SHA-256 and verified **before** unpacking. **Measured 2026-10-31** [P]: all six OZ circuits compile under **both** nargo profiles (the manifests say `compiler_version = "=1.0.0"`) and `bb write_vk -s ultra_honk --oracle_hash keccak` yields a 1,760-byte key **byte-identical to OZ's committed `vks/*.vk.bin`** for all six, under both profiles. Without `--oracle_hash keccak` bb 0.87.0 writes 1,764 bytes (a 4-byte user-public-input count at offset 32) which OZ's script strips. `bb write_vk` has no `--zk` flag at 0.87.0; the same key verifies both flavours (checked for `register`: `bb verify` accepted a non-ZK proof without `--zk` and a ZK proof with `--zk`, and rejected each under the other setting). ZKD-004 turns this manual run into a regression test.

### 2.3 Verifiers (`pins/verifiers.json`)
| id | repo @ commit | licence (as read) | `soroban-sdk` | flavours | role |
|---|---|---|---|---|---|
| `nethermind_main` | `NethermindEth/rs-soroban-ultrahonk` @ `9aae9581eab7bc4c69209c0322e54e119ed3180e` (main, 2026-10-12; = crate 0.1.0 tag) | MIT OR Apache-2.0 | 28 | non-ZK | control |
| `nethermind_pr38` | `indextree/rs-soroban-ultrahonk` @ `de1dfa75cd6f86409eabb633ea741d0795e7b487` (head of PR #38, 2026-07-11) | MIT | 26 | both (by proof length, or `verify_with_flavor`) | ZK port under review |
| `perch_zk` | `stellar-registry/perch` @ `2258433aa340428d65676cd269c8e4240674deb1` (main; `zk.rs` last changed 2026-10-09 in `9405bad`) | Apache-2.0 (vendored crate MIT) | 27 | both (separate `UltraHonkVerifier` / `UltraHonkZkVerifier`) | ZK delta, unaudited |

Candidates not in the matrix, with reasons: `boundless_bb4` (bb 4.2.1, different VK size), `zicket_ultrazk` (app-embedded), `ghxst_verifier` (no licence, hard-coded logN=15). A pin MUST be a full 40-hex SHA. Verifiers MUST NOT be vendored (G-LICENCE); they are consumed as git dependencies of the adapters.

## 3. Data shapes

### 3.1 Byte layouts (bb 0.87.0, Keccak oracle)
- **VK**: 1,760 bytes: 32-byte header (four big-endian u64) + 27 G1 points of 64 bytes (`x||y`, big-endian) [P: OZ `vks/README.md`; reproduced above].
- **Proof**: non-ZK `UltraKeccak` 456 words x 32 = **14,592 bytes**; ZK `UltraKeccakZK` 507 words x 32 = **16,224 bytes** [P: sizes of files written by `bb prove` for `register`, 2026-10-31; matches the verifiers' constants]. The proof file contains the 16 pairing-point words and excludes the caller's public inputs.
- **Public inputs**: concatenated big-endian 32-byte field elements, caller inputs only (`register`: 192 bytes = 6 words) [P: file written by `bb prove`].

### 3.2 Adapter protocol `zkd-adapter/1`
One JSON object per line on stdin, one on stdout; types in `crates/zkd-core/src/adapter.rs`. Requests: `{"op":"info"}` and `{"op":"verify","vk_hex":..,"proof_hex":..,"public_inputs_hex":..,"require_flavour":null|"ultra_keccak"|"ultra_keccak_zk"}`. Responses: `info` (protocol, verifier id, `verifier_rev`, `soroban_sdk_major`, flavours) and `verify` (`verdict` in `accept|reject|unsupported`, `reject_kind`, `detail` verbatim, `cpu_instructions`, `memory_bytes`). Hex is lowercase without `0x`.
- An adapter MUST NOT report `crash`. The host assigns `crash` when the process exits non-zero, is killed, times out, prints unparseable output, or cannot start. A panic or Soroban host trap inside a verifier is therefore a `crash`.
- An adapter MUST print `verifier_rev` equal to the commit in `pins/verifiers.json` and `Cargo.toml`; `zkd pins check` enforces this.
- CPU/memory are the Soroban test-host budget charged to **one invocation of a probe contract** that wraps the verifier, compiled to `wasm32v1-none` (VM instantiation, VK parsing and verification; registration excluded). Decided in ZKD-008, see `docs/metering.md` (2026-11-08). The earlier wording ("verification call only") is superseded: native calls would meter host functions only and understate cost.
- A trap inside the probe Wasm makes the adapter exit with status 70 and the reason on stderr; the host records `crash`. `info` also reports `probe_wasm_sha256`.

### 3.3 Verdicts and expectations
`Verdict` = `accept | reject | crash | unsupported`. A **violation** is a cell whose verdict differs from its `expected` (`accept`, `reject`, or `none`). A `crash` on a case that expects `reject` IS a violation: a verifier should reject malformed input, not trap. Expectations:
- Valid proof of flavour F on verifier V: `accept` iff F is in V's claimed flavours, else `reject` (`expected_for_valid_proof`). The control (`nethermind_main`) MUST reject every ZK proof.
- Every negative case: `reject`.
- Cases for flavours a verifier does not claim and that are not tied to a claim: `none`.

### 3.4 Result matrix
`schemas/result-matrix.schema.json` (JSON Schema 2020-12) defines `zkd-result-matrix/2` (2026-11-08: `/2` adds three cell fields, `required_flavour`, `input_sha256` = SHA-256 of `vk || proof || public_inputs` as presented, and `oracle_verdict` = the native `bb verify` verdict for the same bytes, `accept` or `reject`, null if not run): header (`notice`, `gate_status`, `toolchain`, `circuits_rev`, `generated_on`), `verifiers[]` (repo, rev, licence, audit status), `cells[]` (verifier, circuit, proof_flavour, case = `"positive"` or `{"negative": "<mutation>"}`, expected, verdict, reject_kind, detail, cpu_instructions, memory_bytes) and `witness_hiding[]`. The report generator MUST refuse a matrix whose `notice` or `gate_status` differs from the constants in `sik_zkd_core`. `cargo test -p sik-zkd-report` keeps the schema's `required` lists in sync with the Rust types; ZKD-026 adds full validation.

## 4. Differential comparison
For each circuit, flavour and witness: obtain the native reference verdict (`bb verify`, flags `-s ultra_honk --oracle_hash keccak [--zk] -k -p -i`, confirmed against `bb verify --help` 2026-10-31 [P]) and each verifier's verdict. Report:
1. **Accept/reject agreement** across verifiers and against `bb`. Disagreement on a *valid* proof is a correctness finding for the verifier; accept on an *invalid* one is a soundness finding (report immediately; do not publish details beyond the case name and bytes needed to reproduce, and route through the user).
2. **Public-input handling**: wrong count, wrong order (a permutation of same-typed inputs is a well-formed vector that states a different statement [P: OZ `sdk/proving.md`]), non-canonical elements, misaligned length. Compare the *reject class* (`invalid_input` vs `sumcheck_failed` vs `shplonk_failed`) across verifiers; differing classes are informational, differing verdicts are findings.
3. **VK equality across flavours**: the bytes used for ZK verification MUST equal the committed OZ key, and one key MUST verify both flavours on every verifier that claims both. This tests OZ's statement that the ZK switch "changes the proving recipe and the verifier dependency, not the circuits or the verification keys" [P: OZ README], which holds only for ZK at bb 0.87.0 [P: nethermind_zk_stance.md section 5.5].
4. **Resources**: CPU and memory for each positive case, summarised against 400,000,000 instructions and 41,943,040 bytes [P: `stellar network settings` 2026-10-29, via `zk_verifier_deep_dive.md`; validator-configurable, re-read before use].

## 5. Negative tests (verification-rejection only)
Implemented as deterministic byte mutations (`crates/zkd-harness/src/negative.rs`); every case MUST be rejected cleanly by every verifier that claims the flavour, and by the control.

| name | what is presented |
|---|---|
| `flip_proof_byte@N`, `noncanonical_proof_word@W` | valid proof with one bit flipped / one 32-byte word set to `0xff..` |
| `truncate_proof@K`, `extend_proof@E`, `empty_proof` | wrong proof length |
| `flip_public_input@W`, `noncanonical_public_input@W`, `swap_public_inputs@A,B` | wrong public inputs (value, canonicality, order) |
| `drop_public_input`, `add_public_input`, `misalign_public_inputs` | wrong public-input count/alignment |
| cross: `ProofFromOtherCircuit`, `VkFromOtherCircuit` | circuit B's proof (or VK) under circuit A's statement |
| cross: `NonZkProofToZkVerifier` | a 14,592-byte non-ZK proof where a ZK proof is required (`require_flavour = ultra_keccak_zk`) |
| cross: `ZkProofToNonZkVerifier` | a 16,224-byte ZK proof to the non-ZK control (must reject: "rejected by the fixed proof layout" [P: OZ audit L-05 text]) |
| wrong flavour | `require_flavour` set to the other flavour on a verifier that supports it (PR #38 `verify_with_flavor`) |
| ZK-only fields (ZKD-024) | each field that exists only in the ZK layout (Libra commitments/sum/evaluation, Gemini masking commitment/evaluation, small-subgroup IPA evaluations, ninth univariate evaluations) flipped individually |

Rules: no mutation may be derived from knowledge of a secret witness; no module may attempt to forge a proof, recover a key or exploit CR-03; findings that look like soundness bugs go to the user first.

## 6. Proof generation
For each circuit, with the pinned toolchain: `nargo execute --package circuit_<name> <witness>` then `bb prove -s ultra_honk --oracle_hash keccak [--zk] -b target/circuit_<name>.json -w target/<witness>.gz -o <dir>` (Keccak is mandatory: a Poseidon2-transcript proof "verifies locally then fails on-chain" [P: OZ `sdk/proving.md`]; `--zk` iff the flavour is ZK). Builders: `sik_zkd_driver::commands`, unit-tested without binaries.
Witness sources are an open question: **register** is solvable from OZ's published fixtures [P: with `sk=0xdead`, `addr_f=0xbeef`, `Y` from `scalar_mul.json`, `PVK` from `pvk_from_vk.json`, any `acct_f`, `nargo execute` solved the witness and bb produced and verified proofs, 2026-10-31]; the other five need real balances/commitments/ciphertexts and are spike ZKD-005. Witnesses MUST be synthetic throwaway values: never real keys, never mainnet data (G-SECRETS).

## 7. Witness-hiding sanity statistic
For each circuit and flavour, prove the **same witness** N >= 5 times (default 5). Non-ZK: all N proofs byte-identical (`distinct == 1`, `mean_word_difference == 0`). ZK: all N proofs pairwise different (`distinct == N`, `mean_word_difference > 0`). **Measured 2026-10-31 for `register`** [P]: two non-ZK proofs identical (0 of 456 words differ); two ZK proofs differ in 281 of 507 words. Output rows go to `witness_hiding[]` and the report prints `WITNESS_HIDING_DISCLAIMER`. The statistic MUST NOT be described as evidence of zero-knowledge anywhere (code, docs, report, drafts).

## 8. Error and exit codes (`zkd`)
`0` success; `1` error or check failed (including any `pins check` problem, any VK mismatch, any toolchain mismatch); `2` usage (clap); `3` not implemented (ticket named on stderr). `zkd run` exits `1` if the matrix contains violations unless `--allow-violations` (ZKD-012); the report is written either way.

## 9. CLI
`zkd banner` | `zkd pins list` (TSV: id, repo, rev, crate_path) | `zkd pins check [--root DIR]` | `zkd circuits list` | `zkd circuits check CHECKOUT` | `zkd toolchain` (needs `NARGO`/`BB`) | `zkd report --input matrix.json --out-dir DIR` | `zkd run [--circuits ..] [--verifiers ..] [--repeats N] [--allow-violations]` (stub, ZKD-020). Every invocation prints the evidence notice and G-ZK status to stderr first.

## 10. Invariants (tested or to be tested)
- I1 `pins/*.json`, Rust constants, `scripts/zk-toolchain.sh` and the adapters' revs agree (tests: `circuit_pins_match_rust_constants`, `toolchain_script_agrees_with_pins_json`, `repository_adapters_agree_with_the_pins`).
- I2 `bb_prove` carries `--zk` iff the flavour is ZK, and always `--oracle_hash keccak`.
- I3 A crash is never reported as an adapter verdict; the host derives it.
- I4 Reports and JSON always carry the notice and gate status.
- I5 No third-party source is committed; `third_party/`, `.cache/`, `.toolchain/`, `adapters/*/target` are git-ignored.
- I6 No private key, mainnet datum or non-synthetic witness enters the repo (G-SECRETS).
