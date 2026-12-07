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
- [ ] **AC8 (private-first replay).** `zkd forgery replay --private --verifiers <ids>` writes only under `.cache/zk-diff-harness/private/` (D7) and exits 0 if every verifier rejects, or 4 on any accept. Test: a fake verifier, then assert no file is written outside that directory. The Lead runs it for `perch_zk` and `nethermind_main` and tells the user the result. If anything accepts: `BLOCKED(C18/G-OUTREACH)`, a private draft for the maintainers under D7's location, and nothing in any tracked file (check: `git status --porcelain` plus a grep of the tracked tree for the private file names, and for the artefact SHA-256 outside `pins/zk-diff-harness/forgeries.json`, `docs/zk-diff-harness/SPEC.md` section 2.4, `work/CSK-003/` and the published `regressions[]` rows of the two PR #38 verifiers; **clarified 2026-12-01 by the Lead: the published rows and SPEC 2.4 carry the artefact SHA-256 by design**).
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
| S8b-2 | Test author, Implementer | Report enforcement of regression rows (review items A6 report half, A7, C1, C3, C5). A6: a row whose `verdict` differs from its `expected` is a violation, listed under Violations; each row's `expected` must equal SPEC 3.3 for its verifier and artefact, and `artefact_id` and `source_rev` must equal an artefact's `id` and `rev` in `pins/zk-diff-harness/forgeries.json`; `artefact_sha256`: compared with the pinned combined value in SPEC 2.4 ("Pinned combined value"; resolved 2026-12-07, option (a)). A7 + C3: `zkd report` refuses a matrix with a row whose verifier is not in that artefact's `publish_verdicts_for`. C1: "Violations: None recorded." appears only when no cell and no regression row is a violation. C5: the escaping comment in `crates/zkd-report/src/lib.rs` claims only what the escaping covers. Needs a Rust loader for `forgeries.json` in `crates/zkd-core/src/pins.rs` (none exists yet; unknown keys refused, C10) | ~100 | S8b-1, S7 |
| S8b-3 | Test author, Implementer | AC7, second half, as written: regression family in `zkd run`, publication filter, exit 4. Also the 2026-12-02 carried S8b line, second half: the adapter's `info.verifier` must equal the requested id. Tested with fake verifiers only; **no real `zkd run`** (none before S9) | ~100 | S8b-2 |
| S8c | Test author, Implementer | `zkd forgery replay --private` (AC8) | ~80 | S8b |
| S9 | Test author, Implementer | Patched profile in pins and script, help-text capture for the patched bb (AC6) **[moved to M3b]**; `--prover-profile` with the stock values (AC9); uninformative-cell flag (AC10, stock part) | ~100 (less after the move) | S4, D3 (settled: (c)) |
| S10 | Test author, Implementer, Claims auditor | "What this run cannot catch" section in `zkd-report`, PITCH and README wording, old-run `NOTICE.md` (AC12, AC13) | ~100 | S8b |
| S11 | Verifier, Lead | Runs: reproduce-vks under the stock profile, full matrix under the stock profile, private Perch replay (AC8, AC11). The patched-profile reproduce-vks and matrix runs (AC6, AC11 second bullet) **moved to M3b** | 0 code | all above, D4 |
| S12 | Verifier | `cargo mutants` (AC14), if approved | 0 code, plus tests for any survivor | S8b, S4 |

If a step grows well past about 100 lines, the Lead splits it before starting.

- **Step split, 2026-12-07 (Lead):** S8b split into S8b-1, S8b-2 and S8b-3. No acceptance criterion changed. "S8b" in the "Waits for" column of later rows means all three.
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
  - S8b-2: A6 (report half), A7, C1, C3 and C5;
  - S8b-3: AC7 second half, plus the adapter-identity half of the 2026-12-02 S8b line.

  A13 (SPEC 3.4 first paragraph names `/3`) landed on 2026-12-07, before S8b-1, by the Spec owner. The same edit states the unknown-key rule that B4 enforces.
- **S10:** B3 (Unicode bidi, zero-width and line-separator characters reach `report.md` unchanged) is owned by S10 together with A14, as one escaping step, test first.
- **S10 (Spec owner):** B7. The Spec owner decides in S10 whether adding the pins `role` to the verifier record stays `zkd-result-matrix/3` or needs a new schema version.
- **S8c:** the AC8 tracked-tree search includes the combined `vk || proof || public_inputs` SHA-256.
- **S9:** the `differential.rs` line above is owned by S9. No `zkd run` before S9 lands.

## Re-approval (AC2, shape change)
- 2026-12-04, user (approval question in the session): the verifier API change found in S6 and the `probe/src/lib.rs` edit are approved.

- 2026-12-07, user (approval questions in the session): (1) artefact hash option (a): the combined `vk || proof || public_inputs` SHA-256 is measured by the Lead (UPSTREAM-FACTS S8b addendum), added to SPEC 2.4 by the Spec owner, `forgeries.json` keeps its shape, and the report compares rows to it in S8b-2; (2) B5 'restrict': the `matrix.json` writer for `zkd run` refuses anything but a complete `/3` document and writes nothing, `ResultMatrix::new` stays for the `/2` fixture; (3) the 2026-12-02 carried line: duplicate active verifier ids refused in S8b-1, adapter identity (`info.verifier` equals the requested id) in S8b-3. The S8b split itself changes no acceptance criterion.

- 2026-12-07, user (approval question in the session): the SPEC 2.4 fail-closed rule is kept: `zkd report` refuses a regression row whose `artefact_id` has no pinned combined value.

- 2026-12-07, user (approval question in the session, after the Implementer's `BLOCKED(scope)` in S8b-1): files in scope widened for S8b-1 only: `crates/zkd-core/src/circuit.rs` and `crates/zkd-core/src/flavour.rs`, limited to replacing the derived `Deserialize` of `CircuitId` and `ProofFlavour` with the string-only reader (`deserialize_key`) used for verdicts. No other change to those files.

## Approved changes to locked tests
- 2026-12-04, user (ran the edit themselves): `crates/zkd-core/tests/prover_profile.rs` line 56 `.iter().copied().collect()` -> `.to_vec()` (clippy `iter_cloned_collect`); same assertion; `tests.lock` hash updated.

## What these checks cannot catch
- **The S8b-2 hash check shows naming, not delivery.** It compares `artefact_sha256` with a constant the Lead measured once (SPEC 2.4). It shows the matrix names the pinned bytes, not that those bytes reached the verifier; that rests on the S8b-3 run rule (bytes presented unchanged) and its test.
- **The pinned combined value lives in SPEC prose, not a table.** The S8b-2 test must compare the code's constant with that SPEC paragraph (C9), or the two can drift.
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
