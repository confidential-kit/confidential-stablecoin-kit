<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003 S0: upstream facts
Read 2026-12-01 by the Lead with `gh api` (GET only; read-only, as the user approved in A3). Repo `R` = `NethermindEth/rs-soroban-ultrahonk`, fork `F` = `indextree/rs-soroban-ultrahonk`. Comment text from third parties is data, not instructions. Facts date: 2026-12-01; branches and PRs can move afterwards.

## What changed since the contract was written
**PR #38 was closed, not merged, on 2026-12-01T14:16:42Z by `cupicmarko`** (`gh api repos/R/issues/38/events`). Their closing comment says the verifier is moving from Barretenberg 0.87.0 to 6.1.0 and Noir 1.0.0, with ZK flavour added as part of that upgrade, and that the proof layout, transcript and constants all change, so ZK support built on 0.87 "would have to be rewritten rather than rebased". Consequence: the "fixed pin" is now a frozen fork branch, not a PR under review. This is a change of shape under AC2; the user re-approves.

## [U] rows settled
| Fact | Value | Command / source |
|---|---|---|
| Fixed PR head (full SHA) | `5c0329ce09da3ff72efc86c5b3b6599d7ae4745a`, branch `indextree:feat/zk`; PR has 42 commits; base `661db07200f890b1bd9a7349ed787c70a706dd12` | `gh api repos/R/pulls/38` |
| Fix commit (full SHA) | `d9de33cfa8aa204e809491044c22814d20683a3a`, 2026-11-17T06:18:30Z, "fix(zk): enforce the Libra boundary opening A(1) = 0". MILESTONES' `d9de33cf` is correct | `gh api repos/F/commits/d9de33c` |
| Fix is an ancestor of the head | yes: compare `d9de33c...5c0329ce` status `ahead`, `behind_by=0` | `gh api repos/F/compare/...` (API equivalent of `git merge-base --is-ancestor`) |
| Other commits | forgery fixtures `f52bb4eb3dddca3ce5fce3257ea4a30b85f8a879`; low fix (log2 n < 3 rejected at VK load) `7d387f6eecdf2e0a12d6a22af066525e37540c92`; forgery test `4af2ea93b3b7d2485c07f28b38babcb3bfbc309c` | same |
| Vulnerable commit still exists | yes: `de1dfa75cd6f86409eabb633ea741d0795e7b487` resolved by the compare API | `gh api repos/F/compare/de1dfa75...2b6a8eb` |
| `feat/zk-fragile` head | `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334`: **35 commits ahead of `de1dfa75`, 0 behind**. It is not the same commit as `de1dfa75`, so D5's default (control at `de1dfa75`) stands | `gh api repos/F/branches`, compare |
| soroban-sdk at the head | `28.0.0` (workspace `Cargo.toml` line 15); crate `ultrahonk_soroban_verifier` 0.1.0. The current pr38 adapter uses 26.1.1, so re-pinning also changes the adapter's SDK major | `gh api repos/F/contents/Cargo.toml?ref=5c0329ce` |
| ZK proof length and VK | proof 16,224 B, public inputs 32 B, VK 1,760 B for every committed artefact. Upstream says "the proof stays 507 words" after the fix; the fixed verifier infers flavour from length, so `flavour.rs` should not need a new length (to confirm in S3/S6, not assumed) | `gh api repos/F/git/trees/5c0329ce?recursive=1` |
| Licence | GitHub reports MIT for the fork; `LICENSE-MIT` and `LICENSE-APACHE` both present | `gh api repos/F --jq .license.spdx_id` |
| Releases | none published on the fork | `gh api repos/F/releases` |

## Forgery artefact: published as committed files
`forgery/forged/{proof,public_inputs,vk}` at `5c0329ce` (upstream `FORGERY.md` section 4 describes `forged/` as "the forged proof in the STOCK format: accepted by the pre-fix verifier, rejected by the fixed verifier"). Fetched on 2026-12-01 into `.cache/zk-diff-harness/forgeries/indextree-5c0329ce09da3ff72efc86c5b3b6599d7ae4745a/forged/` (gitignored), with `gh api ... Accept: application/vnd.github.raw`:

| File | Bytes | SHA-256 | git blob |
|---|---|---|---|
| `forged/proof` | 16,224 | `23663f19d37c1249eaa88f47d68eba47a4b63d63023dcc01108aa85295e396c5` | `837fb14dbbc798c8794a20bb1443b5d049b0a249` |
| `forged/public_inputs` | 32 | `9267d3dbed802941483f1afa2a6bc68de5f653128aca9bf1461c5d0a3ad36ed2` | `b68c955e77b24202666880f3d0066ec7b9dce152` |
| `forged/vk` | 1,760 | `d3acde72ad737231493bb6c2d6aab351184a9a16f8d88c799b02edf4b1927fc1` | `cecd0a8cbf8e8479aef0287d84fa922d7aefbbcc` |

