# zk-diff-harness: PROVENANCE

Nothing third-party is copied into this project (G-LICENCE, ADR-0001). This file lists every external thing the project **depends on or downloads**, how it is pinned, and under which licence, so the programme-level `docs/THIRD_PARTY.md` and `NOTICE` can be updated by their owner (request in the scaffold report). Dates are 2026-10-31.

## Git dependencies of the adapters (compiled, not committed)
| Component | Source @ commit | Licence as read | Used in | Pinned in |
|---|---|---|---|---|
| `ultrahonk_soroban_verifier` (Nethermind main) | `https://github.com/NethermindEth/rs-soroban-ultrahonk` @ `9aae9581eab7bc4c69209c0322e54e119ed3180e` | MIT OR Apache-2.0 | `adapters/nethermind-main` | `Cargo.toml`, `pins/verifiers.json`, `main.rs` |
| `ultrahonk_soroban_verifier` (PR #38 head) | `https://github.com/indextree/rs-soroban-ultrahonk` @ `de1dfa75cd6f86409eabb633ea741d0795e7b487` | MIT | `adapters/nethermind-pr38` | same |
| `ultrahonk_soroban_verifier` + `zk.rs` (Perch) | `https://github.com/stellar-registry/perch` @ `2258433aa340428d65676cd269c8e4240674deb1`, path `vendor/ultrahonk-soroban-verifier` | repo Apache-2.0; crate MIT | `adapters/perch-zk` | same |

Each pulls its own `soroban-sdk` (28, 26, 27) from crates.io. Adapter `Cargo.lock` files are created by the first build and committed by ZKD-002.

## Downloaded tools (installed outside the repo by `scripts/zk-toolchain.sh`)
| Tool | Release | Licence [U: not re-read; Noir is Apache-2.0/MIT, Barretenberg Apache-2.0 per upstream, verify at install] | SHA-256 pin |
|---|---|---|---|
| nargo 1.0.0-beta.9 / 1.0.0-beta.11 | `noir-lang/noir` releases | see above | `pins/toolchain.json` |
| bb 0.87.0 | `AztecProtocol/aztec-packages` release `v0.87.0` | see above | `pins/toolchain.json` |

## Read-only checkouts (git-ignored, never edited)
| What | Source @ commit | Licence | Where |
|---|---|---|---|
| OZ `stellar-contracts` circuits | `https://github.com/OpenZeppelin/stellar-contracts` @ `ddc327eb92d63709436da3a8455f641c2d5476c5` (tag v0.8.0), sparse `packages/confidential/circuits` | MIT | `.cache/oz-stellar-contracts` by `scripts/fetch-circuits.sh` |
| Verifier sources for human review (optional) | the three pins above | as above | `third_party/<id>` by `scripts/fetch-verifiers.sh` |

## Pattern credit (no code copied)
`scripts/zk-toolchain.sh` follows the pattern of `stellar-registry/perch` `scripts/zk-toolchain.sh` (pinned digest, download, verify, then unpack, repo-local install). The script was written independently; the pinned digests are public facts that also appear in the upstream release metadata.

## Data derived from third parties (facts, not copied text)
VK header words and SHA-256 values of OZ's six `.vk.bin` files; circuit names and `CircuitType` numbers; proof-length constants. Test vectors from OZ's `circuits/lib/testdata/*.json` (`scalar_mul`, `vk_from_sk`, `pvk_from_vk`) were used by hand to build a synthetic `register` witness (not committed at scaffold; ZKD-006 commits a derived fixture with provenance and OZ's MIT notice if any vector value is stored).
