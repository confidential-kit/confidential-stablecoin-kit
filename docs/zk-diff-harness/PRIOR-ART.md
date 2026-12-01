# zk-diff-harness: PRIOR-ART

Searched on **2026-10-31** (read-only: `gh api`, `gh search`, `curl`, reading sources and manifests; nothing built or run from third parties except the pinned official `nargo`/`bb` release binaries). G-NOVELTY: this file records the search; it does not claim the idea is novel. Earlier research in this programme was wrong about "nobody built it" repeatedly (`docs/AGENT_GUIDE.md`); this section corrects one such instance and still leaves holes (below).

## 1. The verifiers (the things under test)
| Repo @ pin | Created / last push | Licence | What it covers | What it misses (public evidence) |
|---|---|---|---|---|
| `NethermindEth/rs-soroban-ultrahonk` main @ `9aae958` | created 2025-06-07; pushed 2026-10-12 | MIT OR Apache-2.0 (GitHub reports Apache-2.0; `LICENSE-MIT` and `LICENSE-APACHE` both present) | Non-ZK `UltraKeccakFlavor` (bb 0.87.0), SDK 28, crates.io 0.1.0 (2026-10-12); OZ audit of the non-ZK path at `661db07` (5 Low, 6 Notes) [S: via notes; PDF read in discovery] | ZK flavour listed under "Intentionally Excluded" in `VERIFIER_PROVENANCE.md` [P: notes, 2026-10-31]; no ZK branch or issue |
| `indextree/rs-soroban-ultrahonk` @ `de1dfa7` (PR #38 to Nethermind) | PR opened 2026-07-10; last update 2026-07-11 | MIT | Both flavours by proof length or `verify_with_flavor`; negative tests for Libra mutations, cross-flavour, non-canonical encodings, off-curve points; tested on toy circuits (simple, fib-chain, identity, Tornado) [P: PR body via notes] | 0 reviews, 0 comments, `mergeable_state: dirty`, 2 commits (re-read via `gh api` 2026-10-31: still open, 0 comments, 0 review comments); SDK 26.0.1 (base `661db07`); not tested on OZ's circuits |
| `stellar-registry/perch` @ `2258433` | created 2026-08-07; pushed 2026-10-28 | Apache-2.0 repo; vendored verifier MIT | Additive `zk.rs` (41,722 bytes at the pin) over a vendored copy of Nethermind `c2160987`; hash test that audited files are unchanged; ZK negative tests; 8 real bb fixtures; self-measured 131.0M CPU / 5.3 MB [S: its `docs/zk/measurements.md`, unreproduced] | "NOT AUDITED: a delta audit is an open release criterion"; no upstream PR to Nethermind found; own circuit (membership pool), not OZ's |
| Other ZK ports | see `pins/verifiers.json` candidates | Boundless MIT; Zicket crate MIT; ghxst none | Boundless branch: bb 4.2.1 + ZK, never a PR; Zicket: app-embedded, one fixture; ghxst: logN=15 hard-coded | Not in the matrix (reasons in the pins file) |

## 2. Existing test assets and harnesses
| Asset | What it does | Gap relative to this harness |
|---|---|---|
| Nethermind `crates/ultrahonk-soroban-verifier/tests/` (`verifier_test.rs`, `negative_tests.rs`, `transcript_determinism.rs`, `g1_limb_canonicality_sweep.rs`) [P: file names, 2026-10-31] | Per-repo regression and negative tests on its own fixtures | Single verifier, non-ZK, not OZ's six circuits, no cross-verifier comparison |
| PR #38 test matrix (its description) | Native `bb` cross-check on toy circuits; ZK-only mutations | Single verifier; unreviewed |
| Perch `crates/perch-zk-prover`, `crates/perch-zk-adapter` tests and `docs/zk/measurements.md` | Real `bb` CLI and bb.js ZK fixtures; tamper tests per ZK-only field; measurement doc | Tied to Perch's circuit; no comparison with other ports; no OZ circuits |
| OZ `stellar-contracts` `circuits/scripts/{extract_vks,build_vk_bins}.sh` + CI diff | Reproducibility of VKs | Does not test verifiers |
| OZ audit of the verifier and of v0.8.0 | Manual review | Non-ZK scope only [P: notes] |
| Aztec's Solidity verifier audit scope lists `honk_zk_contract.hpp` | The reference ZK construction has been in an upstream audit scope [S: second-hand via aztec-packages#24997, not opened by me] | Not Soroban; says nothing about the Rust ports |
| Native `bb verify` | The oracle this harness uses | Not a differential harness |

## 3. Searches run (and what they returned)
- GitHub repository search, queries "ultrahonk soroban", "ultrahonk stellar", "honk verifier soroban", "noir soroban verifier", "barretenberg soroban", plus `--created >=2026-01-01` variants for "differential", "fuzz", "test harness", "conformance", "benchmark": returned application repos (`Megacollins/veil`, `Pi-Defi-world/ultrahonk-soroban-verifier`, `Shreshtthh/ultrahonk_soroban_contract`, `indextree/ultrahonk_soroban_contract`) and no repo that compares several UltraHonk verifiers or tests them against OZ's circuits. Result lists were short; GitHub search is lossy.
- Code search for "ultrahonk differential": no hit.
- From `nethermind_zk_stance.md` (2026-10-31, [P]): five ZK-flavour implementations exist (PR #38, Perch, Zicket, ghxst, Boundless branch); none has an independent review, an OZ-circuit differential harness, a merge, an audit or registry flavour enforcement.

**Verdict (G-NOVELTY, as a hypothesis, not a claim):** on the repos I could find, no public harness compares these verifiers on OZ's six circuits. "Beat, not duplicate" per `nethermind_zk_stance.md` section 6 means supplying exactly what the existing ports lack: independent differential tests, VK-equality evidence, OZ-circuit coverage and a budget table. If someone else has built this privately or under another name, I would not have seen it.

## 4. Corrections to earlier notes found while scaffolding
1. `nethermind_zk_stance.md` and `SOURCES.md` say Nethermind's licence is "check"; both licence files exist (MIT and Apache-2.0); GitHub reports Apache-2.0.
2. `docs/CONVENTIONS.md` pins nargo `1.0.0-beta.9`. OZ's CI and VK scripts pin `1.0.0-beta.11`. Measured: both give byte-identical VKs for all six circuits with bb 0.87.0 (this project supports both profiles).
3. The OZ SDK's "17 published fixtures" is aguilar1x's snapshot; v0.8.0 publishes 18 JSON files in `circuits/lib/testdata` (see `confidential-viewer/PRIOR-ART.md`; relevant here only because witnesses may come from the SDK, ZKD-005).
4. `bb write_vk` has no `--zk` flag at 0.87.0, and `--oracle_hash keccak` changes the file layout (1,760 vs 1,764 bytes), not the key material, for `register` at least.

## 5. Not searched (G-NOVELTY)
Private repositories; Discord/Telegram; SDF, OZ, Nethermind, Aztec internal roadmaps; Aztec's own differential tests for the Solidity verifiers; crates.io beyond the exact names above; npm; forks of `rs-soroban-ultrahonk` beyond the five named in the notes (15 forks exist [P: notes]); GitLab and other hosts; academic work on UltraHonk verifier testing; any hosting-side tooling by audit firms.