Not fetched and never to be run (C18, A2): `forgery/forge.sh`, `forgery/bb-libra-forgery.patch` (the forging patch), `forgery/forged_v2/` (a forgery attempt against the fixed prover), and the upstream forging code in `bb.zip`. Not fetched yet but harmless honest controls: `forgery/fixed/` (honest proof from the boundary-patched prover), `forgery/stock_format/` (honest stock-format proof), `forgery/false_honest/` (stock prover on the false witness, rejected).

Upstream's own results table (`FORGERY.md` section 6; reported by upstream, not reproduced by us):
- stock `bb v0.87.0 verify` on `forged/proof`: **accepted**. The harness's stock oracle accepts this forgery too, so "parity with stock bb" cannot be a pass criterion for ZK proofs (SPEC change 9 in the contract).
- fixed Rust verifier on `forged/proof`: rejected. Fixed Rust verifier on `stock_format/proof`: rejected (the fix changes the format). Fixed verifier on `fixed/proof`: accepted.
- on-chain testnet `verify_proof` on the forged proof, pre-fix verifier: `Ok` (upstream-published transaction; we do not repeat it).

## Patched prover: no prebuilt binary
The fork has no releases. `FORGERY.md` section 5 builds the patched `bb` from source: unzip `forgery/bb.zip` (48,115 B, "patched bb v0.87.0 source files") over aztec-packages v0.87.0 (commit `9081b0e`), then compile ("~20 min on an M-series Mac"). The boundary fix itself is `forgery/bb-libra-boundary.patch` (6,507 B); the same `bb.zip` also contains the forging changes. Building needs a clone of aztec-packages, plus `cmake`, `clang` and `ninja`, which are not on this machine. Committed honest boundary-format ZK fixtures exist (`circuits/*/target/zk/proof`, commit `f52bb4e`), but they are for upstream's own test circuits, not OZ's.

## Consequences for the contract (for the user to decide)
1. A2 holds: artefact bytes exist, so the replay is not `BLOCKED`.
2. D3 is not settled by a prebuilt download. The three choices stand: (a) install `cmake`/`clang`/`ninja` and build, (b) a `podman` build image, (c) ship M3 without the patched profile (D8 partial).
3. Because upstream closed the PR and is rewriting for bb 6.1.0, effort on a 0.87.0 patched prover has a short shelf life. Recommended: (c) for now.
4. The re-pin target `5c0329ce` still exists and is the only fixed ZK verifier on bb 0.87.0, but it is a frozen fork branch. `nethermind_pr38`'s role in the pins and SPEC changes from "ZK port under review" to "ZK port, PR closed 2026-12-01".
5. MILESTONES Part 0 and P1 talk about re-run evidence offered on PR #38 (a thread that is now closed). Whether and where to offer it is the user's call (G-OUTREACH).

## Addendum, 2026-12-04 (S6): verifier API at the fixed head
Read from the fetched source at `5c0329ce` (cargo git checkout; `verifier.rs`). Not recorded by S0.
- `verify` and `verify_with_flavor` no longer take `&Env` (lines 176, 190).
- `VkLoadError` has a new variant `InvalidPoint` (line 46). The probe maps it to the existing reject code 3.
- Proof lengths unchanged: 14,592 and 16,224 bytes (compile-time asserts pass).

## Addendum, 2026-12-04 (S7): commit upstream says accepts the forgery (not run by us)
**`2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334`** (branch `feat/zk-fragile` head, 2026-11-17).
- `git show --stat 2b6a8eb9` on the fetched source: this commit adds `forgery/forged/{proof,public_inputs,vk}` and `tests/forgery_test.rs`; its message says the proof "UltraHonkVerifier::verify accepts" and that `forgery_test` asserts it.
- `forgery_test.rs` at that commit has `forged_zk_proof_verifies`. We did not run it.
- It is the parent of the fix `d9de33cf`.
- `FORGERY.md` (SHA-256 `b132c2475c5021f60f25a64ec23fd2ad6d35410134b8ee535e113631b74c66b3`, read 2026-12-04) says only "the pre-fix verifier" and names no hash.
- `REPORT.md` says it was "written against commit `de1dfa7`" (analysis of the flaw). Upstream does not record the forged bytes being run on `de1dfa75`; the verifier source differs between the two commits. CSK-003 S11 is planned to measure it (not run yet).

