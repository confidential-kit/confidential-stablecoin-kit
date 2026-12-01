# zk-diff-harness: SOURCES

Trust tags: [P] primary read or measured on the stated date, [S] secondary, [V] vendor, [I] inference, [E] estimate, [U] unverified. Discovery notes live in `/home/ezedikeevan/Desktop/blockchain/stellar/zero-to-one-discovery/notes/` (research output, not truth).

## Discovery notes (read in full or in the parts cited)
| Note | Used for |
|---|---|
| `zk_verifier_deep_dive.md` (2026-10-29, corrected 2026-10-31) | What PR #38 does and lacks (section 5), budget figures (3.2, 3.3), OZ model (4), options and the harness estimate (6, 7), safety notes (9). PRIMARY |
| `nethermind_zk_stance.md` (2026-10-31) | Nethermind and OZ stance, the five ZK ports and their licences (4), corrections (5), "duplicate vs beat" (6). PRIMARY |
| `privacy_tooling_ahead_of_mainnet.md` | Context: timeline, SDF/OZ asks, absorb risk |
| `hackathon_inventory.md` | Licences and last pushes of `aguilar1x` SDK, `anchorshield` (context; not used here) |
| `privacy_cross_chain_survey.md` | Context on other chains' bugs (staged caps, replaceable verifier) |

## Primary sources re-read on 2026-10-31 for this scaffold
| What | Where | Result |
|---|---|---|
| OZ circuits at the pin | `https://github.com/OpenZeppelin/stellar-contracts/tree/ddc327eb92d63709436da3a8455f641c2d5476c5/packages/confidential/circuits` (workspace `Nargo.toml`, six circuit packages, `vks/README.md`, `scripts/*.sh`, `constraints.baseline`) | Six circuits identified; VK header words and SHA-256 recorded in `pins/circuits.json` |
| OZ CI pins | `.github/workflows/noir.yml` at the same commit | nargo 1.0.0-beta.11, bb 0.87.0 |
| OZ verifier registry | `packages/confidential/src/verifier/mod.rs` | `CircuitType` discriminants 0,1,2,3,4,100; backed by Nethermind's crate |
| OZ proving rules | `packages/confidential/docs/sdk/proving.md` | Keccak mandatory; ZK must not be enabled while the verifier is non-ZK; public-input order is a wire contract |
| Nethermind main | `https://github.com/NethermindEth/rs-soroban-ultrahonk/tree/9aae9581eab7bc4c69209c0322e54e119ed3180e` | `lib.rs` (API, 456 fields), `Cargo.toml` (SDK 28), licences, tests directory |
| PR #38 | `https://github.com/NethermindEth/rs-soroban-ultrahonk/pull/38`; head `indextree/rs-soroban-ultrahonk@de1dfa7` | open, 0 comments, 0 review comments, dirty, SDK 26.0.1; `ProofFlavor`, `verify_with_flavor` |
| Perch | `https://github.com/stellar-registry/perch/tree/2258433aa340428d65676cd269c8e4240674deb1` | `vendor/ultrahonk-soroban-verifier` (NOTICE: base `c2160987`, Apache-2.0 repo / MIT crate), `zk.rs` constants and API, `scripts/zk-toolchain.sh` (pattern) |
| Release assets | `https://github.com/noir-lang/noir/releases` (v1.0.0-beta.9, beta.11); `https://github.com/AztecProtocol/aztec-packages/releases/tag/v0.87.0` | SHA-256 values in `pins/toolchain.json`; linux hashes recomputed from downloaded files |
| Pinned tools, run locally | `nargo --version`, `bb --version`, `bb prove/verify/write_vk --help`, `nargo compile/execute`, `bb write_vk/prove/verify` | Behaviour documented in SPEC section 2.2, 3.1, 6, 7 |
| crates.io | `soroban-sdk` versions (28.0.0, 27.0.6, 26.x), `ultrahonk_soroban_verifier` 0.1.0 | confirmed existing |
| Stellar CLI | `stellar --version` = 25.2.0; `stellar contract init` template pins `soroban-sdk = "25"` | Template SDK (25) is older than all three verifiers (26-28); this project follows the verifiers, not the template |

## External URLs
- OZ confidential README (ZK note): `https://github.com/OpenZeppelin/stellar-contracts/blob/v0.8.0/packages/confidential/README.md` [P, via notes]
- OZ audit PDF (CR-03): `https://github.com/OpenZeppelin/stellar-contracts/blob/v0.8.0/audits/Stellar%20Contracts%20Library%20v0.8.0%20Audit.pdf` [P, via notes; not re-read]
- Nethermind cost post: `https://www.nethermind.io/blog/making-noir-verification-cheaper-on-stellar` [P, via notes]
- Soroban limits: `stellar network settings` on mainnet, 2026-10-29 [P, via notes]

## Not opened or not verified
The OZ audit PDF itself; Nethermind's private plans; Aztec's audit scope document; Perch measurements (unreproduced); the Soroban budget API surface (spike ZKD-008); macOS hashes (taken from Perch's script and GitHub digests, not downloaded).
