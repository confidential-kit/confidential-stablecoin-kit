# zk-diff-harness: SPEC (normative)

Status 2026-10-31. Tags: [P] primary source read or measured by the scaffold author on 2026-10-31, [S] secondary, [I] inference, [E] estimate, [U] unverified. Ticket ids are in `TASKS.md`. "MUST/SHOULD" per RFC 2119.

Amended 2026-12-01 by CSK-003 step S1 (sections 1, 2.2, 2.3, 2.4, 3.1, 3.3, 3.4, 4, 5a, 8, 9, 10). In text added then, [P] means read by the Lead on 2026-12-01 with `gh api` (recorded in `work/CSK-003/UPSTREAM-FACTS.md`) unless another date is given, and "upstream reports" marks a result upstream published that we have not reproduced.

Amended 2026-12-04 by CSK-003 step S7 (section 2.4: the "demonstrated against" column settled, and the JSON shape of `forgeries.json` stated).

Amended 2026-12-05 by the CSK-003 step S7 fix round (section 2.4 only: cache symlink rules after review findings R4 and R5, the forging-material bullet reworded after R6, the `f52bb4eb` fact corrected; the 2.4 table is unchanged).

Amended 2026-12-07 by the Spec owner before CSK-003 step S8b-1 (section 3.4 first paragraph only: `/3` named as the shipped schema and `/2` as historical, review finding A13; the schema path corrected to `schemas/zk-diff-harness/`; the unknown-key rule stated, review finding B4).

Amended 2026-12-07 by the Spec owner before CSK-003 step S8b-2 (section 2.4 only: the "Pinned combined value" paragraph added after the facts list, user decision option (a); the 2.4 table and `forgeries.json` are unchanged).

Amended 2026-12-07 by the Spec owner during CSK-003 step S8b-1 (section 3.4 first paragraph only: the `/2` rendering clause reworded to match what `zkd report` does, claims-audit finding E2; no table changed).

Amended 2026-12-07 by the Spec owner for CSK-005 (section 3.2: the "Host limits" bullet with the request deadline and the process-group rule; section 10: I9).