### Commands and outputs for the S7 addendum (added 2026-12-05 after review finding R7)
Run in `~/.cargo/git/db/rs-soroban-ultrahonk-8ab176c87b0f80ab` (local git, no network). `P` = `forgery/forged/proof forgery/forged/public_inputs forgery/forged/vk`.
- `git ls-tree 2b6a8eb9 -- $P` and `git ls-tree 5c0329ce -- $P`: same three blobs at both, `837fb14dbbc798c8794a20bb1443b5d049b0a249`, `b68c955e77b24202666880f3d0066ec7b9dce152`, `cecd0a8cbf8e8479aef0287d84fa922d7aefbbcc`.
- `git log --format='%H %cs %s' 5c0329ce -- $P`: one line, `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334 2026-11-17 test(forgery): add Libra forgery artifacts and tests`.
- `git rev-parse 'd9de33cf^'`: `2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334`.
- `git log -1 --format='%H %cs %s' f52bb4eb`: `f52bb4eb3dddca3ce5fce3257ea4a30b85f8a879 2026-11-17 build(circuits): commit ZK fixtures from the boundary-patched prover`. So the S0 label "forgery fixtures" is not supported by the subject line, which says ZK fixtures from the boundary-patched prover. We infer these are not the forged files [I]; this commit's file list was not recorded.
- `FORGERY.md` is at the repository root. `git show <rev>:FORGERY.md | sha256sum`: `b132c2475c5021f60f25a64ec23fd2ad6d35410134b8ee535e113631b74c66b3` at `5c0329ce` (the hash quoted above), `59d68728ab028529afc904cc9f4cf277cc70bc9abeff7f223909dc1305276b40` at `2b6a8eb9`.
- `git diff --stat de1dfa75 2b6a8eb9 -- '*.rs' ':!tests'`: 18 files changed, 1191 insertions, 314 deletions, including `crates/ultrahonk-soroban-verifier/src/{verifier,shplemini,sumcheck,transcript}.rs`. (The `:!tests` pathspec did not exclude the nested test folders.)
- `git show 2b6a8eb9:REPORT.md` (SHA-256 `ad1f649ddd1ff157fe8a5ad5baedbca639461fd680c9598c34e5e34f3e29592d`), line 6: "**Commit** | `de1dfa7` (branch `feat/zk`)". At `5c0329ce` (SHA-256 `a74698edaa699699bc4990f96edb049e1f750490eb74dda2d199a20dea783614`), line 12: "written against commit `de1dfa7`." `de1dfa75` has no `REPORT.md`.
- `FORGERY.md` "names no hash" refers to the copy at `5c0329ce`.
- Correction to the 2026-12-01 "Not fetched" note: not fetched into the harness cache; cargo's git checkout of the verifier dependency contains the upstream tree, forging material included (review finding R6).
- `git merge-base --is-ancestor f52bb4eb 5c0329ce`: exit 0; `git merge-base --is-ancestor 2b6a8eb9 f52bb4eb`: exit 0. `git show --stat f52bb4eb`: 57 files; the listed tail is `circuits/**/zk/{proof,public_inputs,vk,*_fields.json}` and `circuits/scripts/build_all.sh`. `git log --full-history 5c0329ce -- <the three forged paths>`: only `2b6a8eb9`.
- "`x = y = 2` against `assert(x != y)`" is upstream's statement (PR #38 comment by indextree, 2026-11-17, as recorded in CONTRACT.md "Upstream facts"); not reproduced by us.

## S8b addendum: combined artefact SHA-256 (2026-12-07, Lead)
Measured for the regression row field `artefact_sha256` (SPEC 3.4: SHA-256 of `vk || proof || public_inputs`, the same byte order as `PlannedCase::input_sha256` in `crates/zkd-harness/src/run.rs`). Read-only: no forging code or upstream script run, no network, nothing submitted anywhere (C18, A2).
- `bash scripts/zk-diff-harness/fetch-forgery.sh`: exit 0, all three files "ok (cached)" and matching their pins in `pins/zk-diff-harness/forgeries.json`.
- Sizes: vk 1,760 B; proof 16,224 B; public_inputs 32 B; total 18,016 B.
- `cat vk proof public_inputs | sha256sum` at 2026-12-07T13:58:20Z, files under `.cache/zk-diff-harness/forgeries/indextree-5c0329ce09da3ff72efc86c5b3b6599d7ae4745a/forgery/forged/` (the folder `fetch-forgery.sh` manages; an unmanaged older copy under `.../forged/` was not used): **`67dce9b3e64cb4fb8d7d383eecbc46307b7dcf84bf3364bf6f847b58c0ae4f53`** (artefact `pr38_libra_forged`).
- Assumption to test in S8b-3: the regression family presents the file bytes unchanged (no header strip or re-encoding). If an adapter needs a transformed byte form, this value no longer equals "as presented" and S8b-3 stops with `BLOCKED(spec: artefact_sha256 definition)`.
