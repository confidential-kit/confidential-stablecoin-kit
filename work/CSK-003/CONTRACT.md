<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003: Harness repair: the Nethermind PR #38 forgery
Tier: A        Milestone: M3        Date: 2026-12-01
Approved by the user: 2026-12-01 (A1, A3 and the default for each of D1-D9, chosen in the session's approval question)
C18 replay approval (separate, see "Approvals the user must give"): given 2026-12-01 (A2, chosen as its own option in the same question)

Status of inputs: M2 (CSK-002) is committed (`f3f50a6`) but the user has not set it DONE. ENGINEERING section 4 step 1 asks for M2 DONE before M3 code starts; the user approved M3 after being told so, and the Lead proceeds on that approval. Where S0 changes the shape of this contract (AC2), the user re-approves.

## Goal
In 2026-11 the harness reported "0 of 2,220 exercised negative cells accepted". That result was measured on PR #38 commit `de1dfa75`, which its author later showed to be forgeable. This ticket repairs the harness and fixes its claim. Concretely: the PR #38 pin moves to the fixed head; the vulnerable commit stays as a named known-vulnerable control; a second prover profile (the patched `0.87.0-libra-boundary` bb) covers the new ZK proof format; the published third-party forgery is replayed byte for byte as a named regression case (we write no forgery code); the full matrix is re-run under both prover profiles. PITCH, README and the report must say plainly that the earlier result was measured on a commit later shown forgeable, and what byte mutations cannot catch. Carried over from CSK-002 review finding F1: scratch output moves out of the tracked `work/` tree.

## Upstream facts this contract relies on
Source: `research_notes/` (gitignored; read 2026-11-24 by the research author with `gh api`). Tags: [P] = primary source per the notes, [U] = unconfirmed. Nothing below was re-checked against GitHub for this contract (no network was used).

| Fact | Value | Status |
|---|---|---|
| Vulnerable commit (the one we pinned and reported clean) | `de1dfa75cd6f86409eabb633ea741d0795e7b487` (`indextree/rs-soroban-ultrahonk`, 2026-07-11) | [P] notes quote "de1dfa75cd6f…"; full SHA from `pins/zk-diff-harness/verifiers.json` |
| Finding | "the Libra argument does not bind `libra_evaluation`"; forgery for `x = y = 2` against `assert(x != y)` accepted "natively and on Stellar testnet"; `FORGERY.md` | [P] PR #38 comment by indextree, 2026-11-17 |
| Fix commit | `d9de33c` (7 hex chars in the notes); adds a fifth Shplonk claim A(1) = 0; "proof-format change — stock `bb v0.87.0 --zk` proofs no longer verify" | short id [P]; **full SHA [U]**. MILESTONES Part 0 writes `d9de33cf`; the 8th character is not in the notes |
| Fixed PR head | MILESTONES Part 0 says `5c0329ce` | **[U]**: not in `research_notes/`. Head may also have moved since 2026-11-24 |
| Forgery commit | `f52bb4e` (commit message dated 2026-11-17) | [P] short id only; full SHA [U] |
| Low fix (log2 n <= 2 rejected at VK load) | `7d387f6` | [P] short id only |
| Kept-vulnerable branch | `feat/zk-fragile` ("the forged proof still verifies") | name [P]; head SHA [U]; whether it equals `de1dfa75` [U] |
| Patched prover | `forgery/bb-libra-boundary.patch`; binaries self-identify as `0.87.0-libra-boundary` | [P]; **whether prebuilt binaries are published [U]** |
| PR state | rebased onto `main` (soroban-sdk 28), 42 commits, open, unmerged, 0 reviews, last updated 2026-11-17 | [P] as of 2026-11-24; exact SDK patch version [U] |
| Forgery artefact form | whether the forged proof, VK and public inputs exist as committed files (versus only a script that generates them) | **[U]**: notes say `FORGERY.md` and `REPORT.md` were not opened |
| Upstream Barretenberg fix | `58bf73a289` "fix!: small subgroup ipa bug (#44)", 2026-05-14 | [P] |
| zkVerify PR #441 (merged 2026-11-02) | "Every Barretenberg release before v5.0.0 ... is affected" | [P] |
| Perch | `stellar-registry/perch`, "initial release" merged 2026-11-20; our pin `2258433` is from 2026-10-31; no mention of the A(1) = 0 fix found | [P]; whether Perch has the flaw [U] (that is the question) |
| Fork licence | MIT, as read on 2026-10-31 | re-check after the rebase [U] |

Every [U] row is settled in step S0, before any spec text or test depends on it. Values that come out of S0 are marked **PROVISIONAL (CSK-003 S0)** in the spec until S0 records them. They are frozen only inside this ticket.

## Approvals the user must give (each line separate)
All four given 2026-12-01 (A4 as "defaults"). D3 is approved only as "prebuilt binary if S0 finds one"; any install of build tools or a podman image comes back to the user.

**Update 2026-12-01 after S0** (`UPSTREAM-FACTS.md`): upstream closed PR #38 that day and no prebuilt patched prover exists. The user chose, in the session: "go on but keep the patched prover as a milestone for when there is enough space". So **D3 = (c), D8 = partial delivery**: M3 ships on the stock prover profile only. AC6 (patched profile), the `oz-libra-boundary` run in AC11, the patched-format parts of AC5/AC9/AC10 and steps S9 (patched part) are **moved to a new milestone M3b** (MILESTONES.md) and stay `BLOCKED(no patched prover; disk and build tools)` here. The report and PITCH must say that the fixed pin was not exercised with honest ZK proofs from the patched prover, so its fixed-format acceptance path is untested by us. The re-pin of `nethermind_pr38` to `5c0329ce09da3ff72efc86c5b3b6599d7ae4745a` (frozen fork branch; PR closed) stays in M3.
- [x] **A1. Contract.** Approve this contract (Tier A; no code before it).
- [x] **A2. C18 replay.** The published third-party forgery may be fetched at a pinned upstream commit, checked by SHA-256 and replayed byte for byte as a regression artefact. Limits: we never generate, modify or extend a forgery. We never run upstream's forging code or scripts. We never submit any forged proof to testnet or any other network. We publish verdicts only for the two PR #38 pins, whose behaviour upstream has already published. Every other verifier's verdict on the forgery is private-first (see AC7). If upstream publishes only a generator and no artefact bytes, this approval does not cover running it: S0 stops with `BLOCKED(C18: no published artefact bytes)`.
- [x] **A3. Network and tools.** Each item in the table below marked "needs approval" (including `cargo-mutants`), except build tools for the patched bb (see D3 note above).
- [x] **A4. Decisions D1-D8** below: the defaults.

## What is on this machine (checked 2026-12-01 by listing files only; nothing run, installed or downloaded)

| Item | Needed for | Present? | Needs approval |
|---|---|---|---|
| Rust 1.97.1 with `wasm32v1-none` std | crates, adapters | present (`~/.rustup/toolchains/1.97.1-*`) | no |
| `stellar` CLI | probe Wasm builds | present (`~/.cargo/bin/stellar`; version not checked) | no |
| `git`, `gh`, `curl`, `gcc`, `g++`, `make`, `podman` | S0 reads, fetch scripts | present (`/usr/bin`) | using them for network: yes (S0, fetches) |
| `cargo-audit` | Security reviewer, adapter lockfiles | present (`~/.cargo/bin`) | advisory DB update is a network read: yes |
| Cargo git cache: NethermindEth @ `9aae958`, indextree @ `de1dfa75`, perch @ `2258433` | adapters for control, vulnerable control, Perch | present (`~/.cargo/git/db`) | no (offline build possible; registry completeness not checked) |
| soroban-sdk crates 26.1.1, 27.0.6, 28.0.0 | adapters | present in `~/.cargo/registry/cache` | no |
| PR #38 fixed head source | re-pinned adapter | **missing** (not in cargo git cache) | **yes: network** (git fetch / `cargo fetch`) |
| Forgery artefact (`FORGERY.md`, proof/VK/public inputs) | regression case | **missing** | **yes: network**, plus A2 |
| Patched bb `0.87.0-libra-boundary` | patched prover profile | **missing** | **yes**: prebuilt download if one exists [U]; otherwise a source build of aztec-packages v0.87.0 plus the patch, which needs `cmake`, `clang`, `ninja`. **None of the three was found** in `/usr/bin` or `/usr/local/bin`. The alternative is a `podman` build image (an image pull, network). Whether bb builds with gcc: [U] |
| nargo 1.0.0-beta.11 and bb 0.87.0 | stock profile, oracle | **missing in the kit** (no `.toolchain/`); present in the read-only source `../zk-diff-harness/.toolchain/` (beta.9, beta.11, bb 0.87.0) | **yes**: either point `ZKD_TOOLCHAIN_DIR` at the source copy (no download; hashes re-checked locally) or a fresh pinned download (network) |
| OZ circuits checkout (v0.8.0 sparse) | proofs | **missing in the kit** (no `.cache/`); present in `../zk-diff-harness/.cache/oz-stellar-contracts` (six `.vk.bin` seen) | **yes**: `--checkout` at the source copy, a local copy, or `fetch-circuits.sh` (network) |
| bb CRS (`bn254_g1.dat`, `bn254_g2.dat`) | `bb prove/verify` | **missing in the kit**; present in `../zk-diff-harness/.cache/bb-crs/` | **yes**: a local copy, or bb downloads it on first use (network) |
| Built adapters (`target/adapters/`) | runs | **missing in the kit**; present in the source for the old pins only | building is local, except the fixed head (network, above) |
| `cargo-mutants` | C6 on harness verdict logic | **missing** | **yes: install** (network; licence check by the Security reviewer) |
| `scripts/check-claims.sh` | ENGINEERING step 8 | **does not exist in the repo** | not an approval; the Claims auditor reads by hand and records that the script is absent |

## Decisions for the user (default proposed)
- **D1 Scratch output (F1).** Default: move the four defaults to `.cache/zk-diff-harness/{run,witnesses,reproduce-vks,native-test}`. `.cache/` is already gitignored, so `.gitignore` does not change. Alternative: add the four `work/` paths to `.gitignore`.
- **D2 Where the forgery bytes live.** Default: fetch them on demand into `.cache/zk-diff-harness/forgeries/`. Only the repo, rev, paths and SHA-256 are committed, in `pins/zk-diff-harness/forgeries.json`. Nothing third-party is committed and we do not republish forgery bytes. Alternative: commit the bytes under `fixtures/` (needs `NOTICE` and `docs/THIRD_PARTY.md` rows, G-LICENCE).
- **D3 Patched bb source.** Default: use a prebuilt upstream binary, pinned by SHA-256, if S0 finds one. Otherwise the user chooses: (a) approve installing `cmake`/`clang`/`ninja` and building from source; (b) approve a `podman` build image; or (c) mark the patched profile `BLOCKED(no patched prover)` and ship M3 without it (see D8).
- **D4 Toolchain and checkout for the runs.** Default: reuse the read-only source's `.toolchain/`, OZ checkout and CRS by path or local copy. SHA-256 is re-checked against the pins and nothing is downloaded. Alternative: fresh pinned downloads.
- **D5 Vulnerable control pin.** Default: `de1dfa75`, the commit we reported on. If it does **not** accept the artefact, stop and tell the user. The fallback is the `feat/zk-fragile` head, which needs a new approval.
- **D6 Perch pin.** Default: keep `2258433` for M3, so the full matrix stays comparable with the 2026-11-08 run. If Perch accepts the forgery privately, also replay privately against Perch's current head before drafting the private note (another network fetch; needs approval then).
- **D7 Location of private-first results and the private Perch draft.** Default: `.cache/zk-diff-harness/private/` (gitignored, so it cannot be committed by accident; it can be wiped by a cache cleanup, so the user moves it somewhere durable). Never `drafts/` (tracked).
- **D8 Partial delivery.** If D3 ends in (c): ship S2-S8, S10 and S11 on the stock profile, and keep the patched-profile acceptance lines open as `BLOCKED`. Or hold all of M3. Default: partial, labelled as such in the report and MILESTONES.
- **D9 (pointer, not this ticket's to change).** `docs/CRYPTO-RULES.md` C18 says "maintainer approval" and C17 says "a maintainer signs it off". ENGINEERING section 6 says "the user's approval" and "the user owns it". ENGINEERING is binding here and this contract follows it. The user may want to align CRYPTO-RULES.md.

## Acceptance criteria
Checks named "test" are written by the Test author from this contract and SPEC; the names are indicative.

- [ ] **AC1 (F1, scratch).** The defaults of `zkd run --work`, `zkd circuits witness --out-dir` (the real flag; SPEC section 9 says `--out` by mistake, to be corrected by the Spec owner), `zkd circuits reproduce-vks --work` and the scratch dir in `crates/zkd-driver/tests/native.rs` resolve under `.cache/zk-diff-harness/` (D1). Check: a unit test parses each command with no flags and asserts the default path. `grep -rnE '"work/' crates/` prints nothing. After the S11 runs, `git status --porcelain` shows nothing new under `work/` except `work/CSK-003/`.
- [ ] **AC2 (S0 facts recorded).** `work/CSK-003/UPSTREAM-FACTS.md` lists, with date, command and output, every [U] row above:
  - the fixed head as a full 40-hex SHA;
  - proof that the fix commit is an ancestor (`git merge-base --is-ancestor <fix> <head>` exit 0);
  - repo and branch;
  - soroban-sdk version at the head;
  - the ZK proof byte length and verifier API at the head;
  - the forgery artefact paths, SHA-256 and licence;
  - the commit the forgery was demonstrated against;
  - the `feat/zk-fragile` head;
  - whether prebuilt patched bb binaries exist, with their SHA-256.

  If S0 changes the shape of this contract (for example, no artefact bytes, a new proof length, or an API change), the Spec owner amends the contract and the user re-approves.
- [ ] **AC3 (re-pin).** `nethermind_pr38` is pinned to the S0 fixed head in one change across every copy (pins rule 7): `pins/zk-diff-harness/verifiers.json`, `adapters/nethermind-pr38/Cargo.toml` (git rev and soroban-sdk version), `adapters/nethermind-pr38/src/main.rs` (`VERIFIER_REV`, `soroban_sdk_major`, compile-time proof-length asserts per S0), SPEC section 2.3, and the README verifier table. Check: `cargo run -q -p sik-zkd-cli -- pins check` exits 0; `bash scripts/zk-diff-harness/build-adapters.sh --check` exits 0 for every adapter; the regenerated `adapters/nethermind-pr38/Cargo.lock` package diff is listed in EVIDENCE for the Security reviewer.
- [ ] **AC4 (vulnerable control).** A new verifier id `nethermind_pr38_vulnerable` (role "known-vulnerable control; forgery regression family only") is pinned at `de1dfa75` (D5) in pins, a new `adapters/nethermind-pr38-vulnerable/` (soroban-sdk 26.1.1, lockfile copied from the current pr38 adapter), `VerifierId`, and the schema enum. Check: `pins check` exits 0 with four active verifiers; the adapter's `info` reports `verifier_rev` = `de1dfa75…`; a unit test asserts the id round-trips and is excluded from the full-matrix plan by default.
- [ ] **AC5 (prover profiles and expectation table).** SPEC section 3.3 holds a machine-readable table `expected_for_valid_proof(verifier, flavour, prover_profile)`, and a test compares that table with the code (C9 style). Rows marked PROVISIONAL (CSK-003 S0) are frozen in S1. Proposed content: control rejects every ZK proof; fixed `nethermind_pr38` accepts non-ZK proofs, **rejects stock-bb ZK proofs (labelled "format change, upstream fix", not a regression)** and accepts patched-bb ZK proofs **[moved to M3b]**; `perch_zk` accepts stock ZK proofs, and its expectation on patched-format ZK proofs is `none` (informational) **[moved to M3b]**. In M3 the table covers the stock profiles `oz` and `nethermind` only (SPEC section 3.3, landed in S1).
- [ ] **AC6 (patched profile). Moved to M3b** (D3 = (c), D8 partial, 2026-12-01); `BLOCKED(no patched prover; disk and build tools)` in this ticket. Original text kept: `pins/zk-diff-harness/toolchain.json` and `scripts/zk-diff-harness/zk-toolchain.sh` gain the profile `oz-libra-boundary` (nargo 1.0.0-beta.11 + bb `0.87.0-libra-boundary`), with the binary's SHA-256 and its `sha256_source`. Checks:
  - `cargo test -p sik-zkd-core toolchain_script_agrees_with_pins_json` passes;
  - `zk-toolchain.sh --profile oz-libra-boundary --check` reports the binary;
  - `"$BB" --version` prints `0.87.0-libra-boundary`;
  - `zkd circuits reproduce-vks` under this profile prints 6/6 equal, or lists the differing circuits. No assumption either way; the run reports what it finds.
- [ ] **AC7 (forgery regression, publication rule).** `pins/zk-diff-harness/forgeries.json` pins the artefact (source repo, rev, paths, SHA-256, demonstrated-against commit, `publish_verdicts_for: ["nethermind_pr38_vulnerable", "nethermind_pr38"]`). `scripts/zk-diff-harness/fetch-forgery.sh` verifies SHA-256 **before use** and exits 1 on mismatch (test: a tampered copy in a scratch dir). `zkd run` adds a `regressions[]` row per published verifier:
  - `nethermind_pr38_vulnerable` is expected `accept`;
  - `nethermind_pr38` is expected `reject`;
  - a reject on the vulnerable control is a violation ("the test is not real");
  - an accept on any other verifier is a violation that stops the run with exit 4 (C18).

  Fake-verifier tests cover each of these cases. Verifiers not in `publish_verdicts_for` never appear in `matrix.json`, `report.md`, `report.json` or `run.json`, not even as "withheld" (test: run with a fake Perch and grep all four outputs).
- [ ] **AC8 (private-first replay).** `zkd forgery replay --private --verifiers <ids>` writes only under `.cache/zk-diff-harness/private/` (D7) and exits 0 if every verifier rejects, or 4 on any accept. Test: a fake verifier, then assert no file is written outside that directory. The Lead runs it for `perch_zk` and `nethermind_main` and tells the user the result. If anything accepts: `BLOCKED(C18/G-OUTREACH)`, a private draft for the maintainers under D7's location, and nothing in any tracked file (check: `git status --porcelain` plus a grep of the tracked tree for the private file names, and for the artefact SHA-256 outside `pins/zk-diff-harness/forgeries.json`, `docs/zk-diff-harness/SPEC.md` section 2.4, `work/CSK-003/` and the published `regressions[]` rows of the two PR #38 verifiers; **clarified 2026-12-01 by the Lead: the published rows and SPEC 2.4 carry the artefact SHA-256 by design**; **amended 2026-12-07 with the user's approval (item (2) of the approval bullet in "S8b-2 design decision"): the artefact hashes searched for are the three per-file SHA-256s pinned in `forgeries.json` and the combined `vk || proof || public_inputs` SHA-256 of SPEC 2.4. Besides the places above, they may appear only in (i) the one constant `PINNED_COMBINED_SHA256` in `crates/zkd-core/src/pins.rs`, the combined value only, kept equal to SPEC 2.4 by a C9 test, and (ii) the locked tests `crates/zkd-core/tests/forgery_pins.rs` and `crates/zkd-cli/tests/fetch_forgery_script.rs`, the per-file SHA-256s only. Any other hit fails the check**).
- [ ] **AC9 (matrix schema /3).** `zkd-result-matrix/3`: header `prover_profile` (C15: the proof format is named in every result), `regressions[]` rows (verifier, artefact id, artefact SHA-256, source rev, expected, verdict, reject_kind, detail, cpu, memory), and the verifier enum extended. In M3 `prover_profile` takes the stock values `oz` and `nethermind` only; the `oz-libra-boundary` value is **moved to M3b**. `zkd report` still renders the historical `/2` file. Check: `cargo test -p sik-zkd-report` (schema `required` sync test plus a `/2` render test).
- [ ] **AC10 (uninformative cells flagged).** When the base proof of a negative case is not accepted by that verifier **and the verifier claims that flavour** (so `nethermind_main`, which claims no ZK flavour, is not flagged on ZK base proofs; clarified 2026-12-01 by the Lead, the literal wording would have flagged the whole control) (fixed pin plus stock ZK; Perch plus patched ZK **[moved to M3b]**), the report marks those negative cells "base proof not accepted: uninformative". It does not count them toward "invalid inputs rejected". Test with a fake verifier.
- [ ] **AC11 (full re-run, both profiles).** From the final tree:
  - `zkd run --prover-profile oz --out reports/zk-diff-harness/<date>-stock` exits 0 (no violations);
  - the same with `--prover-profile oz-libra-boundary` and `<date>-libra-boundary` exits 0 (unless D8 applies) **[moved to M3b; D8 applies]**;
  - `run.json` records pins, tool SHA-256s and duration [P].

  Counts and durations are whatever the run measures; none is predicted here. For reference only, the 2026-11-08 run took 800 s [P].
- [ ] **AC12 (old result labelled, not rewritten).** The 2026-11-08 run's files stay byte-identical (sha256 manifest before and after). A new `NOTICE.md` beside them says the run was measured on `de1dfa75`, later shown forgeable (upstream comment 2026-11-17), and that byte mutations cannot construct an algebraically consistent forgery. Default: the directory is renamed from `latest/` to `2026-11-08-de1dfa75/` and `latest/` holds the new stock run. Renaming is a user call at sign-off.
- [ ] **AC13 (wording).** `docs/zk-diff-harness/PITCH.md`, `README.md` and the generated `report.md` say that the earlier result was measured on a commit later shown forgeable, and include a "What this run cannot catch" section with the items below. `EVIDENCE_NOTICE` and `G_ZK_STATUS` are unchanged byte for byte. Checks:
  - `cargo test -p sik-zkd-report cannot_catch`: the section is present in `report.md` and `report.json`;
  - `grep -nE "0 of 2,220" docs/zk-diff-harness/PITCH.md docs/zk-diff-harness/README.md`: every hit sits next to the forgeable-commit sentence;
  - Claims auditor read: no "secure", "sound", "audited", "first", or "zero-knowledge" without the G-ZK qualifier.
  - Added 2026-12-01 for the partial delivery (from the "Update after S0" paragraph): PITCH, README and `report.md` say the fixed pin was not exercised with honest ZK proofs from the patched prover, so its fixed-format acceptance path is untested by us, and that the patched profile is moved to M3b. Check: `cargo test -p sik-zkd-report cannot_catch` covers the sentence in `report.md` and `report.json`; the Claims auditor confirms it in PITCH and README.
- [ ] **AC14 (C6, harness verdict logic).** If approved (A3): run `cargo mutants` over `Cell::is_violation`, the regression-row violation logic, the expectation table function and the publication filter. No surviving mutant deletes a check; any survivor gets a test or is listed with a reason. If not approved: recorded under "Not run, and why", and the gap is listed in this contract's limits.
- [ ] **AC15 (whole tree).** `bash scripts/check.sh` exits 0 (with `set -o pipefail`). `cargo test --workspace` reports at least 81 passed (the CSK-002 baseline), 0 failed, plus the new tests. `sha256sum -c work/CSK-003/tests.lock` exits 0. The root `Cargo.lock` is unchanged (no new dependency in the root workspace).

## Steps (each about 100 changed lines or less; sizes [E], not measured)
Every code step runs red (Test author), then green (Implementer), then review (Spec reviewer and Security reviewer). One writer at a time. `tests.lock` grows by appending a step's new files. Changing an earlier locked line needs the user's approval.

| Step | Who | What | Size [E] | Waits for |
|---|---|---|---|---|
| S0 | Lead, with A3 network approval | Read-only upstream facts into `work/CSK-003/UPSTREAM-FACTS.md` (AC2). No repo code | 0 code | A1, A3 |
| S1 | Spec owner | Land "Spec changes first" in `docs/zk-diff-harness/SPEC.md`; freeze the S0 values | ~120 doc lines | M2 committed, S0 |
| S2 | Test author, Implementer | F1 scratch defaults (AC1) plus the two doc lines naming `work/` that are in scope (`witness-source.md` line 20, `DEPLOY.md` line 45; `TASKS.md` entries are historic and out of scope) | ~30 | S1 |
| S3 | Test author, Implementer | `VerifierId::NethermindPr38Vulnerable`, pins entry, schema enum, `budget.rs` and pins-check exhaustiveness (AC4, code part) | ~80 | S1 |
| S4 | Test author, Implementer | `ProverProfile` type and the expectation table with its spec-vs-code test (AC5). Stock profiles `oz` and `nethermind` only; the `oz-libra-boundary` variant and its rows **moved to M3b** | ~90 | S3 |
| S5 | Implementer (adapter copy) | `adapters/nethermind-pr38-vulnerable/` from the current pr38 adapter, id changed; lockfile copied (AC4, adapter part) | ~40 plus copied lockfile | S3 |
| S6 | Implementer | Re-pin `nethermind_pr38` to the fixed head (AC3); the lockfile diff is reviewed as a dependency change, not counted in lines | ~40 plus lockfile | S0, S5 |
| S7 | Test author, Implementer | `forgeries.json` and `fetch-forgery.sh` with verify-before-use (AC7, first half) | ~90 | A2, S1 |
| S8a | Test author, Implementer | Schema `/3` and `regressions[]` rows, `zkd report` reads `/2` and `/3` (AC9) | ~100 | S4 |
| S8b-1 | Test author, Implementer | Strict parsing of the matrix (C10; review items A10, B4, B5, B6, C4). A10: `Verdict`, `Expectation`, `RejectKind`, circuit and flavour parse from JSON strings only; `case` only as the string `"positive"` or `{"negative": "<name>"}`; a test per type refuses the `{"x":null}` form. B4: `deny_unknown_fields` on `Cell`, `VerifierRecord`, `WitnessHidingRow` and `ResultMatrix` (SPEC 3.4 unknown-key rule); one extra-key test per object, the `case` object included. C4: an explicit `null` for `prover_profile` or `regressions` in a `/2` file is refused. B6: a `RegressionRow` with an empty `artefact_id`, an `artefact_sha256` that is not 64 lower-case hex, or a `source_rev` that is not 40 lower-case hex is refused in code, as the schema does. B5, decision **restrict** (not rename, not remove): `ResultMatrix::new` stays, because its caller `crates/zkd-cli/tests/notice.rs` (ZKD-001, not in this contract's files in scope) uses it on purpose as a `/2` fixture; the code that writes `matrix.json` for `zkd run` (`crates/zkd-cli/src/runcmd.rs`) refuses, writing nothing, any document that is not `/3` with `prover_profile` and `regressions` present (test: hand it `ResultMatrix::new(..)`); the doc comment on `new` says so. Also the 2026-12-02 carried S8b line, first half: the pins loader refuses duplicate active verifier ids | ~100 | S8a |
| S8b-2a | Test author, Implementer | Report enforcement of regression rows, pins side (review item A7 from `REVIEW-S8a.md`, the A6 check of `expected` against SPEC 3.3, and C3 from `REVIEW-claims.md`; these C-numbers are review items, not crypto rules). Shape decided by the user on 2026-12-07; see "S8b-2 design decision" below, which governs this row. A Rust loader for `forgeries.json` in `crates/zkd-core/src/pins.rs` (none exists yet; unknown keys refused, C10) and the constant `PINNED_COMBINED_SHA256`; `expected_for_regression` in `crates/zkd-core/src/profile.rs`; a separate function `check_regressions`, run by `zkd report` before it creates or writes anything; it refuses the matrix when `artefact_id` and `source_rev` do not equal an artefact's `id` and `rev` in `pins/zk-diff-harness/forgeries.json`, when `artefact_sha256` differs from the SPEC 2.4 pinned combined value (option (a)), when the row's `expected` differs from SPEC 3.3 for its verifier and artefact (A6), or when its verifier is not in that artefact's `publish_verdicts_for` (A7, C3); the `zkd report` wiring in `crates/zkd-cli/src/main.rs`. Tests: "Checks", part S8b-2a | ~100 [E]; measured 134 added, 2 removed in `crates/*/src/*` (EVIDENCE.md, Step S8b-2a, row 8) | S8b-1, S7 |
| S8b-2b | Test author, Implementer | Report enforcement of regression rows, render side (review item A6 report half from `REVIEW-S8a.md`; C1 and C5 from `REVIEW-claims.md`; review items, not crypto rules). `to_markdown` keeps the parts that need no pins: a row whose `verdict` differs from its `expected` is listed under Violations (A6, report half), and "Violations: None recorded." only when no cell and no row is a violation (C1); optionally `RegressionRow::is_violation()` in `crates/zkd-core/src/matrix.rs`. C5: the escaping comments in `crates/zkd-report/src/lib.rs` claim only what the escaping covers. Tests: "Checks", part S8b-2b | ~30 [E] | S8b-2a |
| S8b-3a | Test author, Implementer | Guards and loader hardening (`REVIEW-S8b2a.md` E3, E4, E5; "S8b-3 additions from the S8b-2a reviews" below governs this row). (i) Cell guard (E3, SPEC 3.4 "Regression artefacts are not cells"): `check_cells`, run by `zkd report` and by the `zkd run` `matrix.json` writer, refuses, creating and writing nothing, any cell whose `input_sha256` equals a pinned combined value or whose negative case name equals a pinned artefact id, for `/2` and `/3`; the matrix parser refuses a cell `input_sha256` that is neither empty nor 64 lower-case hex. (ii) Loader hardening (E4, E5, SPEC 2.4 "Unique ids and the Rust loader"): `ForgeryFile::role` parsed as a strict enum from JSON strings only, `files[]` exactly one each of `proof`, `public_inputs` and `vk`, a repeated artefact id refused, and a `files[].path` with an empty, `.` or `..` component refused. Tests: "Checks, part S8b-3a" in that section | ~80 plus ~10 for the path rule [E] | S8b-2a, S8b-2b |
| S8b-3b | Test author, Implementer | AC7, second half, as written: regression family in `zkd run`, publication filter, exit 4. Also the 2026-12-02 carried S8b line, second half: the adapter's `info.verifier` must equal the requested id. Tested with fake verifiers only; **no real `zkd run`** (none before S9). Also the regression-family "no such cell" check (E3; "S8b-3 additions from the S8b-2a reviews" below). Tests: "Checks, part S8b-3b" in that section, with the tests of AC7's second half | ~100 [E] | S8b-3a |
| S8c | Test author, Implementer | `zkd forgery replay --private` (AC8) | ~80 | S8b |
| S9 | Test author, Implementer | Patched profile in pins and script, help-text capture for the patched bb (AC6) **[moved to M3b]**; `--prover-profile` with the stock values (AC9); uninformative-cell flag (AC10, stock part) | ~100 (less after the move) | S4, D3 (settled: (c)) |
| S10 | Test author, Implementer, Claims auditor | "What this run cannot catch" section in `zkd-report`, PITCH and README wording, old-run `NOTICE.md` (AC12, AC13) | ~100 | S8b |
| S11 | Verifier, Lead | Runs: reproduce-vks under the stock profile, full matrix under the stock profile, private Perch replay (AC8, AC11). The patched-profile reproduce-vks and matrix runs (AC6, AC11 second bullet) **moved to M3b** | 0 code | all above, D4 |
| S12 | Verifier | `cargo mutants` (AC14), if approved | 0 code, plus tests for any survivor | S8b, S4 |

If a step grows well past about 100 lines, the Lead splits it before starting.

- **Step split, 2026-12-07 (Lead):** S8b split into S8b-1, S8b-2 and S8b-3. No acceptance criterion changed. "S8b" in the "Waits for" column of later rows means all three.
- **Step split, 2026-12-07 (user, item (3) of the approval bullet in "S8b-2 design decision"):** S8b-2 split into S8b-2a (pins side) and then S8b-2b (render side), each with its own red, green and review. No acceptance criterion changed by the split. "S8b" in the "Waits for" column of later rows now means S8b-1, S8b-2a, S8b-2b and S8b-3. A mention of "S8b-2" elsewhere in this contract means both halves unless it names one.
- **Step split, 2026-12-08 (user, item 3 of "Decisions (user, 2026-12-08)" in "S8b-3 additions from the S8b-2a reviews"; proposed 2026-12-07 by the Spec owner after `REVIEW-S8b2a.md` E3, E4, E5):** S8b-3 with its additions was about 180 lines [E], so it is split into S8b-3a (loader hardening with the path rule, cell hash parse, `check_cells`, both wirings) and then S8b-3b (the original S8b-3 plus the regression-family "no such cell" check), each with its own red, green and review. S8b-3b waits for S8b-3a. No acceptance criterion changed by the split. "S8b" in the "Waits for" column of later rows now means S8b-1, S8b-2a, S8b-2b, S8b-3a and S8b-3b. A mention of "S8b-3" elsewhere in this contract means both halves unless it names one.
- **Open before the S8b-2 red step (Spec owner, 2026-12-07). Resolved 2026-12-07 by option (a)** (user, see "Re-approval"): the combined value is pinned in SPEC 2.4, "Pinned combined value", with its definition, source and the S8b-2 report rule and S8b-3 run rule. The original note follows. `regressions[].artefact_sha256` is the SHA-256 of `vk || proof || public_inputs` (SPEC 3.4). `forgeries.json` pins one SHA-256 per file, and neither it nor SPEC 2.4 records a combined value. So `zkd report` cannot check this field against the pins by lookup. Options:
  - (a) the Lead measures the combined value from the verified cache and records it in `UPSTREAM-FACTS.md` (command and output); the Spec owner adds it to SPEC 2.4 (not to `forgeries.json`, whose shape the locked `crates/zkd-core/tests/forgery_pins.rs` fixes); the report compares the field with it;
  - (b) `zkd report` checks only the field's format (S8b-1, B6), and the hash check against the pinned bytes moves to S8b-3, where `zkd run` computes the field from the verified files.

  The Lead or the user picks one before S8b-2's red step. No value is written here.

## Files in scope
Anything not listed here is out of scope.
- Spec (S1, Spec owner only): `docs/zk-diff-harness/SPEC.md`.
- Ticket folder: `work/CSK-003/**` (CONTRACT, UPSTREAM-FACTS, tests.lock, reviews, EVIDENCE, logs).
- Crates:
  - `crates/zkd-cli/src/main.rs`, `crates/zkd-cli/src/runcmd.rs`, `crates/zkd-cli/src/pins_check.rs`, new `crates/zkd-cli/src/forgery.rs`;
  - `crates/zkd-core/src/verifier.rs`, `crates/zkd-core/src/matrix.rs`, `crates/zkd-core/src/pins.rs`, new `crates/zkd-core/src/profile.rs`. In `crates/zkd-core/src/lib.rs`, only a `pub mod` line; `EVIDENCE_NOTICE` and `G_ZK_STATUS` stay untouched. `crates/zkd-core/src/flavour.rs` only if S0 shows a new ZK proof length;
  - `crates/zkd-harness/src/run.rs`, `crates/zkd-harness/src/differential.rs`, `crates/zkd-harness/src/budget.rs`, new `crates/zkd-harness/src/regression.rs`;
  - `crates/zkd-report/src/lib.rs`;
  - `crates/zkd-driver/src/toolchain.rs`, `crates/zkd-driver/tests/native.rs` (scratch path only).
- Tests: new test files and `#[cfg(test)]` modules in the crates above (Test author).
- Adapters: `adapters/nethermind-pr38/{Cargo.toml,Cargo.lock,src/main.rs,probe/Cargo.toml}`, plus `probe/src/lib.rs` only if S0 shows an API change; new `adapters/nethermind-pr38-vulnerable/**`.
- Pins and schema: `pins/zk-diff-harness/verifiers.json`, `pins/zk-diff-harness/toolchain.json`, new `pins/zk-diff-harness/forgeries.json`, `schemas/zk-diff-harness/result-matrix.schema.json`.
- Scripts: `scripts/zk-diff-harness/zk-toolchain.sh`, new `scripts/zk-diff-harness/fetch-forgery.sh`; `scripts/zk-diff-harness/build-adapters.sh` (help comment "all three" only).
- Fixtures: none in M3 (the patched-bb help captures move to M3b).
- Reports: new `reports/zk-diff-harness/<date>-stock/`; the 2026-11-08 directory renamed only (AC12) plus a new `NOTICE.md`. (`<date>-libra-boundary/` moves to M3b.)
- Scope note (2026-12-01, partial delivery): `pins/zk-diff-harness/toolchain.json`, `scripts/zk-diff-harness/zk-toolchain.sh` and `crates/zkd-driver/src/toolchain.rs` are in scope only to select the existing stock profiles `oz` and `nethermind` via `--prover-profile`; **no new toolchain profile and no patched-bb row** are added in M3.
- Docs (wording and paths only):
  - `docs/zk-diff-harness/PITCH.md`, `docs/zk-diff-harness/README.md`;
  - `docs/zk-diff-harness/DEMO.md` (commands);
  - `docs/zk-diff-harness/witness-source.md` line 20 and `docs/zk-diff-harness/DEPLOY.md` line 45 (the `work/` mentions);
  - `docs/zk-diff-harness/PROVENANCE.md` (rows for the fixed head and the artefact; the patched-bb row moves to M3b).
- Only if D1 = alternative: `.gitignore`.

## Spec changes first
None are written yet. Per the Lead, they land after M2 is committed and after S0, in `docs/zk-diff-harness/SPEC.md`. Tables stay machine-readable.

**Landed 2026-12-01 (S1, Spec owner)** in `docs/zk-diff-harness/SPEC.md` with the S0 values, except: item 2 (patched toolchain row) and the patched-prover parts of items 5, 6 and 11 are deferred to M3b (one sentence in the SPEC, no table row); the "demonstrated against" column of item 4 stays PROVISIONAL (CSK-003, before S7) because S0 did not record that commit.
1. **Section 1 non-claims:** add item 6. Byte mutations, truncation, public-input tampering and seeded bit flips cannot construct an algebraically consistent forgery, so a clean negative suite is not soundness evidence. The 2026-11-08 result was measured on `de1dfa75`, later shown forgeable [P: PR #38 comment 2026-11-17]. **Out of scope** paragraph: add the C18 exception. Published third-party forgery artefacts are replayed byte for byte as regression cases with the user's approval; we never generate, modify or submit them.
2. **Section 2.2 toolchain table:** a new row `oz-libra-boundary` (nargo 1.0.0-beta.11, bb `0.87.0-libra-boundary`, source and SHA-256 PROVISIONAL (CSK-003 S0); how it was obtained, per D3).
3. **Section 2.3 verifiers table:** `nethermind_pr38` rev and soroban-sdk major, PROVISIONAL (CSK-003 S0). A new row `nethermind_pr38_vulnerable` @ `de1dfa75`, role "known-vulnerable control; regression family only".
4. **New section 2.4 published-forgery pins** (`pins/zk-diff-harness/forgeries.json`): columns id | source repo @ rev | file path | SHA-256 | demonstrated against | `publish_verdicts_for`. Values PROVISIONAL (CSK-003 S0).
5. **Section 3.1 byte layouts:** the ZK proof length under the libra-boundary format, PROVISIONAL (CSK-003 S0). If unchanged, say so explicitly.
6. **Section 3.3 expectations:**
   - the per-profile table from AC5 (machine-readable, tested);
   - the forgery expectations from AC7;
   - the rule that an accept on any verifier other than the vulnerable control stops the run (C18);
   - the "uninformative negative cell" rule from AC10.
7. **Section 3.4 matrix:** `zkd-result-matrix/3`, with `prover_profile`, `regressions[]` and the extended verifier enum; `/2` still readable by `zkd report`.
8. **New section 5a regression family and publication rule:** public verdicts only for `publish_verdicts_for`; everything else is private-first under `.cache/zk-diff-harness/private/`; nothing about private results in any tracked file, not even a "withheld" count.
9. **Section 4 differential:** the oracle is per prover profile. "Parity with stock bb" is no longer a pass criterion for ZK proofs on fixed pins: stock bb 0.87.0 is itself in the affected range [P: zkVerify PR #441].
10. **Section 8 exit codes:** add `4`, meaning a forgery or regression artefact was accepted by a verifier not expected to accept it; stop and tell the user (C18).
11. **Section 9 CLI:**
    - `zkd run --prover-profile <oz|nethermind|oz-libra-boundary>`;
    - `zkd forgery fetch`, and `zkd forgery replay --private --verifiers ..`;
    - scratch defaults under `.cache/zk-diff-harness/` (D1).
12. **Section 10 invariants:**
    - I5 extended: scratch output lives under `.cache/zk-diff-harness/`;
    - new I7: no forgery bytes are produced by our code, and artefacts are used only after the pinned SHA-256 matches;
    - new I8: private-first results are never written outside `.cache/zk-diff-harness/private/`.

**Landed 2026-12-07 (Spec owner, before S8b-1)** in SPEC 3.4, first paragraph only. It names `/3` as the shipped schema and `/2` as historical (rendered by `zkd report` without upgrading it: only `report.md` and `report.json` are written to the output directory, no `/3` fields are written into a `/2` document and `matrix.json` is not written; the output directory is not checked against the input's location; not validated against the shipped schema), fixes the schema path, and states that every matrix object refuses unknown keys (review findings A13 and B4). No table changed. The `/2` clause was reworded on 2026-12-07 after claims-audit finding E2 (it said "read-only").

**Landed 2026-12-07 (Spec owner, before S8b-2)** in SPEC 2.4, prose only (a "Pinned combined value" paragraph after the facts list): the combined `vk || proof || public_inputs` SHA-256 of `pr38_libra_forged` from the UPSTREAM-FACTS S8b addendum, the S8b-2 report rule and the S8b-3 unchanged-bytes rule (user option (a)). The 2.4 table and `forgeries.json` are unchanged.

**Landed 2026-12-07 (Spec owner, before the S8b-2 red step)** in `docs/zk-diff-harness/SPEC.md`, prose only, first marked provisional until the user approved the S8b-2 design decision below. **Frozen 2026-12-07 (Spec owner)** after that approval (approval bullet item (1)): the inline markers in SPEC 3.3 and 3.4 removed, and two dated header lines added to the SPEC (the landing, which had no header line, and the freeze); no wording, table or heading changed otherwise:
- SPEC 3.4: a new paragraph "Regression-row checks in `zkd report`": the four row checks, run by the `zkd report` command before it creates the output directory or writes any file (exit `1`, nothing created); `/2` passes them (no rows); no completeness or duplicate-row check; the renderers do not run them, so a library caller of `to_markdown`/`to_json` gets no pin check; `report.md` lists row violations and prints "None recorded." only when no cell and no row is a violation.
- SPEC 3.3: one sentence after the regression expectations table: a row whose `verdict` differs from its `expected` is a violation, listed by `report.md` under Violations.
- SPEC 2.4 "Report rule": one sentence pointing to the 3.4 list. The `**Value.**` line, which locked tests parse, is unchanged.

No table changed. Section 8 already maps a failed check to exit `1`.

**Landed 2026-12-07 (Spec owner, before the S8b-3 red step)** (`REVIEW-S8b2a.md` E3, E4, E5; user decision 2026-12-07 that E3 goes into S8b-3, wording approved before its red step). In `docs/zk-diff-harness/SPEC.md`, prose only, first marked provisional inline and in one dated header line until the user's approval of 2026-12-08. **Frozen 2026-12-08 (Spec owner)** after that approval (the "Approved 2026-12-08 by the user" line in "S8b-3 additions from the S8b-2a reviews"): the inline markers in SPEC 2.4 and 3.4 and the provisional sentence of the 2026-12-07 header line removed, and one dated header line added for the freeze. Changed with the freeze, by the user's decisions 3 and 4 of 2026-12-08: the SPEC 2.4 paragraph names S8b-3a instead of S8b-3 and gains the path rule. No other wording, table or heading changed:
- SPEC 3.4: a new paragraph "Regression artefacts are not cells": the cell guard in `zkd report` and in the `zkd run` `matrix.json` writer (exit `1`, nothing created or written), for `/2` and `/3`; exact comparisons; the strict cell `input_sha256` parse that makes the exact hash comparison enough; what the refusal text may print; the limit.
- SPEC 2.4: a new paragraph "Unique ids and the Rust loader": artefact ids are unique; from S8b-3a the loader refuses an unknown or non-string `role`, a `files[]` without exactly one entry per role, a repeated id, and (added 2026-12-08, user decision 4) a `files[].path` with an empty, `.` or `..` component, components being the parts between `/` characters; the other value rules (schema, date, `repo` form, hex shapes) stay with the locked `crates/zkd-core/tests/forgery_pins.rs`. The 2.4 table, the `**Value.**` line and `forgeries.json` are unchanged.

No table changed. Section 8 already maps a failed check to exit `1`. No artefact hash value was written.

**Landed 2026-12-08 (Spec owner, after the S8b-2a claims audit; approved by the user 2026-12-08, recorded by the Lead)** in SPEC 2.4, 3.3 and 3.4, wording and scope only, with one dated SPEC header line: step prefixes (S8b-2b, S8b-3a, S8b-3b), "as compiled into the binary" in the 3.4 row checks, and one pointer fix in 2.4. Details in the 2026-12-08 claims-audit line of the change log under "S8b-3 additions from the S8b-2a reviews". No rule, table or heading changed; no hash value written.

No CRYPTO-SPEC or THREAT-MODEL exists for the harness. None is created by this ticket.

## Gates touched
- **G-ZK:** no new claim. Reports keep `EVIDENCE_NOTICE` and `G_ZK_STATUS` byte for byte. Accepting patched-format proofs is described as format compatibility, never as zero-knowledge or soundness. The Claims auditor reads every changed doc and report string.
- **G-CRYPTO:** we write no verifier, prover or forgery code. The patched bb is a third-party build, used as a test oracle and prover only. Nothing in the kit holds value.
- **C18 / G-OUTREACH:** replay only (A2). No posting, no contact. A Perch accept goes to the user privately (D7), and the draft stays outside tracked files. `drafts/zk-diff-harness/03-perch-note.md` is not touched.
- **G-VALUE:** no network writes of any kind. The forged proof is never submitted to testnet. Upstream already showed the testnet acceptance; we do not repeat it.
- **G-LICENCE:** no vendoring. The fixed head's licence is re-read in S0. The new adapter lockfile's packages and the patch's licence are checked by the Security reviewer. Under D2's default no third-party bytes are committed. If D2 = commit, `NOTICE` and `docs/THIRD_PARTY.md` rows come first (requested from the user, since those files are not in this ticket's scope).
- **G-SECRETS:** no keys. The artefact is public test data. Witnesses stay OZ's synthetic vectors.

## Crypto rules covered (ENGINEERING section 6)
- **C6 (H, from M3):** mutation testing on the harness's own verdict logic (AC14). This is not mutation testing of third-party verifiers.
- **C7 (H, from M3):** the published forgery is kept as a named regression (AC7), and stock and patched prover profiles both run (AC6, AC11).
- **C15 (H, from M3):** the proof format is named in every result (`prover_profile`, AC9), and per-profile expectations are explicit (AC5).
- **C17 (H, from M3):** we make **no soundness statement** about any verifier. The report says no equation-by-equation review was done by us. It points to upstream's own review as third-party and not reproduced. If the user wants a written walk-through of the verifier equations, that is a separate ticket owned by the user (ENGINEERING C17).
- **C18 (always):** A2, AC7 and AC8.
- **C9 (from M6):** applied early to the expectation table (AC5), because that table decides verdicts.
- Not covered here: C2, C10 and C12 for H (later milestones); C1, C3-C5, C8, C11, C13, C14 and C16 (engine and viewer only).

## Statement checklist lines covered
None. The statement checklist (C5) lists the relations each engine operation must prove; the harness proves no statement of its own. The closest harness equivalent is the expectation table (AC5) and the regression expectations (AC7), and each row there has a test.

## Evidence to collect (Verifier, from the final tree, with `set -o pipefail`)
- `bash scripts/check.sh` → exit 0.
- `cargo test --workspace` → at least 81 passed plus the new tests, 0 failed; ignored tests listed.
- `sha256sum -c work/CSK-003/tests.lock` → exit 0.
- `cargo run -q -p sik-zkd-cli -- pins check` → exit 0, with four active verifiers.
- `bash scripts/zk-diff-harness/build-adapters.sh --check`, then the full build → exit 0 for each adapter; the probe Wasm SHA-256s are recorded.
- S0 commands and outputs in `UPSTREAM-FACTS.md`, including `git merge-base --is-ancestor` → exit 0.
- `bash scripts/zk-diff-harness/fetch-forgery.sh` → exit 0 with the SHA-256 match; a tampered copy → exit 1.
- `"$BB" --version` under each profile; `zkd circuits reproduce-vks` under each profile → table recorded.
- `cargo test -p sik-zkd-driver -- --ignored` under each available profile → result recorded.
- `zkd run` under each profile → exit 0. `jq '.regressions'` shows the vulnerable control `accept` and the fixed pin `reject`.
- `zkd forgery replay --private` (Perch, control) → exit code only, recorded in EVIDENCE. The result detail stays in the private location.
- `git status --porcelain` after all runs → nothing new under `work/` except `work/CSK-003/`, and nothing private in tracked paths.
- sha256 manifest of the 2026-11-08 run before and after → identical.
- `EVIDENCE_NOTICE` and `G_ZK_STATUS` extracted and `cmp`'d against HEAD → identical. Root `Cargo.lock` → unchanged.
- `cargo mutants …` → survivors listed (if A3 covers it).
- Claims: `scripts/check-claims.sh` does not exist; the Claims auditor's manual read is recorded instead.

## Carried from reviews (added 2026-12-02 by the Lead; see `REVIEW-S3-S5.md`)
- **No `zkd run` of any kind before S6 lands.** Until then `nethermind_pr38` still pins the forgeable commit and a run would publish clean-looking verdicts under the fixed pin's name.
- **S8a / S10:** the verifier record carries its pins `role`, the report renders it, and known-vulnerable rows are marked and never counted in "invalid inputs rejected" or the "all must reject cleanly" table. (Alternative, the user's call at S10 sign-off: refuse the id in `zkd run` outside the regression family.)
- **S8b:** `info.verifier` returned by an adapter must equal the requested id (identity matters for the regression expectations); the pins loader rejects duplicate active ids.
- **S8a:** the schema title and const move to `/3`; M3 does not ship `/2` with the new enum.
- **S6 (Spec owner):** the SPEC 2.3 note that the pins file "still holds the 2026-10-31 values" is stale after S6; root `Cargo.toml` adapter comment and the README adapter count are corrected then (the root `Cargo.toml` comment is allowed in S6 for that line only).
- **S8c:** the private results directory `.cache/zk-diff-harness/private/` is created mode 0700, with a test (S2 review X-F3).
- **EVIDENCE:** record `cargo audit --no-fetch --stale` on the adapter lockfiles (RUSTSEC-2026-0387 crypto-bigint 0.5.5; RUSTSEC-2024-0436 paste; same as the existing pr38 adapter; advisory DB 2026-11-12, not refreshed).
- **C10-style boundary check:** the pins loader's strict rejection of unknown active ids is accepted as in scope for AC4, although C10 for H is otherwise later.

- **S8a (S4 review):** the matrix header and rows parse profile and verifier ids from strings only (negative test for `{"oz":null}`).
- **S8a/S9 (S4 review):** `differential.rs` `expected_for_valid_proof` is removed or delegates to `sik_zkd_core::profile`.

From the S8a reviews (added 2026-12-06 by the Lead; see `REVIEW-S8a.md`):
- **S8b:** split into three rows of the Steps table (see the step-split note there). Each carried item is in exactly one row:
  - S8b-1: A10, B4, B5, B6 and C4, plus the duplicate-active-id half of the 2026-12-02 S8b line;
  - S8b-2: A6 (report half), A7, C1, C3 and C5. After the 2026-12-07 split: S8b-2a has A7, C3 and the A6 check of `expected` against SPEC 3.3; S8b-2b has A6 (report half), C1 and C5;
  - S8b-3: AC7 second half, plus the adapter-identity half of the 2026-12-02 S8b line. After the 2026-12-08 split both are in S8b-3b.

  A13 (SPEC 3.4 first paragraph names `/3`) landed on 2026-12-07, before S8b-1, by the Spec owner. The same edit states the unknown-key rule that B4 enforces.
- **S10:** B3 (Unicode bidi, zero-width and line-separator characters reach `report.md` unchanged) is owned by S10 together with A14, as one escaping step, test first.
- **S10 (Spec owner):** B7. The Spec owner decides in S10 whether adding the pins `role` to the verifier record stays `zkd-result-matrix/3` or needs a new schema version.
- **S8c:** the AC8 tracked-tree search includes the combined `vk || proof || public_inputs` SHA-256. **Amended 2026-12-07:** the search uses the allowed places as amended in AC8 on that date (the `PINNED_COMBINED_SHA256` constant in `crates/zkd-core/src/pins.rs` for the combined value; the locked tests `crates/zkd-core/tests/forgery_pins.rs` and `crates/zkd-cli/tests/fetch_forgery_script.rs` for the per-file values), and it also covers the three per-file SHA-256s.
- **S9:** the `differential.rs` line above is owned by S9. No `zkd run` before S9 lands.

## Re-approval (AC2, shape change)
- 2026-12-04, user (approval question in the session): the verifier API change found in S6 and the `probe/src/lib.rs` edit are approved.

- 2026-12-07, user (approval questions in the session): (1) artefact hash option (a): the combined `vk || proof || public_inputs` SHA-256 is measured by the Lead (UPSTREAM-FACTS S8b addendum), added to SPEC 2.4 by the Spec owner, `forgeries.json` keeps its shape, and the report compares rows to it in S8b-2; (2) B5 'restrict': the `matrix.json` writer for `zkd run` refuses anything but a complete `/3` document and writes nothing, `ResultMatrix::new` stays for the `/2` fixture; (3) the 2026-12-02 carried line: duplicate active verifier ids refused in S8b-1, adapter identity (`info.verifier` equals the requested id) in S8b-3. The S8b split itself changes no acceptance criterion.

- 2026-12-07, user (approval question in the session): the SPEC 2.4 fail-closed rule is kept: `zkd report` refuses a regression row whose `artefact_id` has no pinned combined value.

- 2026-12-07, user (approval question in the session, after the Implementer's `BLOCKED(scope)` in S8b-1): files in scope widened for S8b-1 only: `crates/zkd-core/src/circuit.rs` and `crates/zkd-core/src/flavour.rs`, limited to replacing the derived `Deserialize` of `CircuitId` and `ProofFlavour` with the string-only reader (`deserialize_key`) used for verdicts. No other change to those files.

- 2026-12-07, user (approval question in the session, relayed to the Spec owner by the Lead): the S8b-2 shape, recorded below as "S8b-2 design decision". This text records the decision; it is not the user's approval of the amended contract, which the Lead asks for separately (Tier A).

## S8b-2 design decision (user, 2026-12-07)

- **Approved 2026-12-07 by the user** (approval questions in the session; recorded by the Lead): (1) the S8b-2 design in this section and the SPEC 3.3/3.4 and 2.4 changes it names; (2) AC8: the allowed places for the artefact hashes add the one combined-hash constant in `crates/zkd-core/src/pins.rs` (kept equal to SPEC 2.4 by a C9 test) and the per-file hashes in the locked tests `crates/zkd-core/tests/forgery_pins.rs` and `crates/zkd-cli/tests/fetch_forgery_script.rs`; (3) split: S8b-2a (pins loader, `PINNED_COMBINED_SHA256`, `expected_for_regression`, `check_regressions`, `zkd report` wiring, ~100 [E]) then S8b-2b (Violations listing of rows, "None recorded." rule, escaping comment, ~30 [E]), each with its own red, green and review.
Recorded by the Spec owner from the Lead's relay of the user's answer. Status before the bullet above: pending the user's approval of this contract text, together with the then-provisional SPEC 3.4 paragraph and the AC8 question at the end. Applied 2026-12-07 by the Spec owner from the bullet above (no new approval is recorded by this line): AC8 amended in place, the S8c carried line amended, the S8b-2 Steps row replaced by S8b-2a and S8b-2b, the planned checks below sorted under S8b-2a or S8b-2b, and the SPEC markers removed with a dated header line.

**Decision.**
1. The pin checks live in a separate step, `check_regressions` (name may be adjusted, see the API below). `zkd report` (the CLI) runs it before rendering and refuses the matrix on any failure (exit `1`; no output directory created, no file written). For every `regressions[]` row:
   - `artefact_id` and `source_rev` equal an artefact's `id` and `rev` in `pins/zk-diff-harness/forgeries.json`;
   - `artefact_sha256` equals the SPEC 2.4 pinned combined value for that artefact; an artefact with no pinned combined value is refused (fail closed, user 2026-12-07);
   - `expected` equals SPEC 3.3 (regression expectations) for its verifier and artefact; a pair with no row in that table is refused;
   - `verifier` is in that artefact's `publish_verdicts_for` (review A7, C3; SPEC 5a).
2. `to_markdown` keeps the parts that need no pins: a row whose `verdict` differs from its `expected` is listed under Violations (A6, report half), and "Violations: None recorded." appears only when no cell and no row is a violation (C1). `to_markdown` and `to_json` do no pin check, so the locked `crates/zkd-report/tests/matrix_v3*.rs`, which call them with the placeholder `artefact_sha256` `"5a"` x 32, stay untouched and green.
3. C5: the doc comments of `md_text_cell` and `md_code_cell` in `crates/zkd-report/src/lib.rs` claim only what the code does: line breaks joined, ASCII punctuation except `-` backslash-escaped (text cell), backtick fence and `\`/`|` escaping (code cell). They do not claim that no renderer can link or format the value: GitHub mentions, issue references, bare-URL autolinks [I: review C5's inference] and Unicode bidi, zero-width and line-separator characters (B3, owned by S10) are not covered.
4. The `forgeries.json` Rust loader in `crates/zkd-core/src/pins.rs` refuses unknown keys at every level (C10), as SPEC 2.4 states the shape.
5. Tests: the new S8b-2 tests pass a **synthetic** pins table to the check function and never contain the real combined value (AC8); one test compares the code's pinned-value constant with the SPEC 2.4 paragraph (C9); CLI tests show that `zkd report` refuses each mismatch with a non-zero exit.

**Public API the red tests are written against.** The Test author may adjust names before red; whatever the locked tests name is what the Implementer writes.
- `crates/zkd-core/src/pins.rs`: `ForgeryPins`, `ForgeryArtefact`, `ForgeryFile`, each `#[serde(deny_unknown_fields)]`, fields as SPEC 2.4 lists them (`note` optional); `publish_verdicts_for` parsed as known verifier ids from strings only (an unknown id is refused); `pub fn forgeries() -> Result<ForgeryPins>` from the embedded file (`include_str!`, as the other pins loaders); `pub const PINNED_COMBINED_SHA256: &[(&str, &str)]`, pairs of (artefact id, SPEC 2.4 combined value).
- `crates/zkd-core/src/profile.rs`: `pub fn expected_for_regression(verifier: VerifierId, artefact_id: &str) -> Option<Expectation>`, the SPEC 3.3 regression table; `None` for any pair not in it.
- `crates/zkd-report/src/lib.rs`: `pub fn check_regressions(m: &ResultMatrix, forgeries: &ForgeryPins, combined: &[(&str, &str)]) -> Result<()>`. Three arguments, not two, because the combined value is not in `forgeries.json` (its shape is fixed by the locked `crates/zkd-core/tests/forgery_pins.rs`). The error names the failing row's field. A `/2` matrix and `regressions: []` pass.
- `crates/zkd-cli/src/main.rs`, `Cmd::Report`: parse; `check_regressions(&m, &pins::forgeries()?, pins::PINNED_COMBINED_SHA256)`; render both outputs to memory; only then create the output directory and write both files.
- `crates/zkd-core/src/matrix.rs`: optionally `RegressionRow::is_violation()` (verdict differs from expected), used by `to_markdown` (S8b-2b).

**Files.** Production: `crates/zkd-core/src/pins.rs`, `crates/zkd-core/src/profile.rs`, `crates/zkd-core/src/matrix.rs`, `crates/zkd-report/src/lib.rs`, `crates/zkd-cli/src/main.rs`. By step (2026-12-07 split): S8b-2a touches `pins.rs`, `profile.rs`, `crates/zkd-report/src/lib.rs` (`check_regressions` only) and `crates/zkd-cli/src/main.rs`; S8b-2b touches `crates/zkd-report/src/lib.rs` (`to_markdown` and the C5 comments) and, only for the optional `is_violation`, `matrix.rs`. Tests: new files under `crates/zkd-core/tests/`, `crates/zkd-report/tests/` and `crates/zkd-cli/tests/`, appended to `tests.lock`. All of these are already in "Files in scope", so the scope does not widen. No locked test, schema, pins file or `crates/zkd-core/src/lib.rs` line changes.

**Checks** (new test files in the crates above; names indicative; each names its bug class). Sorted by step on 2026-12-07 (split); no check was added, removed or changed by the sorting.

*S8b-2a (pins side):*
- `crates/zkd-core/tests/` (new file):
  - `pins::forgeries()` loads the committed file and its ids, revs and `publish_verdicts_for` equal the raw JSON. Bug class: C7 (regression rows tied to the wrong artefact).
  - An extra key at top level, in an artefact and in a file entry is refused; so is an unknown verifier id in `publish_verdicts_for`. Bug class: C10.
  - `PINNED_COMBINED_SHA256` equals the SPEC 2.4 `**Value.**` lines, read at run time, as a set of (id, value) pairs. The value is never written in the test. Bug class: C9.
  - `expected_for_regression` equals the SPEC 3.3 regression expectations table, row for row, and is `None` for `perch_zk`, `nethermind_main` and an unknown artefact id. Bug class: C9.
- `crates/zkd-report/tests/` (new file or files):
  - Control: synthetic pins (id `pr38_libra_forged`, so the SPEC 3.3 table applies; a synthetic 40-hex `rev` and a synthetic combined value, both different from the real ones, so an implementation that ignores its arguments and reads the embedded pins fails) and both published rows pass. A `/2` matrix and `regressions: []` pass.
  - From that passing base, one field changed at a time, each refused: `artefact_id` not pinned; `source_rev` not the pinned `rev`; `artefact_sha256` not the combined value; an artefact pinned in `forgeries` but absent from `combined`; `verifier` `perch_zk` or `nethermind_main`; `expected` flipped on either row. Each in both row positions. Bug classes: C7, C18 / G-OUTREACH (publication rule), C10.
- `crates/zkd-cli/tests/` (new file; scratch under `.cache/zk-diff-harness/test-scratch/`):
  - Control: a valid `/3` matrix built from the real `forgeries.json` and the SPEC 2.4 value read at run time makes `zkd report` exit 0 and write both files. The historical `/2` file also exits 0, with output to scratch.
  - Each mismatch above, including the placeholder `"5a"` x 32 hash, makes `zkd report` exit non-zero (`1`). The output directory is not created, and stderr names the field. Bug classes: C7, C18 / G-OUTREACH, C10.

*S8b-2b (render side):*
- `crates/zkd-report/tests/` (new file):
  - `to_markdown`: for each row and each verdict that differs from its `expected`, the Violations section has a line with the artefact id, the verifier and the observed verdict, and "None recorded." is absent. With no cell and no row violating, "None recorded." is present. With only a cell violating, it is absent. A violating row's `detail` holding a line break adds no line to `report.md`. Bug classes: C7, review C1.
- C5 (the `md_text_cell` and `md_code_cell` doc comments): no test is planned; the Spec reviewer reads the comments against the code.

**Crypto rules (ENGINEERING section 6) this step covers.** C7 (the regression rows `zkd report` publishes are tied to the pinned artefact and its SPEC expectation); C9 (combined-value constant and regression expectations table tested against SPEC); C10 for H, early, as the carried-line note above already accepts for the pins loader; C18 (publication rule enforced at `zkd report`).

**Size [E] and split proposal.** A rough estimate, not measured: loader structs and constant ~45, `expected_for_regression` ~12, `check_regressions` ~40, CLI wiring ~10, row violations and "None recorded." in `to_markdown` ~25, C5 comments ~5. About 130-150 production lines, over the ~100 budget. Proposal for the Lead, who splits: **S8b-2a**, the pins side (loader, constant, `expected_for_regression`, `check_regressions`, CLI wiring and their tests; ~100 [E]); then **S8b-2b**, the render side (row violations, "None recorded.", C5 comments and their tests; ~30 [E]). Neither part changes an acceptance criterion. **Applied 2026-12-07** (user, approval bullet item (3)): see the S8b-2a and S8b-2b rows of the Steps table.

**Resolved 2026-12-07** (user, approval bullet item (2)): the default below was chosen, and the two locked tests named after it join AC8's list for the per-file values; AC8 is amended in place. The original note follows.

**Needs the user: AC8 and the code constant.** AC8 limits where the artefact SHA-256 may appear in the tracked tree (pins file, SPEC 2.4, `work/CSK-003/`, published rows). The S8c carried line extends the search to the combined value. The decided code constant puts the combined value in `crates/zkd-core/src/pins.rs`, outside that list, so the AC8 check as written would fail on it.
- Proposed (default): add exactly that constant in `crates/zkd-core/src/pins.rs` to AC8's list.
- Alternative: production code reads the value from the SPEC text at build time. No copy, but production would then parse prose.

Found while checking: the per-file SHA-256 values already appear in two locked tests, `crates/zkd-core/tests/forgery_pins.rs` (lines 76-86) and `crates/zkd-cli/tests/fetch_forgery_script.rs` (lines 67-79). AC8's search as written also hits them. The user should say whether "the artefact SHA-256" in AC8 means the combined value only, or whether those two locked tests join the list. AC8 was not changed by this note (it was amended on 2026-12-07 after the user's answer, see AC8).

## S8b-3 additions from the S8b-2a reviews (2026-12-07)

**Status:** decided by the user on 2026-12-08, items 1-5 under "Decisions (user, 2026-12-08)" at the end of this section, with the approval line recorded by the Lead there. The user's answers are applied below. The SPEC text this section names is frozen (SPEC header line dated 2026-12-08). The step is split into S8b-3a and then S8b-3b (Steps table).

**Change log** (Spec owner; source `work/CSK-003/REVIEW-S8b2a.md` and the user's decision of 2026-12-07 recorded there: "E3 goes into S8b-3 (cell-table guard in `zkd report` and `zkd run`), wording approved by the user before its red step"):
- 2026-12-07: SPEC 3.4 paragraph "Regression artefacts are not cells" landed, provisional (E3; user decision 2026-12-07).
- 2026-12-07: SPEC 2.4 paragraph "Unique ids and the Rust loader" landed, provisional (E4, E5; their Decision column: S8b-3).
- 2026-12-07: S8b-3 row of the Steps table amended: cell guard (E3) and loader hardening (E4, E5) added; size re-estimated; provisional.
- 2026-12-07: "Checks, part S8b-3" below added (E3, E4, E5); provisional.
- 2026-12-07: split of S8b-3 into S8b-3a and S8b-3b proposed, not applied (bullet below the Steps table; the user decides).
- 2026-12-07: "What these checks cannot catch" gains the loader line (E8; its Decision column: "Spec owner, with E3") and the cell-guard line (E3, provisional).
- 2026-12-07: "Spec changes first" gains the landing paragraph for the two SPEC changes.
- 2026-12-08: the user's answers applied by the Spec owner from the Lead's relay: "Needs the user" replaced by "Decisions (user, 2026-12-08)"; decision items 2 and 4 record the chosen defaults; the S8b-3 row replaced by S8b-3a and S8b-3b rows, and the split bullet below the Steps table replaced; the checks sorted under S8b-3a and S8b-3b; the path rule added to decision item 5, the public API, the S8b-3a loader checks, SPEC 2.4 and the E8 line of "What these checks cannot catch"; the size re-estimated; the provisional markers removed here, in the Steps table, in "Spec changes first", in "What these checks cannot catch" and in the SPEC, with a dated SPEC header line for the freeze.
- 2026-12-08: decision item 4's reason corrected by the Spec owner at the Lead's request: `work/CSK-003/logs/` is gitignored (`.gitignore`: `work/*/logs/`), so the reason no longer says refusal output lands in a tracked log. The rule itself is unchanged.
- 2026-12-08: claims audit of S8b-2a (`work/CSK-003/REVIEW-claims.md`, section "CSK-003 S8b-2a claims audit"), wording and scope only, approved by the user 2026-12-08 ("Add the step prefixes"; recorded by the Lead): SPEC 3.3 and 3.4 say the row-violation listing and the "None recorded." rule apply from S8b-2b (F1); SPEC 3.4 "Regression artefacts are not cells" names S8b-3a for the `zkd report` refusal, the `zkd run` `matrix.json` writer check and the cell `input_sha256` parse, and S8b-3b for the regression family and its "no such cell" test (F2); SPEC 3.4 row checks read `forgeries.json` "as compiled into the binary" (F6, Spec owner part); SPEC 2.4 "of this paragraph" corrected to "of the paragraph above" (F9); one dated SPEC header line. In this contract: the E8 line of "What these checks cannot catch" names three extra rules of the locked `forgery_pins.rs`, the repeated file SHA-256 added (F8); the S8b-2a row's size gains the measured figure from EVIDENCE.md row 8 (F11). No rule, acceptance criterion, check, table or locked test changed; no hash value written.

No acceptance criterion's text or meaning changed. The cell guard is an added check under AC7's existing sentence that verifiers not in `publish_verdicts_for` never appear in `matrix.json`, `report.md`, `report.json` or `run.json`; it also refuses cells of published verifiers that carry the artefact. The loader hardening, the 2026-12-08 path rule included, is C10 work on AC7's pins file. AC8 is unchanged and no hash value is written by this section.

**Decision.**
1. **Cell guard, report side.** `zkd report` runs a cell check next to `check_regressions`, before it renders, creates the output directory or writes a file. It refuses (exit `1`) a matrix with a cell whose `input_sha256` equals a pinned combined value (SPEC 2.4) or whose case is `{"negative": "<name>"}` with `<name>` equal to a pinned artefact `id`. Any case kind, any verifier, published ones included. `/2` and `/3` alike: SPEC 3.4 renders `/2` files and they have cells, so exempting `/2` would move the sidestep there; the 2026-11-08 `/2` file has no cell this refuses (SPEC 3.4, measured by regex search).
2. **Exact comparison and the cell hash parse.** The comparisons are exact. The premise that lower-case hex is already enforced holds for `regressions[].artefact_sha256` (S8b-1, B6), **not** for the cell field: `Cell::input_sha256` in `crates/zkd-core/src/matrix.rs` is a plain `String` with no format check, so an upper-case copy of the pinned value would pass an exact comparison. Default: the matrix parser refuses a cell `input_sha256` that is neither empty nor 64 lower-case hex (the schema's existing pattern `^([0-9a-f]{64})?$`), for `/2` and `/3`. Alternative (the user's call): no parser change and an ASCII case-insensitive comparison; a padded or otherwise altered copy of the value would then still pass and render. **Decided 2026-12-08 (user decision 1): the default, the strict format check.**
3. **Cell guard, run side.** `write_matrix_json` in `crates/zkd-cli/src/runcmd.rs` runs the same check with the compiled pins after its `/3` completeness check and before `create_dir_all`, so a hit creates and writes nothing (exit `1`). `report.md`, `report.json` and `run.json` are written after it, as today. The regression family writes forgery verdicts only as `regressions[]` rows.
4. **Refusal text.** The error names the cell's position in `cells[]` and the matched field (`input_sha256` or `case`), and not the cell's verifier, verdict, `detail` or the matched value. Reason: refusal output ends up in logs and evidence excerpts, and those can be quoted into tracked files such as `work/CSK-003/EVIDENCE.md` (`work/CSK-003/logs/` itself is gitignored). **Decided 2026-12-08 (user decision 2): the default, kept.**
5. **Loader hardening (E4, E5).** `ForgeryFile::role` becomes a role enum parsed from JSON strings only (`proof`, `public_inputs`, `vk`). Parsing an artefact refuses a `files[]` without exactly one entry per role; parsing the file refuses a repeated artefact `id`. Parsing a file entry refuses a `path` with an empty, `.` or `..` component, components being the parts between `/` characters, so an empty path and a leading, trailing or doubled `/` are refused (SPEC 2.4 path rule; added 2026-12-08, user decision 4). The checks run when `ForgeryPins` is deserialised, so both `serde_json::from_str::<ForgeryPins>` (what the locked S8b-2a tests call) and `pins::forgeries()` refuse. Locked tests read by the Spec owner, not run [I]: `crates/zkd-core/tests/forgery_pins_loader.rs` says it does not touch `ForgeryFile::role` (header, line 32) and reads `files` as a list and `path`/`sha256` as strings; the synthetic pins in `crates/zkd-report/tests/regression_checks.rs` and `regression_checks_second_artefact.rs` have one file per role and distinct ids, and their paths (`synthetic/<name>/<role>`) have no empty, `.` or `..` component. So no locked test is expected to need a change.

**Public API the red tests are written against** (the Test author may adjust names before red; whatever the locked tests name is what the Implementer writes):
- `crates/zkd-core/src/pins.rs`: `pub enum ForgeryRole { Proof, PublicInputs, Vk }`; `ForgeryFile::role: ForgeryRole`; `files` stays `Vec<ForgeryFile>`, `path` and `sha256` stay `String`; `path` is checked against the path rule when it is deserialised.
- `crates/zkd-core/src/matrix.rs`: `Cell::input_sha256` stays `String`, deserialised with the schema pattern.
- `crates/zkd-report/src/lib.rs`: `pub fn check_cells(m: &ResultMatrix, forgeries: &ForgeryPins, combined: &[(&str, &str)]) -> Result<()>`, beside `check_regressions`, same arguments and the same reason for three of them.
- `crates/zkd-cli/src/main.rs`, `Cmd::Report`: `check_cells` with the same arguments as `check_regressions`, before rendering.
- `crates/zkd-cli/src/runcmd.rs`, `write_matrix_json`: `check_cells(m, &pins::forgeries()?, pins::PINNED_COMBINED_SHA256)` between the `/3` check and `create_dir_all`.

**Files.** All already in "Files in scope"; the scope does not widen. No locked test, schema, pins file or `crates/zkd-core/src/lib.rs` line changes.

**Checks, parts S8b-3a and S8b-3b** (new test files, or a new `#[cfg(test)]` module where named; names indicative; each names its bug class). Sorted by step on 2026-12-08 (split, user decision 3). Apart from the path cases added to the S8b-3a loader check by user decision 4, no check was added, removed or changed by the sorting.

*S8b-3a (guards and loader):*
- *Loader (E4, E5), `crates/zkd-core/tests/` (new file):* from the committed `forgeries.json` read at run time, one change at a time, through `serde_json::from_str::<ForgeryPins>`: a `role` outside the three (an unknown word, a valid role in upper case or padded with a space, a JSON number, `null`, the tagged `{"proof": null}` form); one file removed (role missing); one file's role changed to another's (role repeated); a fourth file with a valid role; a second artefact with the same `id`, in either position; a `path` with a `..` component (`forgery/../forged/proof`), a `.` component (`./forgery/forged/proof`), an empty component (`forgery//forged/proof`, a leading `/`, a trailing `/`), or empty. Each refused, in each file position where it applies. Control: the committed text parses, and its three roles are one each. Bug classes: C10; C7 (S8b-3b joins `vk || proof || public_inputs` by role, so a wrong or repeated role, or a second artefact with the same id, would join the wrong bytes); for the path cases, C10 (a `..` path could name a file outside the cache directory when S8b-3b reads cached files by these paths [I]; the SHA-256 check of I7 would still apply to what it reads).
- *Cell hash parse (E3), `crates/zkd-report/tests/` or `crates/zkd-core/tests/` (new file):* a cell `input_sha256` of 64 upper-case hex, mixed case, 63 or 65 digits, space-padded, non-hex, or `null` is refused, in a `/2` and a `/3` matrix. Empty and 64 lower-case hex are accepted. Bug class: C10.
- *Cell guard, library (E3), `crates/zkd-report/tests/` (new file; synthetic pins and synthetic combined values as in S8b-2a, never the real value, AC8):* control: a `/3` matrix with both valid rows and cells carrying other hashes and mutation names passes, and so does a `/2` matrix. Refused: a cell whose `input_sha256` equals the synthetic combined value, as a positive and as a negative case, for `perch_zk`, `nethermind_main` and a published PR #38 id, at the start and at the end of `cells[]`, in `/2` and `/3`, with and without rows; a negative cell named the synthetic artefact id with an empty `input_sha256`; the same for a second synthetic artefact, in either pins order (a check that looks at one artefact only fails). Each error names the field and the cell position, and contains neither the cell's verifier id, nor its verdict, nor the value. Bug classes: C18 / G-OUTREACH (publication rule sidestepped through `cells[]`), C10.
- *Cell guard, CLI (E3), `crates/zkd-cli/tests/` (new file; scratch under `.cache/zk-diff-harness/test-scratch/`):* E3's reproducer: a `/3` matrix with `regressions: []` and one cell `perch_zk`, `{"negative": "<the pinned artefact id>"}`, the SPEC 2.4 value read at run time (never written in the test, AC8), `verdict: accept`. `zkd report` exits `1`, the output directory is not created, and the refusal line names the field and contains neither `perch_zk` nor the value. The same with only the hash matching (a mutation-style name), with only the name matching (empty `input_sha256`), and as a `/2` document. Control: the historical `/2` file still exits 0 (the S8b-2a control). Bug class: C18 / G-OUTREACH.
- *Run side, writer (E3), `#[cfg(test)]` module in `crates/zkd-cli/src/` (`write_matrix_json` is `pub(crate)`):* handed a complete `/3` matrix with such a cell, `write_matrix_json` returns an error and the output directory does not exist afterwards. Bug class: C18 / G-OUTREACH.

*S8b-3b (regression family):*
- *Run side, regression family (E3), with the tests of AC7's second half:* a fake-verifier run with a synthetic artefact puts no cell in the matrix whose `input_sha256` equals that artefact's combined value or whose case names it; its verdicts appear only as `regressions[]` rows for the verifiers in `publish_verdicts_for`. Bug class: C18 / G-OUTREACH.

**Crypto rules (ENGINEERING section 6) this covers.** C18 (the publication rule holds for cells as well as rows, at both writers); C10 for H, early, as already accepted for the pins loader (role, repeated id, path components, cell hash form); C7 (S8b-3b replays the pinned files of one artefact, joined in the pinned role order).

**Gates.** C18 / G-OUTREACH: one more refusal path, no new output. G-ZK: no new claim and no new wording in any output. No network, no new dependency.

**Size [E] and split.** Rough, not measured. Additions: role enum and string-only parse ~15, one-per-role and repeated-id checks ~25, cell `input_sha256` parse ~8, `check_cells` ~25, wiring in `zkd report` and `write_matrix_json` ~7: about 80 production lines, plus ~10 for the path rule (user decision 4). With the original S8b-3 (~100 [E]) one row would come to about 190 [E], well over the ~100 budget. Proposed 2026-12-07 by the Spec owner; **applied 2026-12-08** (user decision 3; see the S8b-3a and S8b-3b rows of the Steps table):
- **S8b-3a**, guards and loader: loader hardening with the path rule, cell hash parse, `check_cells`, both wirings, and the checks under "S8b-3a" above; ~80 [E] plus ~10 for the path rule; waits for S8b-2a and S8b-2b.
- **S8b-3b**, the original S8b-3 (AC7 second half, adapter identity) plus the check under "S8b-3b" above; ~100 [E]; waits for S8b-3a.

Order reason: S8b-3b joins the artefact files by role and reads them by their pinned paths, so the strict role type and the path rule should exist before it, and the run writer's guard should be in place before the regression family can produce verdicts. Neither part changes an acceptance criterion.

**Decisions (user, 2026-12-08; relayed by the Lead)** (they replace the four questions the Spec owner put under "Needs the user" on 2026-12-07):
1. **Cell hash form: strict format check** (decision item 2's default). The matrix parser refuses a cell `input_sha256` that is neither empty nor 64 lower-case hex, for `/2` and `/3`. The ASCII case-insensitive comparison is not taken.
2. **Refusal text: kept** (decision item 4's default). The refusal names only the cell's position in `cells[]` and the matched field. It leaves out the cell's verifier, verdict, `detail` and the matched value.
3. **Split: S8b-3a, then S8b-3b.** S8b-3a: loader hardening, cell hash parse, `check_cells`, both wirings; ~80 [E] plus item 4. S8b-3b: the original S8b-3 plus the regression-family "no such cell" check; ~100 [E]. S8b-3b waits for S8b-3a. Applied in the Steps table.
4. **Path rule: added to S8b-3a.** The Rust loader also refuses a `files[].path` with an empty, `.` or `..` component (SPEC 2.4 path rule); ~10 [E]. Applied in SPEC 2.4 "Unique ids and the Rust loader", decision item 5, the public API, the S8b-3a loader checks and the E8 line of "What these checks cannot catch".
5. **Wording: as drafted, with changes 1-4.** This covers the text of this section, the S8b-3 row additions (now the S8b-3a and S8b-3b rows), the split proposal, the SPEC 2.4 "Unique ids and the Rust loader" and SPEC 3.4 "Regression artefacts are not cells" paragraphs, and the two "cannot catch" lines added on 2026-12-07.

**Approved 2026-12-08 by the user** (approval questions in the session; recorded by the Lead): items 1-5 above.

## Approved changes to locked tests
- 2026-12-04, user (ran the edit themselves): `crates/zkd-core/tests/prover_profile.rs` line 56 `.iter().copied().collect()` -> `.to_vec()` (clippy `iter_cloned_collect`); same assertion; `tests.lock` hash updated.

## What these checks cannot catch
- **The S8b-2a hash check shows naming, not delivery.** It compares `artefact_sha256` with a constant the Lead measured once (SPEC 2.4). It shows the matrix names the pinned bytes, not that those bytes reached the verifier; that rests on the S8b-3 run rule (bytes presented unchanged) and its test.
- **The pinned combined value is kept twice and measured once.** It is kept in SPEC 2.4 prose and in a code constant (S8b-2 design decision). The C9 test keeps the two equal. Neither copy is re-measured by any test, and no test file holds the value (AC8). A wrong measurement copied into both places passes.
- **A library caller of `to_markdown` skips the pin checks** (S8b-2 design decision). Only the `zkd report` command runs `check_regressions`. A program that calls `sik_zkd_report::to_markdown` or `to_json` directly can render a row with any artefact id, hash, source rev, expectation or verifier, `perch_zk` included. Such a row is listed under Violations only if its `verdict` differs from its `expected`. The locked `matrix_v3*.rs` tests do exactly this with a placeholder hash.
- **`zkd report` checks each row, not the set of rows.** It does not require a row for every verifier in `publish_verdicts_for` and does not refuse a repeated row. A matrix without the vulnerable control's row, the row that shows the regression test is real, passes `zkd report`. Completeness rests on `zkd run` writing one row per published verifier (S8b-3).
- **The `forgeries.json` Rust loader checks only part of SPEC 2.4** (`REVIEW-S8b2a.md` E8, added 2026-12-07; updated 2026-12-08 after user decision 4). As of S8b-2a the loader refuses unknown keys and unknown verifier ids only. From S8b-3a it also refuses a role that is not one of the three JSON strings, a `files[]` without exactly one entry per role, a repeated artefact id, and a path with an empty, `.` or `..` component. The other SPEC 2.4 value rules (schema, date, `repo` form, hex shapes) are checked on the committed file by the locked `crates/zkd-core/tests/forgery_pins.rs`, not by the loader; so are three rules that test adds beyond SPEC 2.4: no backslash in a path, no repeated path and no repeated file SHA-256 (the last two across the whole file). The loader reads the file embedded at build time, so a binary built from an edited `forgeries.json` without that test run gets none of these remaining checks. The path rule reads the text of a path only; it says nothing about what the path names in the cache on disk (symlinks below the cache root are the fetch script's rule, SPEC 2.4 "Cache symlinks").
- **The cell guard knows an artefact only by its pinned hash and exact id** (`REVIEW-S8b2a.md` E3, added 2026-12-07). `zkd report` and the `zkd run` writer refuse a cell whose `input_sha256` is the pinned combined value or whose negative case name is the exact artefact id. A hand-written cell that stands for the same bytes under another name (a look-alike or differently cased id, a mutation-style name) and with another or empty `input_sha256` passes, and every cell's `detail` is free text. `zkd report` cannot tell which bytes a hand-written cell stands for. What keeps unpublished verdicts out of the outputs is `zkd run` writing regression verdicts only as rows, tested with fake verifiers only; the guard catches the direct and the accidental path, not a determined hand edit. A library caller of `to_markdown` or `to_json` skips it, as for the row checks.
- **Pins compiled into the binary.** `zkd report` checks against the `forgeries.json` and the constant embedded when it was built, not against the files on disk at report time.
- **Synthetic pins test the comparison, not the values.** The library tests show that `check_regressions` compares rows with the pins it is given. Only the CLI tests and the C9 tests tie it to the committed `forgeries.json` and SPEC.
- **Row violations and the exit status.** S8b-2b makes `report.md` list row violations. Whether `zkd run` counts them toward its exit `1` is S8b-3's, and is not checked here.
- **Cell expectations are not recomputed by `zkd report`.** A matrix whose cell `expected` values disagree with the SPEC 3.3 expectation table still renders. Only regression rows are checked against SPEC.
- **The escaping covers what its comment says (C5), no more.** It covers line breaks and ASCII punctuation. Unicode bidi, zero-width and line-separator characters (B3) and Markdown injection through cell `detail`, verifier record and header strings (A14) are S10's. Renderer-specific linking of plain text is not covered.
- **The C5 comment wording is read, not tested** (S8b-2b, added 2026-12-07). No test checks that the `md_text_cell` and `md_code_cell` comments match the code; a later code change can make them wrong again unnoticed.
- **One artefact is not a class.** Replaying one published forgery shows how each verifier treats those exact bytes. It does not show that a verifier rejects other forgeries of the same class, for example one built against that verifier's own transcript or VK. A verifier with the same Libra flaw can still reject this artefact for an unrelated reason (proof length, VK parsing, transcript differences). So **"Perch rejects the artefact" does not mean "Perch does not have the flaw"**.
- **The fix itself is not exercised.** The fixed pin most likely rejects the old-format forgery on format or length alone. Unless upstream publishes a forgery attempt in the new format, nothing here tests the A(1) = 0 check. Fixed-pin `reject` is a format result, not a soundness result.
- **Byte mutations still cannot build algebraically consistent forgeries.** A clean negative suite, under either profile, is not evidence of soundness.
- **Uninformative cells.** Negative cells built from a base proof the verifier already rejects (fixed pin with stock ZK proofs, Perch with patched ZK proofs) say nothing. AC10 flags them, but the flag only labels them; it does not add coverage.
- **The oracles are not ground truth.** Stock bb 0.87.0 is itself in the affected range [P: zkVerify PR #441]. The patched bb is an unaudited third-party fork. Agreement with either is a consistency check.
- **No review by us.** We did no equation-by-equation review (C17). The only such review is upstream's, and it is not reproduced here.
- **Mutation testing covers only our code.** `cargo mutants` over the harness's verdict logic shows our tests notice deleted checks in our code. It says nothing about the verifiers.
- **Costs are not network costs.** Metering is the Soroban test-host cost model on one machine, not a network fee. One run per profile; reproducibility on another machine is not checked.
- **Facts date.** Upstream facts are as read on the S0 date. Pins and branches can move afterwards.
- **No zero-knowledge evidence.** The witness-hiding statistic is unchanged and is not evidence of zero-knowledge. G-ZK stays closed.
- **The fixed pin's honest path is untested (partial delivery, added 2026-12-01).** With the patched prover moved to M3b, no honest fixed-format ZK proof is run against `nethermind_pr38` in M3. Its ZK cells are expected `reject` and flagged uninformative, so M3 cannot show that the fixed verifier accepts valid ZK proofs, nor that its ZK negative cells mean anything.
- **Fake verifiers.** The unit tests use fake verifiers. Only the S11 runs touch real verifiers, and only for the pins and profiles listed.
- **B5 is guarded at one writer only** (S8b-1). `ResultMatrix::new` still builds a `/2` document. The guard covers the code that writes `matrix.json` for `zkd run`. In the same function, `report.json` (the same `to_json` output) and `report.md` have no check of their own; they are protected only by being written after the guard, and the source-text test looks only for the literal `"matrix.json"`. Any other path that serialises a matrix is not covered.
- **The `native.rs` scratch-path test reads source text** (S2 review F2). Its tests are `#[ignore]`d (they need nargo and bb), so a string-literal check stands in for a run; a dead literal plus a different real path would pass. The S11 runs, with `git status --porcelain`, are the real check.

## Out of scope
- Writing, modifying, extending or generating any forgery. Running upstream forging code or scripts. Per-sub-argument "free parameter" attacks (excluded by C18). Submitting anything to testnet or mainnet.
- Any contact with Nethermind, indextree, Perch, Cavern or OZ. Refreshing the drafts in `drafts/zk-diff-harness/` (ZKD-027). The private Perch note exists only if Perch accepts, and only under D7's location.
- A bb v5 prover profile; ZKD-024 per-field ZK mutations; ZKD-026 JSON Schema validation; ZKD-031 second matrix; ZKD-032 report diff (M13); `web/` (M14); CI and doc-link fixes (M6).
- Re-pinning Perch (unless D6's conditional applies, under a new approval).
- Any edit to `EVIDENCE_NOTICE`, `G_ZK_STATUS`, `docs/CRYPTO-RULES.md`, `docs/GATES.md`, `MILESTONES.md`, `TASKS.md` status, `.claude/**`, `CLAUDE.md`, `AGENTS.md` or `ENGINEERING.md`.
- C2, C10 and C12 for the harness (later milestones).