Amended 2026-12-07 by the Spec owner for CSK-005 (section 3.2 "Host limits" bullet and section 10 I9 only: the provisional markers removed; the text is frozen after the user approved `work/CSK-005/CONTRACT.md` (A1) and its defaults D1-D5 (A2), as recorded in that contract's "Approvals" block; no other wording, table or heading changed).

Amended 2026-12-07 by the Spec owner for the CSK-005 fix round (section 3.2 "Host limits" bullet and section 10 I9 only, after review findings R1-R5, R7 and R8a in `work/CSK-005/REVIEW.md`: no blocking reap after the kills, the completion rule tightened, a saturating deadline, helper-thread start failure, readers stop after the request returns, held resources named under "Not guaranteed", I9's exceptions aligned with section 3.2; no table or heading changed).

Amended 2026-12-07 by the Spec owner for the CSK-005 fix round (this header only: the provisional sentence removed from the fix-round amendment line above; the fix-round sentences in section 3.2 "Host limits" and section 10 I9 are frozen after the user approved the "Fix round (2026-12-07)" subsection of `work/CSK-005/CONTRACT.md` (A6), as recorded in that contract's "Approvals" block; no other wording, table or heading changed).

Amended 2026-12-07 by the Spec owner for CSK-005 fix item S1 (section 3.2 "Host limits" "Not guaranteed" and section 10 I9 only: one sentence naming an adapter exit first observed, and so reaped, at or after the deadline as the one exception to signalling the process group before the reap, and I9's exception list aligned; no table or heading changed).

Amended 2026-12-07 by the Spec owner for CSK-005 fix item S1 (this header only: the provisional sentence removed from the S1 amendment line above; the S1 sentence in section 3.2 "Host limits" "Not guaranteed" and the S1 clause in section 10 I9 are frozen after the user approved them (A8 in `work/CSK-005/CONTRACT.md`), as recorded in that contract's "Approvals" block; no other wording, table or heading changed).

Amended 2026-12-07 by the Spec owner for the CSK-005 claims audit (section 3.2 "Host limits" and section 10 I9 only, wording only after findings C1-C5 in `work/CSK-005/REVIEW-claims.md`: which crash details carry stderr; I9 says the group is sent `SIGKILL` instead of that no process survives, and names a slow-dying or newly forked process; a timed-out `info` request ends in an error that does not yet say "timeout"; helper-thread and exit-status errors do not say whether the group was signalled; "On the deadline" points to the late-reap exception; no behaviour, table or heading changed).

Amended 2026-12-07 by the Spec owner for the CSK-005 claims audit (this header only: the provisional sentence removed from the claims-audit amendment line above; the claims-audit sentences in section 3.2 "Host limits" and section 10 I9 are frozen, their inline provisional markers removed, after the user approved them (A9 in `work/CSK-005/CONTRACT.md`), as recorded in that contract's "Approvals" block; no other wording, table or heading changed).

Amended 2026-12-07 by the Spec owner before the CSK-003 step S8b-2 red step (sections 2.4, 3.3 and 3.4 only, prose only: in section 2.4 the "Report rule" sentence pointing to the section 3.4 list; in section 3.3 the sentence making a regression row whose `verdict` differs from its `expected` a violation listed under Violations; in section 3.4 the "Regression-row checks in `zkd report`" paragraph; no table changed). This line was missing when that text landed and is added with the freeze line below.

Amended 2026-12-07 by the Spec owner for CSK-003 step S8b-2 (this header, section 3.3 and section 3.4 only: the provisional markers removed from the section 3.3 regression-row sentence and the section 3.4 "Regression-row checks in `zkd report`" paragraph; that text and the section 2.4 "Report rule" sentence are frozen after the user approved the S8b-2 design decision and the SPEC changes it names, as recorded in the "Approved 2026-12-07 by the user" bullet of "S8b-2 design decision (user, 2026-12-07)" in `work/CSK-003/CONTRACT.md`; the step is split there into S8b-2a and S8b-2b, which changes no text here; no other wording, table or heading changed).

Amended 2026-12-07 by the Spec owner before the CSK-003 step S8b-3 red step (sections 2.4 and 3.4 only, prose only: in section 2.4 the "Unique ids and the Rust loader" paragraph, review findings E4 and E5 in `work/CSK-003/REVIEW-S8b2a.md`; in section 3.4 the "Regression artefacts are not cells" paragraph, finding E3, taken into S8b-3 by the user's decision of 2026-12-07 recorded there; no table changed).

Amended 2026-12-08 by the Spec owner for CSK-003 step S8b-3 (this header and sections 2.4 and 3.4 only: the provisional sentence removed from the S8b-3 amendment line above, and the inline provisional markers removed from the section 2.4 "Unique ids and the Rust loader" paragraph and the section 3.4 "Regression artefacts are not cells" paragraph; that text is frozen after the user's approval of 2026-12-08, as recorded by the Lead in the "Approved 2026-12-08 by the user" line of "S8b-3 additions from the S8b-2a reviews (2026-12-07)" in `work/CSK-003/CONTRACT.md`. By the same decisions the step is split into S8b-3a and S8b-3b, so the section 2.4 paragraph now names S8b-3a, and that paragraph gains the path rule: the loader also refuses a `files[].path` with an empty, `.` or `..` component, so path components leave its list of rules checked only by the locked test. No table changed; no other wording or heading changed).

Amended 2026-12-08 by the Spec owner (claims audit of CSK-003 S8b-2a, approved by the user, recorded by the Lead): step prefixes and one pointer fix; no rule changed. Sections 2.4, 3.3 and 3.4 only, after findings F1, F2, F6 and F9 of the S8b-2a section of `work/CSK-003/REVIEW-claims.md`: the section 3.3 row-violation listing and the section 3.4 "None recorded." sentence say they apply from step S8b-2b; the section 3.4 "Regression artefacts are not cells" bullets name step S8b-3a for the `zkd report` refusal, the `zkd run` writer check and the cell-hash parse, and step S8b-3b for the regression family; the section 3.4 row checks say `forgeries.json` "as compiled into the binary"; the section 2.4 "Unique ids and the Rust loader" paragraph points at the paragraph above instead of "this paragraph". No table or heading changed.

## 1. Purpose, claims, non-claims

**Purpose.** Produce reproducible evidence about third-party **ZK-flavour UltraHonk verifiers for Soroban**, tested against OpenZeppelin's six confidential-token circuits (`stellar-contracts` tag `v0.8.0`). The evidence is a Markdown report and a JSON result matrix meant for the reviewers who decide whether a verifier is merged (Nethermind, for `rs-soroban-ultrahonk`) and adopted (OpenZeppelin, for `stellar-confidential`'s verifier dependency).

**Claims this project may make** (when the matrix supports them): verifier V accepted / rejected input X on circuit C at commit R with toolchain T; V and the native `bb` reference agree or disagree on X; V's CPU and memory for the call were N and M in the Soroban test host; ZK proofs of one witness differed and non-ZK proofs did not.

**Non-claims (MUST appear in every report, see `sik_zkd_core::EVIDENCE_NOTICE`):**
1. Not an audit. Not a proof of soundness, completeness or zero-knowledge of any verifier or of Barretenberg's `--zk` mode.
2. The statistical check (section 7) is a witness-hiding **sanity** check. Differing proofs are necessary for zero-knowledge, not sufficient.
3. Gate **G-ZK stays closed** until a ZK verifier is merged upstream, released, adopted by the token in use, and independently audited (`docs/GATES.md`). Nothing here opens it.
4. **Adoption needs Nethermind and OZ.** OZ's mechanism is "depend on Nethermind's published crate" [P: OZ issue #823, PR #943]; a harness result cannot change that. The harness exists to make their review cheaper and to show what has not been checked.
5. Budget numbers come from the Soroban test host on the machine that ran them, not from a network.
6. **Byte mutations cannot build a forgery.** Byte mutations, truncation, public-input tampering and seeded bit flips cannot construct an algebraically consistent forgery, so a clean negative suite is not evidence of soundness. The 2026-11-08 result ("0 of 2,220 exercised negative cells accepted") was measured on `nethermind_pr38` at `de1dfa75`, which was later shown forgeable [P: PR #38 comment by indextree, 2026-11-17]. Reports carry this item in their "What this run cannot catch" section; `EVIDENCE_NOTICE` is unchanged.

**Out of scope:** writing or porting a verifier; exploit, forgery, key-recovery or CR-03 analysis code (negative tests are verification-rejection tests only); recursive proofs; Poseidon2 or Starknet transcripts; flavours other than `UltraKeccak` and `UltraKeccakZK`; bb versions other than 0.87.0 in the main matrix (ticket ZKD-031 covers a second matrix); mainnet anything; contacting anyone (G-OUTREACH: text goes in `drafts/` and the user sends it). **One exception (C18):** published third-party forgery artefacts (section 2.4) are replayed byte for byte as regression cases (section 5a), with the user's approval (given 2026-12-01 for CSK-003). We never generate, modify, extend or submit them to any network, and we never run upstream's forging code or scripts.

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

Both profiles run stock bb 0.87.0; they are the **stock profiles**, and the value of `--prover-profile` and of the matrix header `prover_profile` (section 3.4) is one of these two ids. Stock bb 0.87.0 is itself in the affected range [P: zkVerify PR #441, merged 2026-11-02: "Every Barretenberg release before v5.0.0 ... is affected"], and upstream reports that stock `bb verify` accepts the published PR #38 forgery (section 2.4) [upstream `FORGERY.md` section 6]. The patched-prover profile (bb `0.87.0-libra-boundary`, which writes the fixed pin's ZK proof format) is deferred to milestone M3b.

Release assets are pinned by SHA-256 and verified **before** unpacking. **Measured 2026-10-31** [P]: all six OZ circuits compile under **both** nargo profiles (the manifests say `compiler_version = "=1.0.0"`) and `bb write_vk -s ultra_honk --oracle_hash keccak` yields a 1,760-byte key **byte-identical to OZ's committed `vks/*.vk.bin`** for all six, under both profiles. Without `--oracle_hash keccak` bb 0.87.0 writes 1,764 bytes (a 4-byte user-public-input count at offset 32) which OZ's script strips. `bb write_vk` has no `--zk` flag at 0.87.0; the same key verifies both flavours (checked for `register`: `bb verify` accepted a non-ZK proof without `--zk` and a ZK proof with `--zk`, and rejected each under the other setting). ZKD-004 turns this manual run into a regression test.

### 2.3 Verifiers (`pins/verifiers.json`)
| id | repo @ commit | licence (as read) | `soroban-sdk` | flavours | role |
|---|---|---|---|---|---|
| `nethermind_main` | `NethermindEth/rs-soroban-ultrahonk` @ `9aae9581eab7bc4c69209c0322e54e119ed3180e` (main, 2026-10-12; = crate 0.1.0 tag) | MIT OR Apache-2.0 | 28 | non-ZK | control |
| `nethermind_pr38` | `indextree/rs-soroban-ultrahonk` @ `5c0329ce09da3ff72efc86c5b3b6599d7ae4745a` (branch `feat/zk`, head of PR #38 when it was closed; contains fix `d9de33cfa8aa204e809491044c22814d20683a3a`) | MIT (as GitHub reports; `LICENSE-MIT` and `LICENSE-APACHE` both present, 2026-12-01); the workspace manifest at this rev says `MIT OR Apache-2.0` (2026-12-04) | 28 | both (`verify` infers flavour from proof length; `verify_with_flavor(&self, &Bytes proof, &Bytes pis, ProofFlavor)` enforces one [P: verifier source at this rev, read 2026-12-04 in CSK-003 S6]) | ZK port, PR closed upstream 2026-12-01; frozen branch |
| `nethermind_pr38_vulnerable` | `indextree/rs-soroban-ultrahonk` @ `de1dfa75cd6f86409eabb633ea741d0795e7b487` (head of PR #38 on 2026-07-11; still resolvable 2026-12-01) | MIT (as read 2026-10-31) | 26 | both (by proof length, or `verify_with_flavor`) | known-vulnerable control; forgery regression family only |
| `perch_zk` | `stellar-registry/perch` @ `2258433aa340428d65676cd269c8e4240674deb1` (main; `zk.rs` last changed 2026-10-09 in `9405bad`) | Apache-2.0 (vendored crate MIT) | 27 | both (separate `UltraHonkVerifier` / `UltraHonkZkVerifier`) | ZK delta, unaudited |

Notes on the two PR #38 rows [P]:
- **`nethermind_pr38` is a frozen branch.** PR #38 was closed unmerged on 2026-12-01; upstream is moving the verifier to Barretenberg 6.1.0 and Noir 1.0.0. The fix commit `d9de33cf…` (2026-11-17, "fix(zk): enforce the Libra boundary opening A(1) = 0") is an ancestor of the pin (GitHub compare API: `ahead`, `behind_by` = 0). The soroban-sdk version at the pin is 28.0.0 (workspace `Cargo.toml`), so the re-pin also moves its adapter from SDK 26 to 28. Upstream reports that the fix changes the ZK proof format: the fixed verifier rejects stock bb 0.87.0 ZK proofs.
- **Under this milestone (M3) the fixed pin is not exercised with honest ZK proofs.** Producing them needs the patched prover, which is deferred to milestone M3b. So the fixed pin's acceptance of fixed-format ZK proofs is untested by us. Its ZK cells under the stock profiles are expected `reject` (section 3.3) and say nothing about the fix.
- **`nethermind_pr38_vulnerable` is `de1dfa75`**, the commit the 2026-11-08 run measured. It is not the `feat/zk-fragile` head (`2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334`, 35 commits ahead of `de1dfa75`). It runs in the regression family (section 5a) and is left out of the full-matrix plan unless named in `--verifiers`.
- These rows landed in the spec first (CSK-003 S1). `pins/zk-diff-harness/verifiers.json`, the adapters and `VerifierId` took them in CSK-003 S3 and S5 (the `nethermind_pr38_vulnerable` entry and adapter at `de1dfa75`) and S6 (`nethermind_pr38` re-pinned to `5c0329ce`, its adapter moved to soroban-sdk 28). `zkd pins check` checks the pins file against the adapters, not this table. A test compares this table's id column with the pins file (C9); the other columns are not machine-checked against it.

Candidates not in the matrix, with reasons: `boundless_bb4` (bb 4.2.1, different VK size), `zicket_ultrazk` (app-embedded), `ghxst_verifier` (no licence, hard-coded logN=15). A pin MUST be a full 40-hex SHA. Verifiers MUST NOT be vendored (G-LICENCE); they are consumed as git dependencies of the adapters.

### 2.4 Published-forgery pins (`pins/zk-diff-harness/forgeries.json`)
Third-party forgery artefacts replayed byte for byte as regression cases (section 5a, C18). Only repo, rev, paths and SHA-256 are committed. The bytes are fetched on demand into `.cache/zk-diff-harness/forgeries/`, used only after every file's SHA-256 matches (I7), and never committed or republished. `forgeries.json` has the shape documented in the header of `crates/zkd-core/tests/forgery_pins.rs`, with every unknown key rejected (C10): a top-level object with `schema` (`zkd-pins-forgeries/1`), `checked_on` (`YYYY-MM-DD`), an optional `note` and `artefacts[]`, where each artefact has `id`, `repo` (`https://github.com/<owner>/<name>`), `rev` and `demonstrated_against` (each 40 lower-case hex), `publish_verdicts_for` (array of verifier ids), an optional `note` and `files[]`, and each file entry has exactly `role` (one each of `proof`, `public_inputs`, `vk`), `path` (relative to the repository root at `rev`, no empty, `.` or `..` components) and `sha256` (64 lower-case hex).

**Unique ids and the Rust loader** (review findings E4 and E5; the path rule added 2026-12-08 by the user's decision). Artefact `id` values are unique within `artefacts[]`. From CSK-003 step S8b-3a, the Rust loader (`sik_zkd_core::pins`) refuses, when it parses the file: a `role` that is not the JSON string `proof`, `public_inputs` or `vk`; a `files[]` that does not hold exactly one entry per role; a repeated artefact `id`; and a file `path` with an empty, `.` or `..` component (components are the parts between `/` characters, so an empty path and a leading, trailing or doubled `/` each give an empty component). The other value rules of the paragraph above (schema, date, `repo` form, hex shapes) are checked on the committed file by the locked test `crates/zkd-core/tests/forgery_pins.rs`, not by the loader.

**Cache symlinks** (added 2026-12-05, review findings R4 and R5). The cache root is the directory given to `scripts/zk-diff-harness/fetch-forgery.sh` with `--cache`, or the default above. The cache root itself MAY be a symlink or be reached through one. Below the cache root the script MUST NOT follow symlinks:
- If any directory component between the cache root and a pinned file's cache path is a symlink, the script fails with exit 1 and writes nothing through it (no file, no temporary file, no directory).
- If a pinned file's cache path is itself a symlink (to anything, or dangling), it is not accepted as cached. The script removes the link (never its target), then fetches the file and verifies its SHA-256 again, as for a missing file.

| id | source repo @ rev | file path | SHA-256 | demonstrated against | `publish_verdicts_for` |
|---|---|---|---|---|---|
| `pr38_libra_forged` | `indextree/rs-soroban-ultrahonk` @ `5c0329ce09da3ff72efc86c5b3b6599d7ae4745a` | `forgery/forged/proof` | `23663f19d37c1249eaa88f47d68eba47a4b63d63023dcc01108aa85295e396c5` | `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334` | `nethermind_pr38_vulnerable`, `nethermind_pr38` |
| `pr38_libra_forged` | `indextree/rs-soroban-ultrahonk` @ `5c0329ce09da3ff72efc86c5b3b6599d7ae4745a` | `forgery/forged/public_inputs` | `9267d3dbed802941483f1afa2a6bc68de5f653128aca9bf1461c5d0a3ad36ed2` | `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334` | `nethermind_pr38_vulnerable`, `nethermind_pr38` |
| `pr38_libra_forged` | `indextree/rs-soroban-ultrahonk` @ `5c0329ce09da3ff72efc86c5b3b6599d7ae4745a` | `forgery/forged/vk` | `d3acde72ad737231493bb6c2d6aab351184a9a16f8d88c799b02edf4b1927fc1` | `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334` | `nethermind_pr38_vulnerable`, `nethermind_pr38` |

Facts behind the rows [P]:
- Sizes: `proof` 16,224 B, `public_inputs` 32 B, `vk` 1,760 B. Git blobs at the rev: `837fb14dbbc798c8794a20bb1443b5d049b0a249`, `b68c955e77b24202666880f3d0066ec7b9dce152`, `cecd0a8cbf8e8479aef0287d84fa922d7aefbbcc`. The files came in with commit `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334` (2026-11-17) and are unchanged since: `git ls-tree` gives the same three blobs at `2b6a8eb9` and at the rev, and `git log 5c0329ce -- forgery/forged/{proof,public_inputs,vk}` lists only `2b6a8eb9` [P 2026-12-04: read by the Lead with local git on the fetched source; commands and outputs recorded 2026-12-05 in the S7 addendum of `work/CSK-003/UPSTREAM-FACTS.md`]. This corrects the 2026-12-01 text, which named `f52bb4eb3dddca3ce5fce3257ea4a30b85f8a879` (labelled "forgery fixtures" in S0). The forged files did not come in there, since `git log 5c0329ce -- forgery/forged/{proof,public_inputs,vk}` lists only `2b6a8eb9`. The subject of `f52bb4eb` is "build(circuits): commit ZK fixtures from the boundary-patched prover" (2026-11-17) [P 2026-12-05: `git log -1` by the Lead in cargo's git database, recorded in the same addendum]. The commit's file list was not recorded. Licence: the fork's (MIT as GitHub reports; `LICENSE-MIT` and `LICENSE-APACHE` both present).
- Upstream describes the artefact as a forged proof of `x = y = 2` against `assert(x != y)`, a test circuit of its own, not one of OZ's, and describes `forgery/forged/` as "the forged proof in the STOCK format: accepted by the pre-fix verifier, rejected by the fixed verifier".
- **Demonstrated against** (settled 2026-12-04 in CSK-003 S7; source: the S7 addendum of `work/CSK-003/UPSTREAM-FACTS.md`, read by the Lead from the fetched upstream source). The column names `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334`, the `feat/zk-fragile` head (2026-11-17) and the parent of the fix `d9de33cf…`. Basis [P 2026-12-04]: `git show --stat` of that commit shows it adding `forgery/forged/{proof,public_inputs,vk}` and `tests/forgery_test.rs`, and its message says `UltraHonkVerifier::verify` accepts the proof and that `forgery_test` asserts it (test `forged_zk_proof_verifies`). That is upstream's statement in a commit message; we have not run the test. Upstream's `FORGERY.md` names no commit (only "the pre-fix verifier"), and S0 recorded the published on-chain `Ok` against "the pre-fix verifier" without a commit.
- **Not recorded, so not claimed.** Upstream does not record the forged bytes being run on `de1dfa75`. Its `REPORT.md` says the analysis of the flaw was "written against commit `de1dfa7`" [P 2026-12-05: `git show <rev>:REPORT.md`, recorded in the S7 addendum of `work/CSK-003/UPSTREAM-FACTS.md`], which is about the flaw, not about these bytes [I: our reading]. The verifier source differs between `de1dfa75` and `2b6a8eb9` [P 2026-12-05: `git diff --stat`, recorded in the same addendum]. So the vulnerable control `nethermind_pr38_vulnerable` (`de1dfa75`, section 2.3) is not the commit this column names, and its `accept` in section 3.3 is an expectation that CSK-003 S11 is planned to measure (not run yet). D5 holds: if `de1dfa75` does not accept the artefact, the run stops and the user is told.
- **Upstream's forging material** (C18): `forgery/forge.sh`, `forgery/bb-libra-forgery.patch`, `forgery/forged_v2/` and `forgery/bb.zip`. Review finding R6 found this material on disk in cargo's git checkout of the verifier [S: review finding R6 in `work/CSK-003/REVIEW-S7.md`; not re-read by the Spec owner]. We infer the same on any machine where cargo has fetched the dependency, including its git database [I]. Our adapter build asks cargo for the dependency, so building the kit downloads these files; it is not a deliberate fetch of them. What we claim, beyond that download by cargo: no script or code in this kit fetches them into the harness cache, and none reads, copies or runs them. They are never pinned (`forgeries.json` names only the three `forgery/forged/` files), and `fetch-forgery.sh` copies only pinned paths. The pins file is checked by `crates/zkd-core/tests/forgery_pins.rs`; the rest of the claim rests on review, not on a test of every code path. We make no claim about whether anything else on a machine has read or run them.

**Pinned combined value** (added 2026-12-07 before CSK-003 step S8b-2; the user chose option (a) on 2026-12-07, recorded under "Re-approval" in `work/CSK-003/CONTRACT.md`). It is the reference for the regression row field `artefact_sha256` (section 3.4).
- **Definition.** SHA-256 of the three pinned files concatenated in the order `vk || proof || public_inputs`, each file's bytes exactly as presented to the verifier: no separator, no length prefix, no header strip, no re-encoding. This is the same byte order as the cell field `input_sha256` (section 3.4).
- **Value.** `pr38_libra_forged`: `67dce9b3e64cb4fb8d7d383eecbc46307b7dcf84bf3364bf6f847b58c0ae4f53`, over 18,016 bytes (1,760 + 16,224 + 32, the file sizes above).
- **Source.** [P 2026-12-07: measured by the Lead with `cat vk proof public_inputs | sha256sum` on the cached files, after `scripts/zk-diff-harness/fetch-forgery.sh` exited 0 with all three per-file SHA-256s matching `forgeries.json`; command and output in the S8b addendum of `work/CSK-003/UPSTREAM-FACTS.md`]. Not re-measured by the Spec owner.
- **Where it is kept.** In this spec, only here (the measurement record is the addendum named above). `forgeries.json` keeps the shape stated above (one SHA-256 per file), which the locked test `crates/zkd-core/tests/forgery_pins.rs` fixes, so the combined value is not added to it. This paragraph is not part of the 2.4 table, which that test reads.
- **Report rule (CSK-003 S8b-2).** `zkd report` MUST refuse a matrix (exit `1`, section 8) that has a regression row whose `artefact_sha256` differs from the pinned combined value for its `artefact_id`. A row whose `artefact_id` has no pinned combined value in this paragraph is refused the same way. This is one of the `zkd report` row checks listed in section 3.4.
- **Run rule (CSK-003 S8b-3).** The regression family MUST present the pinned file bytes unchanged (section 5a, "Inputs"), so that the `artefact_sha256` written by `zkd run` equals this value. If an adapter needs a transformed byte form, the value no longer means "as presented": S8b-3 stops with `BLOCKED(spec: artefact_sha256 definition)` and this spec is changed first (S8b addendum of `work/CSK-003/UPSTREAM-FACTS.md`).

## 3. Data shapes

### 3.1 Byte layouts (bb 0.87.0, Keccak oracle)
- **VK**: 1,760 bytes: 32-byte header (four big-endian u64) + 27 G1 points of 64 bytes (`x||y`, big-endian) [P: OZ `vks/README.md`; reproduced above].
- **Proof**: non-ZK `UltraKeccak` 456 words x 32 = **14,592 bytes**; ZK `UltraKeccakZK` 507 words x 32 = **16,224 bytes** [P: sizes of files written by `bb prove` for `register`, 2026-10-31; matches the verifiers' constants]. The proof file contains the 16 pairing-point words and excludes the caller's public inputs.
- **Public inputs**: concatenated big-endian 32-byte field elements, caller inputs only (`register`: 192 bytes = 6 words) [P: file written by `bb prove`].
- **Fixed pin's ZK format (`nethermind_pr38` @ `5c0329ce`)**: the length is **unchanged**, 507 words = 16,224 bytes; the VK stays 1,760 bytes [P 2026-12-01: every committed proof at that rev is 16,224 B and every VK 1,760 B; upstream: "the proof stays 507 words" after the fix]. The content differs: upstream reports that the fixed verifier rejects stock bb 0.87.0 ZK proofs. So length does not tell the stock and fixed ZK formats apart, and every result names its prover profile (section 3.4). No new proof-length constant is needed [P 2026-12-04: at `5c0329ce` the crate defines `PROOF_BYTES` = 14,592 and `ZK_PROOF_BYTES` = 507 x 32 = 16,224, and the adapter's compile-time asserts on both values pass after the CSK-003 S6 re-pin: `work/CSK-003/logs/build-adapters-check-S6.log`, `work/CSK-003/logs/check-S6.log`]. We have not measured a fixed-format proof ourselves: making one needs the patched prover, deferred to milestone M3b.

### 3.2 Adapter protocol `zkd-adapter/1`
One JSON object per line on stdin, one on stdout; types in `crates/zkd-core/src/adapter.rs`. Requests: `{"op":"info"}` and `{"op":"verify","vk_hex":..,"proof_hex":..,"public_inputs_hex":..,"require_flavour":null|"ultra_keccak"|"ultra_keccak_zk"}`. Responses: `info` (protocol, verifier id, `verifier_rev`, `soroban_sdk_major`, flavours) and `verify` (`verdict` in `accept|reject|unsupported`, `reject_kind`, `detail` verbatim, `cpu_instructions`, `memory_bytes`). Hex is lowercase without `0x`.
- An adapter MUST NOT report `crash`. The host assigns `crash` when the process exits non-zero, is killed, times out, prints unparseable output, or cannot start. A panic or Soroban host trap inside a verifier is therefore a `crash`.
- An adapter MUST print `verifier_rev` equal to the commit in `pins/verifiers.json` and `Cargo.toml`; `zkd pins check` enforces this.
- CPU/memory are the Soroban test-host budget charged to **one invocation of a probe contract** that wraps the verifier, compiled to `wasm32v1-none` (VM instantiation, VK parsing and verification; registration excluded). Decided in ZKD-008, see `docs/metering.md` (2026-11-08). The earlier wording ("verification call only") is superseded: native calls would meter host functions only and understate cost.
- A trap inside the probe Wasm makes the adapter exit with status 70 and the reason on stderr; the host records `crash`. `info` also reports `probe_wasm_sha256`.
- **Host limits** (ZKD-009; Unix hosts only, the kit is built and tested on Linux, and nothing here is specified for other hosts). The host keeps at most 1 MiB of stdout and copies the first 4 KiB of stderr into the crash `detail` only for a timeout, a non-zero exit, an exit by signal or a missing exit status (ZKD-009).
  - **Process group.** The host starts each adapter as the leader of a new process group. A process the adapter starts belongs to that group unless it leaves it (`setsid`, `setpgid`).
  - **Deadline.** Each request has one wall-clock deadline: the request timeout (default 120 s; `zkd run --timeout <seconds>`) counted from the spawn. Writing the request to the adapter's stdin, waiting for the adapter to exit, and reading stdout and stderr to end-of-file all count against it. A timeout too large to add to the spawn time saturates to a far-future deadline (in effect, no deadline); the request does not fail or panic because of it.
  - **Complete exchange.** The host classifies a reply (a verdict from stdout, or a crash for a non-zero exit, a signal or unparseable output) only if, before the deadline, the adapter exited and both stdout and stderr reached end-of-file. The host must observe all three before the deadline: an exit or end-of-file first observed at or after the deadline does not count, and the request is then handled as on the deadline.
  - **On the deadline** (exchange not complete; for an adapter exit first observed at or after the deadline, see "Not guaranteed"): the host sends `SIGKILL` to the adapter's whole process group before it reaps the adapter, then kills the adapter, then waits at most one fixed grace period, in total, for the adapter's exit and the output readers. The host never blocks on reaping: it reaps the adapter only if it observes the exit within the grace period, and otherwise returns and leaves the adapter unreaped. The verdict is `crash` with `detail` starting `timeout after`; stdout is never parsed on this path. An `info` request on this path ends in an error, never an `Info` reply, and that error does not yet say "timeout" (TASKS ZKD-009, follow-up R9). This also applies when the adapter had already exited with a well-formed reply but a descendant kept stdout or stderr open past the deadline. If the host cannot start one of its helper threads (for example the stdin writer or an output reader) after the adapter has started, it stops the adapter by the same sequence and the request ends in an error (for `verify`, a `crash`), never a panic.
  - **Bounded return.** A request returns no later than the deadline plus the grace period plus the time taken to send the group signal. The bound also holds when a descendant has left the group and when the adapter cannot be reaped within the grace period. Once a request has returned, the host no longer listens to its output readers: a reader stops at its next completed read, including a reader that has reached its cap.
  - **Not guaranteed.** A descendant that left the adapter's process group is not signalled and may outlive the request. A descendant that closed or redirected its stdout and stderr, and outlives an adapter that exited before the deadline, is not signalled. If the group signal cannot be sent, the host still kills the adapter, returns within the bound, and says in `detail` that the process group was not signalled. One exception to signalling the group before the reap: an adapter exit first observed at or after the deadline is reaped by the same call that observes it (the host's standard process API reports and reaps an exit in one step, and observing an exit without reaping it would need `unsafe` code or a new dependency [I]), so on that path the host sends no group signal, because the adapter's id may already name a reused process group; the request is still `crash` with `detail` starting `timeout after`, stdout is not parsed, and `detail` says that the process group was not signalled. A traced adapter or group member (under `ptrace`, for example a debugger) may not die or become reapable until its tracer releases it [I]; the host does not wait for it past the grace period, and an adapter left unreaped stays a zombie until the host exits [I]. While a descendant (one that left the group, or one that outlives an adapter that exited) holds any of the adapter's pipes open, the host keeps the thread on that pipe, its file descriptor and the request's memory (for example the request line held by a blocked stdin writer); these are not released when the request returns and can accumulate across the requests of one run. A group member that has been sent `SIGKILL` may take time to die (for example one in uninterruptible sleep), and a process forked while the group signal is being delivered may survive it [I]. If the host cannot start one of its helper threads, or cannot read the adapter's exit status, the request ends in an error whose `detail` does not say whether the process group was signalled.

### 3.3 Verdicts and expectations
`Verdict` = `accept | reject | crash | unsupported`. A **violation** is a cell whose verdict differs from its `expected` (`accept`, `reject`, or `none`). A `crash` on a case that expects `reject` IS a violation: a verifier should reject malformed input, not trap. Expectations:
- Valid proof of flavour F on verifier V under prover profile P: `expected_for_valid_proof(V, F, P)` from the table below. This replaces the earlier rule "`accept` iff F is in V's claimed flavours": the fixed `nethermind_pr38` claims both flavours but rejects stock ZK proofs. The control (`nethermind_main`) MUST reject every ZK proof.
- Every negative case: `reject`.
- Cases for flavours a verifier does not claim and that are not tied to a claim: `none`.

**Expectation table** `expected_for_valid_proof(verifier, flavour, prover_profile)`. It is total over the verifier ids and stock profiles of section 2, and a test compares it with the code (C9).

| verifier | flavour | prover_profile | expected | label |
|---|---|---|---|---|
| `nethermind_main` | `ultra_keccak` | `oz` | `accept` | claimed flavour |
| `nethermind_main` | `ultra_keccak` | `nethermind` | `accept` | claimed flavour |
| `nethermind_main` | `ultra_keccak_zk` | `oz` | `reject` | control: non-ZK only |
| `nethermind_main` | `ultra_keccak_zk` | `nethermind` | `reject` | control: non-ZK only |
| `nethermind_pr38` | `ultra_keccak` | `oz` | `accept` | claimed flavour |
| `nethermind_pr38` | `ultra_keccak` | `nethermind` | `accept` | claimed flavour |
| `nethermind_pr38` | `ultra_keccak_zk` | `oz` | `reject` | format change, upstream fix (not a regression) |
| `nethermind_pr38` | `ultra_keccak_zk` | `nethermind` | `reject` | format change, upstream fix (not a regression) |
| `nethermind_pr38_vulnerable` | `ultra_keccak` | `oz` | `accept` | claimed flavour |
| `nethermind_pr38_vulnerable` | `ultra_keccak` | `nethermind` | `accept` | claimed flavour |
| `nethermind_pr38_vulnerable` | `ultra_keccak_zk` | `oz` | `accept` | claimed flavour |
| `nethermind_pr38_vulnerable` | `ultra_keccak_zk` | `nethermind` | `accept` | claimed flavour |
| `perch_zk` | `ultra_keccak` | `oz` | `accept` | claimed flavour |
| `perch_zk` | `ultra_keccak` | `nethermind` | `accept` | claimed flavour |
| `perch_zk` | `ultra_keccak_zk` | `oz` | `accept` | claimed flavour |
| `perch_zk` | `ultra_keccak_zk` | `nethermind` | `accept` | claimed flavour |

Basis of the rows: `nethermind_main`, `perch_zk` and `de1dfa75` (now `nethermind_pr38_vulnerable`) under `oz` match the 2026-11-08 run [P: `reports/zk-diff-harness/latest/report.md`]. The `nethermind` rows follow because both stock profiles use the same bb 0.87.0 and byte-identical VKs (section 2.2) [I]. The fixed `nethermind_pr38` ZK rows follow upstream's report that the fixed verifier rejects stock-format ZK proofs; its non-ZK rows are the approved contract's proposal [I], first measured in CSK-003 S11. If a run disagrees with a row, that is a violation to report, not a reason to edit the row. The patched-prover profile and its rows are deferred to milestone M3b.

**Uninformative negative cells.** A negative cell is *uninformative* when its base proof is not accepted by that verifier, that is, when `expected_for_valid_proof(verifier, base flavour, prover_profile)` is `reject`. The report marks such cells "base proof not accepted: uninformative" and does not count them toward "invalid inputs rejected". The flag changes labels and counts only; the violation rule above still applies to every cell. Under the stock profiles this covers the fixed `nethermind_pr38` with ZK base proofs and, by the same rule, `nethermind_main` with ZK base proofs. The Perch-with-patched-proofs case is deferred to milestone M3b with the patched-prover profile.

**Regression expectations** (section 5a, C7, C18):

| verifier | artefact | expected | a different verdict means |
|---|---|---|---|
| `nethermind_pr38_vulnerable` | `pr38_libra_forged` | `accept` | violation: the regression test is not real; stop and tell the user (D5) |
| `nethermind_pr38` | `pr38_libra_forged` | `reject` | an `accept` stops the run with exit 4 (C18); a `crash` or `unsupported` is a violation |

A regression row (section 3.4) whose `verdict` differs from its `expected` is a violation in the same sense as a cell; from CSK-003 step S8b-2b, `report.md` lists it under Violations with the cells.

**Stop rule (C18).** An `accept` of a regression artefact by any verifier other than `nethermind_pr38_vulnerable` stops the run with exit `4` (section 8), in `zkd run` and in `zkd forgery replay --private`. `--allow-violations` does not apply to it. The Lead tells the user; nothing is committed or published until the user decides.

### 3.4 Result matrix
`schemas/zk-diff-harness/result-matrix.schema.json` (JSON Schema 2020-12) defines `zkd-result-matrix/3`, the shipped schema (its `title` and `schema` const are `zkd-result-matrix/3`); `/3` is the `/2` shape below plus the additions listed after it. `zkd-result-matrix/2` is historical: `zkd report` renders a `/2` file without upgrading it (it writes only `report.md` and `report.json` to the output directory, never writes `/3` fields into a `/2` document and never writes `matrix.json`; it does not check that the output directory differs from the input's location), and a `/2` file is not validated against the shipped schema. The `/2` shape (2026-11-08: `/2` adds three cell fields, `required_flavour`, `input_sha256` = SHA-256 of `vk || proof || public_inputs` as presented, and `oracle_verdict` = the native `bb verify` verdict for the same bytes, `accept` or `reject`, null if not run): header (`notice`, `gate_status`, `toolchain`, `circuits_rev`, `generated_on`), `verifiers[]` (repo, rev, licence, audit status), `cells[]` (verifier, circuit, proof_flavour, case = `"positive"` or `{"negative": "<mutation>"}`, expected, verdict, reject_kind, detail, cpu_instructions, memory_bytes) and `witness_hiding[]`. **Unknown keys.** Every matrix object has `additionalProperties: false` in the schema: the document, each `verifiers[]` record, each `cells[]` cell and its `{"negative": ..}` case object, each `witness_hiding[]` row and each `regressions[]` row. The code that parses a matrix, `/2` or `/3`, MUST refuse a key the object does not define (enforced in code from CSK-003 step S8b-1, review finding B4). The report generator MUST refuse a matrix whose `notice` or `gate_status` differs from the constants in `sik_zkd_core`. `cargo test -p sik-zkd-report` keeps the schema's `required` lists in sync with the Rust types; ZKD-026 adds full validation.

**`zkd-result-matrix/3`** (CSK-003) adds to `/2`:
- header `prover_profile`: `oz` or `nethermind` (section 2.2). C15: the proof format is named in every result;
- `regressions[]`: one row per published verifier per artefact (section 5a) with `verifier`, `artefact_id`, `artefact_sha256` (SHA-256 of `vk || proof || public_inputs` as presented, the same definition as the cell field `input_sha256`), `source_rev`, `expected`, `verdict`, `reject_kind`, `detail`, `cpu_instructions`, `memory_bytes`. Rows carry no `oracle_verdict` (section 4);
- the verifier enum gains `nethermind_pr38_vulnerable`.

`zkd report` MUST still render a `/2` file (the 2026-11-08 run) as before. A `/2` file has no `prover_profile` and no `regressions[]`; the report says so rather than inventing values.

**Regression-row checks in `zkd report`.** Before it creates the output directory or writes any file, `zkd report` checks every `regressions[]` row against the pins and refuses the matrix (exit `1`, section 8; no directory created, no file written) if any of these fails:
- `artefact_id` equals the `id` of an artefact in `pins/zk-diff-harness/forgeries.json` as compiled into the binary, and `source_rev` equals that artefact's `rev`;
- `artefact_sha256` equals the pinned combined value for that `artefact_id` (section 2.4, "Pinned combined value"); an `artefact_id` with no pinned combined value is refused;
- `verifier` is in that artefact's `publish_verdicts_for` (section 5a);
- `expected` equals the section 3.3 regression expectation for that verifier and artefact.

A `/2` file has no rows, so these checks pass for it. They do not require a row for every verifier in `publish_verdicts_for` and do not refuse a repeated row. They belong to the `zkd report` command, not to the renderers: a program that calls `sik_zkd_report::to_markdown` or `to_json` directly gets the other checks of this section but not these. From CSK-003 step S8b-2b, `report.md` lists a row whose `verdict` differs from its `expected` under Violations (section 3.3), and prints "None recorded." there only when no cell and no row is a violation.

**Regression artefacts are not cells** (review finding E3). A verdict on a regression artefact (section 2.4) appears only as a `regressions[]` row for a verifier in that artefact's `publish_verdicts_for` (section 5a). The row checks above read only `regressions[]`, so without this rule the same verdict written as a cell would pass them, and the publication rule of C18 and G-OUTREACH could be sidestepped through the cell table.
- From CSK-003 step S8b-3a, `zkd report` refuses the matrix (exit `1`, section 8; checked with the row checks, so no directory is created and no file written) if a cell's `input_sha256` equals a pinned combined value (section 2.4), or a cell's case is `{"negative": "<name>"}` with `<name>` equal to the `id` of an artefact in `pins/zk-diff-harness/forgeries.json`. This applies to `/2` and `/3` alike: a `/2` file has cells too, and exempting it would move the sidestep there.
- `zkd run` never writes a regression artefact as a cell. From CSK-003 step S8b-3a, its `matrix.json` writer applies the same check and refuses the document (exit `1`), creating and writing nothing. The regression family that replays the artefacts, and its test that it writes no such cell, arrive in CSK-003 step S8b-3b.
- Both comparisons are exact: byte for byte, no case folding, no trimming. So that this is enough for the hash, the code that parses a matrix, `/2` or `/3`, MUST refuse a cell `input_sha256` that is neither empty nor 64 lower-case hex digits (the schema's pattern `^([0-9a-f]{64})?$`; enforced in code from CSK-003 step S8b-3a). The 2026-11-08 `/2` file meets this and has no cell this rule refuses [P 2026-12-07: all 2,268 `input_sha256` values in `reports/zk-diff-harness/latest/matrix.json` match the pattern, and neither the artefact id nor the pinned combined value occurs under `reports/`; regex searches by the Spec owner].
- The refusal names the cell's position in `cells[]` and the field that matched (`input_sha256` or `case`). It does not print the cell's verifier, verdict, `detail` or the matched value, so the error text carries no unpublished verdict into a log.
- Limit: the check knows an artefact only by its pinned combined value and its exact id. A hand-written cell that stands for the same bytes under another name and with another or empty `input_sha256` passes; `zkd report` cannot tell which bytes a cell stands for. As with the row checks, the renderers do not run this check.

## 4. Differential comparison
For each circuit, flavour and witness: obtain the native reference verdict (`bb verify`, flags `-s ultra_honk --oracle_hash keccak [--zk] -k -p -i`, confirmed against `bb verify --help` 2026-10-31 [P]) and each verifier's verdict. Report:
1. **Accept/reject agreement** across verifiers and against `bb`. Disagreement on a *valid* proof is a correctness finding for the verifier; accept on an *invalid* one is a soundness finding (report immediately; do not publish details beyond the case name and bytes needed to reproduce, and route through the user).
2. **Public-input handling**: wrong count, wrong order (a permutation of same-typed inputs is a well-formed vector that states a different statement [P: OZ `sdk/proving.md`]), non-canonical elements, misaligned length. Compare the *reject class* (`invalid_input` vs `sumcheck_failed` vs `shplonk_failed`) across verifiers; differing classes are informational, differing verdicts are findings.
3. **VK equality across flavours**: the bytes used for ZK verification MUST equal the committed OZ key, and one key MUST verify both flavours on every verifier that claims both. This tests OZ's statement that the ZK switch "changes the proving recipe and the verifier dependency, not the circuits or the verification keys" [P: OZ README], which holds only for ZK at bb 0.87.0 [P: nethermind_zk_stance.md section 5.5].
4. **Resources**: CPU and memory for each positive case, summarised against 400,000,000 instructions and 41,943,040 bytes [P: `stellar network settings` 2026-10-29, via `zk_verifier_deep_dive.md`; validator-configurable, re-read before use].

**The oracle is per prover profile** (CSK-003). The native reference is the bb of the run's prover profile; under the stock profiles that is stock bb 0.87.0. Agreement with stock bb is **not** a pass criterion for ZK proofs on fixed pins: stock bb 0.87.0 is itself in the affected range [P: zkVerify PR #441], and upstream reports that it accepts the published forgery. A disagreement between the fixed `nethermind_pr38` and stock bb on a ZK proof is expected (section 3.3) and is not a correctness finding. Agreement with the oracle is a consistency check, never ground truth. The oracle is not run on regression artefacts (section 5a).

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

## 5a. Regression family and publication rule (C7, C18)
The regression family replays each published artefact of section 2.4 byte for byte. It complements section 5: byte mutations cannot build an algebraically consistent forgery (non-claim 6); a published one can be replayed.
- **Inputs.** The pinned `vk`, `proof` and `public_inputs` files, unchanged, with `require_flavour` = null. Before any verifier sees them, every file's SHA-256 MUST match `pins/zk-diff-harness/forgeries.json` (I7); on a missing file or a mismatch `zkd run` and `zkd forgery replay` exit `1` without running any verifier.
- **Public verdicts.** `zkd run` adds one `regressions[]` row (section 3.4) for each verifier in the artefact's `publish_verdicts_for` (`nethermind_pr38_vulnerable`, `nethermind_pr38`), with the expectations of section 3.3. Upstream has already published how both PR #38 commits treat this artefact.
- **Everything else is private-first.** A verifier not in `publish_verdicts_for` never appears in `matrix.json`, `report.md`, `report.json` or `run.json` for a regression artefact, not even as a "withheld" count. Its verdict is obtained only with `zkd forgery replay --private --verifiers <ids>`, which writes only under `.cache/zk-diff-harness/private/` (I8; gitignored) and exits `0` if every named verifier rejects, `4` on any accept.
- **On an unexpected accept** (section 3.3 stop rule): stop and tell the user (C18, G-OUTREACH). A private draft for that verifier's maintainers may be written only under `.cache/zk-diff-harness/private/`. Nothing about it goes into any tracked file.
- **Never submitted.** No regression artefact is sent to testnet or any other network. Upstream already published the testnet acceptance; we do not repeat it.
- **Limits.** One artefact is not a class: a reject shows how a verifier treats these exact bytes, not that it lacks the flaw. The fixed pin most likely rejects the artefact on format alone, so its `reject` is a format result, not evidence that the A(1) = 0 check works.

## 6. Proof generation
For each circuit, with the pinned toolchain: `nargo execute --package circuit_<name> <witness>` then `bb prove -s ultra_honk --oracle_hash keccak [--zk] -b target/circuit_<name>.json -w target/<witness>.gz -o <dir>` (Keccak is mandatory: a Poseidon2-transcript proof "verifies locally then fails on-chain" [P: OZ `sdk/proving.md`]; `--zk` iff the flavour is ZK). Builders: `sik_zkd_driver::commands`, unit-tested without binaries.
Witness sources are an open question: **register** is solvable from OZ's published fixtures [P: with `sk=0xdead`, `addr_f=0xbeef`, `Y` from `scalar_mul.json`, `PVK` from `pvk_from_vk.json`, any `acct_f`, `nargo execute` solved the witness and bb produced and verified proofs, 2026-10-31]; the other five need real balances/commitments/ciphertexts and are spike ZKD-005. Witnesses MUST be synthetic throwaway values: never real keys, never mainnet data (G-SECRETS).

## 7. Witness-hiding sanity statistic
For each circuit and flavour, prove the **same witness** N >= 5 times (default 5). Non-ZK: all N proofs byte-identical (`distinct == 1`, `mean_word_difference == 0`). ZK: all N proofs pairwise different (`distinct == N`, `mean_word_difference > 0`). **Measured 2026-10-31 for `register`** [P]: two non-ZK proofs identical (0 of 456 words differ); two ZK proofs differ in 281 of 507 words. Output rows go to `witness_hiding[]` and the report prints `WITNESS_HIDING_DISCLAIMER`. The statistic MUST NOT be described as evidence of zero-knowledge anywhere (code, docs, report, drafts).

## 8. Error and exit codes (`zkd`)
`0` success; `1` error or check failed (including any `pins check` problem, any VK mismatch, any toolchain mismatch); `2` usage (clap); `3` not implemented (ticket named on stderr); `4` (CSK-003) a forgery or regression artefact was accepted by a verifier not expected to accept it: the run stops and the user is told (C18; section 3.3 stop rule; `--allow-violations` does not apply). `zkd run` exits `1` if the matrix contains violations unless `--allow-violations` (ZKD-012); the report is written either way. Exit `4` is different: the run stops where the accept happened, and section 3.3's stop rule applies to whatever was already written. The same codes as a table:

| code | meaning |
|---|---|
| `0` | success |
| `1` | error or check failed, or violations without `--allow-violations` |
| `2` | usage (clap) |
| `3` | not implemented (ticket named on stderr) |
| `4` | a regression artefact was accepted by a verifier other than `nethermind_pr38_vulnerable`; stop and tell the user (C18) |

## 9. CLI
`zkd banner` | `zkd pins list` (TSV: id, repo, rev, crate_path) | `zkd pins check [--root DIR]` | `zkd circuits list` | `zkd circuits check CHECKOUT` | `zkd toolchain` (needs `NARGO`/`BB`) | `zkd report --input matrix.json --out-dir DIR` | `zkd run [--circuits ..] [--verifiers ..] [--repeats N] [--allow-violations]` (stub, ZKD-020). Every invocation prints the evidence notice and G-ZK status to stderr first.

Added by CSK-003:
- `zkd run --prover-profile <oz|nethermind>` names the stock profile (section 2.2); the value is written to the matrix header `prover_profile`. The patched-prover profile is deferred to milestone M3b.
- `zkd forgery fetch` fetches the artefacts of section 2.4 into `.cache/zk-diff-harness/forgeries/` and checks every SHA-256 before use (I7); `scripts/zk-diff-harness/fetch-forgery.sh` does the same and exits `1` on a mismatch.
- `zkd forgery replay --private --verifiers <ids>` (section 5a): writes only under `.cache/zk-diff-harness/private/`; exits `0` if every verifier rejects, `4` on any accept.
- Scratch defaults live under `.cache/zk-diff-harness/` (gitignored):

| command or test | flag | default |
|---|---|---|
| `zkd run` | `--work` | `.cache/zk-diff-harness/run` |
| `zkd circuits witness` | `--out-dir` | `.cache/zk-diff-harness/witnesses` |
| `zkd circuits reproduce-vks` | `--work` | `.cache/zk-diff-harness/reproduce-vks` |
| `crates/zkd-driver/tests/native.rs` | scratch dir | `.cache/zk-diff-harness/native-test` |

## 10. Invariants (tested or to be tested)
- I1 `pins/*.json`, Rust constants, `scripts/zk-toolchain.sh` and the adapters' revs agree (tests: `circuit_pins_match_rust_constants`, `toolchain_script_agrees_with_pins_json`, `repository_adapters_agree_with_the_pins`).
- I2 `bb_prove` carries `--zk` iff the flavour is ZK, and always `--oracle_hash keccak`.
- I3 A crash is never reported as an adapter verdict; the host derives it.
- I4 Reports and JSON always carry the notice and gate status.
- I5 No third-party source is committed; `third_party/`, `.cache/`, `.toolchain/`, `adapters/*/target` are git-ignored. Scratch output lives under `.cache/zk-diff-harness/` (section 9), never under the tracked `work/` tree.
- I6 No private key, mainnet datum or non-synthetic witness enters the repo (G-SECRETS).
- I7 Our code produces no forgery bytes. A regression artefact is used only after its pinned SHA-256 matches (section 2.4, 5a).
- I8 Private-first results are never written outside `.cache/zk-diff-harness/private/` (section 5a).
- I9 An adapter request returns within its deadline plus the grace period plus the time taken to send the group signal (section 3.2, "Host limits", "Bounded return"); a `verify` request that misses its deadline is `crash` with "timeout", never an adapter verdict, and an `info` request that misses it ends in an error, never an `Info` reply (the error does not yet say "timeout", TASKS ZKD-009 follow-up R9); after a timeout every process left in the adapter's process group has been sent `SIGKILL`, except as section 3.2 "Not guaranteed" allows: when the group signal could not be sent (only the adapter is killed, and `detail` says so), when the adapter's exit was first observed, and so reaped, at or after the deadline (no group signal is sent, and `detail` says so), a descendant that left the group, and a traced process whose tracer has not released it; a signalled process may take time to die (for example in uninterruptible sleep), and one forked while the signal is being delivered may survive [I].
