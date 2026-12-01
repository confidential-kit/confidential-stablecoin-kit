# ZK verifier differential report

> Evidence for reviewers, not an audit and not a proof of zero-knowledge. A statistical difference between ZK proofs of one witness is a witness-hiding sanity check only. Gate G-ZK stays closed until a ZK verifier is merged upstream, released, adopted by the token in use, and independently audited.

- Gate status: **G-ZK: CLOSED (OZ verifier is non-ZK; no ZK verifier merged upstream)**
- Generated on: 2026-11-08
- Toolchain: nargo 1.0.0-beta.11, bb 0.87.0 (profile oz)
- OZ circuits commit: `ddc327eb92d63709436da3a8455f641c2d5476c5`

## Verifiers under test

| Verifier | Repo | Commit | Licence | Audit status |
|---|---|---|---|---|
| `nethermind_main` | https://github.com/NethermindEth/rs-soroban-ultrahonk | `9aae9581eab7bc4c69209c0322e54e119ed3180e` | MIT OR Apache-2.0 | OpenZeppelin audit of the non-ZK verifier, window 2026-08-10..08-28, report 2026-09-18, at commit 661db07; 5 Low, 6 Notes. ZK paths: none. |
| `nethermind_pr38` | https://github.com/indextree/rs-soroban-ultrahonk | `de1dfa75cd6f86409eabb633ea741d0795e7b487` | MIT | None. AI-assisted per the PR body; no human review. |
| `perch_zk` | https://github.com/stellar-registry/perch | `2258433aa340428d65676cd269c8e4240674deb1` | Apache-2.0 (perch repo); MIT (vendored verifier crate, see its LICENSE and NOTICE) | None for the ZK delta. Perch's docs/zk/README.md lists a delta audit as an open release criterion. Self-measured 131.0M CPU / 5.3 MB (2026-10-03, unreproduced). |

## Valid proofs: accept/reject agreement

| Circuit | Proof | native `bb verify` | `nethermind_main` | `nethermind_pr38` | `perch_zk` |
|---|---|---|---|---|---|
| register | non-ZK | accept | accept | accept | accept |
| register | ZK | accept | reject | accept | accept |
| withdraw | non-ZK | accept | accept | accept | accept |
| withdraw | ZK | accept | reject | accept | accept |
| transfer | non-ZK | accept | accept | accept | accept |
| transfer | ZK | accept | reject | accept | accept |
| spender_transfer | non-ZK | accept | accept | accept | accept |
| spender_transfer | ZK | accept | reject | accept | accept |
| set_spender | non-ZK | accept | accept | accept | accept |
| set_spender | ZK | accept | reject | accept | accept |
| clawback | non-ZK | accept | accept | accept | accept |
| clawback | ZK | accept | reject | accept | accept |

## Negative tests (all must reject cleanly)

| Verifier | Cases | Rejected | Accepted | Crashed | No entry point (no expectation) |
|---|---|---|---|---|---|
| `nethermind_main` | 744 | 732 | 0 | 0 | 12 |
| `nethermind_pr38` | 744 | 744 | 0 | 0 | 0 |
| `perch_zk` | 744 | 744 | 0 | 0 | 0 |

By case family (all verifiers, all circuits):

| Family | Cells | Rejected | Accepted | Crashed |
|---|---|---|---|---|
| proof bytes (flip, non-canonical, length) | 576 | 576 | 0 | 0 |
| public inputs (value, order, count, alignment) | 360 | 360 | 0 | 0 |
| seeded single-bit fuzz | 1152 | 1152 | 0 | 0 |
| flavour enforcement | 72 | 60 | 0 | 0 |
| cross-circuit (proof or VK of another circuit) | 72 | 72 | 0 | 0 |

## Agreement with the native reference (`bb verify`)

A cell is compared when the verifier claims the flavour the case is judged under and returned accept or reject. Agreement with bb is evidence of port fidelity for these inputs, not of security (bb's own `--zk` mode is not independently audited here).

| Verifier | Compared | Agree | Disagree |
|---|---|---|---|
| `nethermind_main` | 378 | 366 | 12 |
| `nethermind_pr38` | 756 | 732 | 24 |
| `perch_zk` | 756 | 732 | 24 |

| Verifier | Circuit | Proof | Case | bb | Verifier | Input SHA-256 |
|---|---|---|---|---|---|---|
| `nethermind_main` | register | non-ZK | extend_proof@1 | accept | reject | `af90b5debee75bb01fdf766d449979c2483b2eef2c4f93023c63df66b9a9f33b` |
| `nethermind_main` | register | non-ZK | extend_proof@32 | accept | reject | `62723aea2a717a3fa674f8ebaa1826754606d245f309a0f590ecd1b15a6791fa` |
| `nethermind_main` | withdraw | non-ZK | extend_proof@1 | accept | reject | `4e5ec8c3a60284ed053c5f31c9b4ba17dbb5362e3d2294c589f58509e7430e93` |
| `nethermind_main` | withdraw | non-ZK | extend_proof@32 | accept | reject | `ae762c387eaae00daab47f459e6cd86460f41b8cbf3619e14fc1893e3573c6b4` |
| `nethermind_main` | transfer | non-ZK | extend_proof@1 | accept | reject | `162b2c44a713c8a57dc2e530ec4fea4fc9b56d4148d507077e94a40778f01027` |
| `nethermind_main` | transfer | non-ZK | extend_proof@32 | accept | reject | `a174842df0103c285bea478cbe88f57cbf21fccee4dfe452379ac9c97e8ac20b` |
| `nethermind_main` | spender_transfer | non-ZK | extend_proof@1 | accept | reject | `0b5dd5946e27055fe0fd8bf60f3a2faf24621b8d88bad599a8467445621204b5` |
| `nethermind_main` | spender_transfer | non-ZK | extend_proof@32 | accept | reject | `4b8e5ca61f8bd40fdd544c1985b590668d433025bf3d49c5b4789fb89f26ae3e` |
| `nethermind_main` | set_spender | non-ZK | extend_proof@1 | accept | reject | `483f6722d9697260ff6109a16752516a01d0122cc67540d37d610cb2ce90aef3` |
| `nethermind_main` | set_spender | non-ZK | extend_proof@32 | accept | reject | `2eebb94a3a65bf0b808d3cf1aa8fe5ae3557eded109c200ac2c6ee7e2fc43f51` |
| `nethermind_main` | clawback | non-ZK | extend_proof@1 | accept | reject | `022c7b6ae2a3c038db8e39cb64845a85510a33ab3efcb1469525e77968c106e9` |
| `nethermind_main` | clawback | non-ZK | extend_proof@32 | accept | reject | `0431e752e91812466f2f4dad2c0935966100a59b7b5b3e84e70697fe64fdd5a0` |
| `nethermind_pr38` | register | non-ZK | extend_proof@1 | accept | reject | `af90b5debee75bb01fdf766d449979c2483b2eef2c4f93023c63df66b9a9f33b` |
| `nethermind_pr38` | register | non-ZK | extend_proof@32 | accept | reject | `62723aea2a717a3fa674f8ebaa1826754606d245f309a0f590ecd1b15a6791fa` |
| `nethermind_pr38` | register | ZK | extend_proof@1 | accept | reject | `79c5e6b3bbac925d223ca0c35e41baac79a3bbfbd2b6d463cc49341fed9a8645` |
| `nethermind_pr38` | register | ZK | extend_proof@32 | accept | reject | `63bd183d972642644801a4df1e9dbb041059b3f60e9172511889498c3c14287a` |
| `nethermind_pr38` | withdraw | non-ZK | extend_proof@1 | accept | reject | `4e5ec8c3a60284ed053c5f31c9b4ba17dbb5362e3d2294c589f58509e7430e93` |
| `nethermind_pr38` | withdraw | non-ZK | extend_proof@32 | accept | reject | `ae762c387eaae00daab47f459e6cd86460f41b8cbf3619e14fc1893e3573c6b4` |
| `nethermind_pr38` | withdraw | ZK | extend_proof@1 | accept | reject | `8c77f9f6e93e7ee0b63ac820bf48afc83777772bf7acc98d19fdd08c7f1d4ae8` |
| `nethermind_pr38` | withdraw | ZK | extend_proof@32 | accept | reject | `f6a6f1162265ef8365e420edc10830e34eaa1fc850d90d441da32f777f4acc6e` |
| `nethermind_pr38` | transfer | non-ZK | extend_proof@1 | accept | reject | `162b2c44a713c8a57dc2e530ec4fea4fc9b56d4148d507077e94a40778f01027` |
| `nethermind_pr38` | transfer | non-ZK | extend_proof@32 | accept | reject | `a174842df0103c285bea478cbe88f57cbf21fccee4dfe452379ac9c97e8ac20b` |
| `nethermind_pr38` | transfer | ZK | extend_proof@1 | accept | reject | `aadcca826737849744172b133c2ec70c214b4c87e68ec6d2f43a9af8bea6e42d` |
| `nethermind_pr38` | transfer | ZK | extend_proof@32 | accept | reject | `a3d7b71be73f490fbb82b2af4f5a97294d8f38ef5ba7ca650ef0a225b9013681` |
| `nethermind_pr38` | spender_transfer | non-ZK | extend_proof@1 | accept | reject | `0b5dd5946e27055fe0fd8bf60f3a2faf24621b8d88bad599a8467445621204b5` |
| `nethermind_pr38` | spender_transfer | non-ZK | extend_proof@32 | accept | reject | `4b8e5ca61f8bd40fdd544c1985b590668d433025bf3d49c5b4789fb89f26ae3e` |
| `nethermind_pr38` | spender_transfer | ZK | extend_proof@1 | accept | reject | `c479a511b996423372d3c1ee192261b7abc821c44e429521403bd16804844186` |
| `nethermind_pr38` | spender_transfer | ZK | extend_proof@32 | accept | reject | `0574ea6c4e9b057cb3cd9617deaf8fbdc2f1d94a304ead13adfe3e120eabffc2` |
| `nethermind_pr38` | set_spender | non-ZK | extend_proof@1 | accept | reject | `483f6722d9697260ff6109a16752516a01d0122cc67540d37d610cb2ce90aef3` |
| `nethermind_pr38` | set_spender | non-ZK | extend_proof@32 | accept | reject | `2eebb94a3a65bf0b808d3cf1aa8fe5ae3557eded109c200ac2c6ee7e2fc43f51` |
| `nethermind_pr38` | set_spender | ZK | extend_proof@1 | accept | reject | `8978ab538732f08fba6b46f0c98f23a46600649842123f297b307fe6b76b3c4d` |
| `nethermind_pr38` | set_spender | ZK | extend_proof@32 | accept | reject | `02fbacff21a0bdb011de644a1eb132b9ad690d7c5d8d4c20581eafed4fddf76b` |
| `nethermind_pr38` | clawback | non-ZK | extend_proof@1 | accept | reject | `022c7b6ae2a3c038db8e39cb64845a85510a33ab3efcb1469525e77968c106e9` |
| `nethermind_pr38` | clawback | non-ZK | extend_proof@32 | accept | reject | `0431e752e91812466f2f4dad2c0935966100a59b7b5b3e84e70697fe64fdd5a0` |
| `nethermind_pr38` | clawback | ZK | extend_proof@1 | accept | reject | `0160c1d01d92fc5ae22061c94859cb91c5a3c03693e0f98b7e00a9d79478f681` |
| `nethermind_pr38` | clawback | ZK | extend_proof@32 | accept | reject | `8cb10a1a3ad36ca9663597a49a4c51067320fb6f32aef4e38c01d3da8d7c8974` |
| `perch_zk` | register | non-ZK | extend_proof@1 | accept | reject | `af90b5debee75bb01fdf766d449979c2483b2eef2c4f93023c63df66b9a9f33b` |
| `perch_zk` | register | non-ZK | extend_proof@32 | accept | reject | `62723aea2a717a3fa674f8ebaa1826754606d245f309a0f590ecd1b15a6791fa` |
| `perch_zk` | register | ZK | extend_proof@1 | accept | reject | `79c5e6b3bbac925d223ca0c35e41baac79a3bbfbd2b6d463cc49341fed9a8645` |
| `perch_zk` | register | ZK | extend_proof@32 | accept | reject | `63bd183d972642644801a4df1e9dbb041059b3f60e9172511889498c3c14287a` |
| `perch_zk` | withdraw | non-ZK | extend_proof@1 | accept | reject | `4e5ec8c3a60284ed053c5f31c9b4ba17dbb5362e3d2294c589f58509e7430e93` |
| `perch_zk` | withdraw | non-ZK | extend_proof@32 | accept | reject | `ae762c387eaae00daab47f459e6cd86460f41b8cbf3619e14fc1893e3573c6b4` |
| `perch_zk` | withdraw | ZK | extend_proof@1 | accept | reject | `8c77f9f6e93e7ee0b63ac820bf48afc83777772bf7acc98d19fdd08c7f1d4ae8` |
| `perch_zk` | withdraw | ZK | extend_proof@32 | accept | reject | `f6a6f1162265ef8365e420edc10830e34eaa1fc850d90d441da32f777f4acc6e` |
| `perch_zk` | transfer | non-ZK | extend_proof@1 | accept | reject | `162b2c44a713c8a57dc2e530ec4fea4fc9b56d4148d507077e94a40778f01027` |
| `perch_zk` | transfer | non-ZK | extend_proof@32 | accept | reject | `a174842df0103c285bea478cbe88f57cbf21fccee4dfe452379ac9c97e8ac20b` |
| `perch_zk` | transfer | ZK | extend_proof@1 | accept | reject | `aadcca826737849744172b133c2ec70c214b4c87e68ec6d2f43a9af8bea6e42d` |
| `perch_zk` | transfer | ZK | extend_proof@32 | accept | reject | `a3d7b71be73f490fbb82b2af4f5a97294d8f38ef5ba7ca650ef0a225b9013681` |
| `perch_zk` | spender_transfer | non-ZK | extend_proof@1 | accept | reject | `0b5dd5946e27055fe0fd8bf60f3a2faf24621b8d88bad599a8467445621204b5` |
| `perch_zk` | spender_transfer | non-ZK | extend_proof@32 | accept | reject | `4b8e5ca61f8bd40fdd544c1985b590668d433025bf3d49c5b4789fb89f26ae3e` |
| `perch_zk` | spender_transfer | ZK | extend_proof@1 | accept | reject | `c479a511b996423372d3c1ee192261b7abc821c44e429521403bd16804844186` |
| `perch_zk` | spender_transfer | ZK | extend_proof@32 | accept | reject | `0574ea6c4e9b057cb3cd9617deaf8fbdc2f1d94a304ead13adfe3e120eabffc2` |
| `perch_zk` | set_spender | non-ZK | extend_proof@1 | accept | reject | `483f6722d9697260ff6109a16752516a01d0122cc67540d37d610cb2ce90aef3` |
| `perch_zk` | set_spender | non-ZK | extend_proof@32 | accept | reject | `2eebb94a3a65bf0b808d3cf1aa8fe5ae3557eded109c200ac2c6ee7e2fc43f51` |
| `perch_zk` | set_spender | ZK | extend_proof@1 | accept | reject | `8978ab538732f08fba6b46f0c98f23a46600649842123f297b307fe6b76b3c4d` |
| `perch_zk` | set_spender | ZK | extend_proof@32 | accept | reject | `02fbacff21a0bdb011de644a1eb132b9ad690d7c5d8d4c20581eafed4fddf76b` |
| `perch_zk` | clawback | non-ZK | extend_proof@1 | accept | reject | `022c7b6ae2a3c038db8e39cb64845a85510a33ab3efcb1469525e77968c106e9` |
| `perch_zk` | clawback | non-ZK | extend_proof@32 | accept | reject | `0431e752e91812466f2f4dad2c0935966100a59b7b5b3e84e70697fe64fdd5a0` |
| `perch_zk` | clawback | ZK | extend_proof@1 | accept | reject | `0160c1d01d92fc5ae22061c94859cb91c5a3c03693e0f98b7e00a9d79478f681` |
| `perch_zk` | clawback | ZK | extend_proof@32 | accept | reject | `8cb10a1a3ad36ca9663597a49a4c51067320fb6f32aef4e38c01d3da8d7c8974` |

## Violations

None recorded.

## Soroban resource use (positive cases, metered)

| Verifier | Max CPU instructions | % of 400M limit | Max memory bytes | Over limit |
|---|---|---|---|---|
| `nethermind_main` | 83512612 | 20.87 | 3933136 | false |
| `nethermind_pr38` | 120960145 | 30.24 | 5753677 | false |
| `perch_zk` | 116349407 | 29.08 | 5546675 | false |

Per accepted valid proof:

| Verifier | Circuit | Proof | CPU instructions | Memory bytes |
|---|---|---|---|---|
| `nethermind_main` | register | non-ZK | 79561605 | 3747234 |
| `nethermind_pr38` | register | non-ZK | 79059689 | 3783759 |
| `perch_zk` | register | non-ZK | 78803023 | 3793661 |
| `nethermind_pr38` | register | ZK | 116908732 | 5559679 |
| `perch_zk` | register | ZK | 112302365 | 5352933 |
| `nethermind_main` | withdraw | non-ZK | 82490090 | 3876292 |
| `nethermind_pr38` | withdraw | non-ZK | 81896743 | 3912817 |
| `perch_zk` | withdraw | non-ZK | 81643461 | 3922719 |
| `nethermind_pr38` | withdraw | ZK | 119946809 | 5697036 |
| `perch_zk` | withdraw | ZK | 115333455 | 5490034 |
| `nethermind_main` | transfer | non-ZK | 83410326 | 3927568 |
| `nethermind_pr38` | transfer | non-ZK | 82815019 | 3964093 |
| `perch_zk` | transfer | non-ZK | 82564185 | 3973995 |
| `nethermind_pr38` | transfer | ZK | 120857871 | 5748109 |
| `perch_zk` | transfer | ZK | 116246861 | 5541107 |
| `nethermind_main` | spender_transfer | non-ZK | 83375274 | 3926553 |
| `nethermind_pr38` | spender_transfer | non-ZK | 82778637 | 3963078 |
| `perch_zk` | spender_transfer | non-ZK | 82527803 | 3972980 |
| `nethermind_pr38` | spender_transfer | ZK | 120836125 | 5747500 |
| `perch_zk` | spender_transfer | ZK | 116225219 | 5540498 |
| `nethermind_main` | set_spender | non-ZK | 83512612 | 3933136 |
| `nethermind_pr38` | set_spender | non-ZK | 82917189 | 3969661 |
| `perch_zk` | set_spender | non-ZK | 82666627 | 3979563 |
| `nethermind_pr38` | set_spender | ZK | 120960145 | 5753677 |
| `perch_zk` | set_spender | ZK | 116349407 | 5546675 |
| `nethermind_main` | clawback | non-ZK | 80034110 | 3774381 |
| `nethermind_pr38` | clawback | non-ZK | 79529909 | 3810906 |
| `perch_zk` | clawback | non-ZK | 79274499 | 3820808 |
| `nethermind_pr38` | clawback | ZK | 117481196 | 5589668 |
| `perch_zk` | clawback | ZK | 112876293 | 5382922 |

Self-reported figures for comparison only (different circuits and setups, not confirmed by this run): PR #38 body 135.1M CPU / 7.17 MB; Perch `docs/zk/measurements.md` 131.0M CPU / 5.3 MB; Nethermind blog about 80M for the non-ZK verifier.

## Witness-hiding sanity check

Witness-hiding sanity check only: it shows that ZK proofs of one witness differ and non-ZK proofs of one witness do not. It is NOT a proof of zero-knowledge and says nothing about how much a proof leaks.

| Circuit | Proof | Proofs | Distinct | Mean differing words | As expected |
|---|---|---|---|---|---|
| register | non-ZK | 5 | 1 | 0.000 | true |
| register | ZK | 5 | 5 | 0.554 | true |
| withdraw | non-ZK | 5 | 1 | 0.000 | true |
| withdraw | ZK | 5 | 5 | 0.582 | true |
| transfer | non-ZK | 5 | 1 | 0.000 | true |
| transfer | ZK | 5 | 5 | 0.582 | true |
| spender_transfer | non-ZK | 5 | 1 | 0.000 | true |
| spender_transfer | ZK | 5 | 5 | 0.582 | true |
| set_spender | non-ZK | 5 | 1 | 0.000 | true |
| set_spender | ZK | 5 | 5 | 0.582 | true |
| clawback | non-ZK | 5 | 1 | 0.000 | true |
| clawback | ZK | 5 | 5 | 0.554 | true |

## What this report does not show

- It does not show any verifier is sound, complete or zero-knowledge.
- Adoption by OpenZeppelin's registry needs a merged, released and audited Nethermind (or other maintained) crate; this report is input to that review, not a substitute.
- Budget numbers are from the Soroban test host's cost model (each verifier compiled to Wasm and invoked once per case), not a live network.
- Zero accepted negative cases means no violation among the cases run; it does not mean no accepting input exists.
