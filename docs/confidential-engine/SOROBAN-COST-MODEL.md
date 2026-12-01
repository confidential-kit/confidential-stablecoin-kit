# SOROBAN-COST-MODEL: confidential-engine

> **DEMO-ONLY.** Every figure derived here is a **model**, tagged [I]. Nothing has been run on a deployed contract. Earlier agents' Soroban cost estimates in this programme were unmeasured; this document is built so that spikes CE-001 and CE-002 can replace each modelled number with a measured one, and CE-037 can turn the measurements into a regression gate.

Date: 2026-10-31. Tags: [P] primary (read today), [I] inference from [P] inputs, [E] estimate, [U] unverified.

## 1. Inputs that are verified

### 1.1 Cost parameters (mainnet, protocol 29, captured 2026-10-31T15:25Z) [P]

Source: `stellar network settings --rpc-url https://mainnet.sorobanrpc.com --network-passphrase "Public Global Stellar Network ; September 2015"` with stellar-cli 25.2.0 (warned: CLI knows protocol 25, network is 29; entries decoded by position, 86 of them, names from stellar-xdr 28.0.0 `ContractCostType`). Machine-readable copy with provenance: [`data/mainnet-cost-params-2026-10-31.json`](data/mainnet-cost-params-2026-10-31.json). CPU formula: `const + linear * n / 128`; reading checked against `bn254_g1_msm` 324,751 per point and pairing 3,066,194 per pair, the figures the discovery survey derived independently. **[U]**: the unit of `n` for each type (points, bytes, pairs) is taken from the CAP text, not from the host source, until CE-001 confirms.

| Cost type | Index | CPU const | CPU linear | Memory const | Memory linear |
|---|---|---|---|---|---|
| WasmInsnExec | 0 | 4 | 0 | 0 | 0 |
| MemAlloc | 1 | 434 | 16 | 16 | 128 |
| MemCpy | 2 | 42 | 16 | 0 | 0 |
| VisitObject | 5 | 60 | 0 | 0 | 0 |
| ValSer | 6 | 221 | 26 | 242 | 384 |
| ValDeser | 7 | 331 | 4,369 | 0 | 384 |
| ComputeSha256Hash | 8 | 3,636 | 7,013 | 0 | 0 |
| VerifyEd25519Sig | 10 | 377,551 | 4,059 | 0 | 0 |
| VmInstantiation | 11 | 417,482 | 45,712 | 132,773 | 4,903 |
| VmCachedInstantiation | 12 | 41,142 | 634 | 69,472 | 1,217 |
| ComputeKeccak256Hash | 14 | 6,481 | 5,943 | 0 | 0 |
| Bn254EncodeFp | 70 | 344 | 0 | 0 | 0 |
| Bn254DecodeFp | 71 | 476 | 0 | 0 | 0 |
| Bn254G1CheckPointOnCurve | 72 | 904 | 0 | 0 | 0 |
| Bn254G2CheckPointOnCurve | 73 | 2,811 | 0 | 0 | 0 |
| Bn254G2CheckPointInSubgroup | 74 | 1,706,052 | 0 | 0 | 0 |
| Bn254G1ProjectiveToAffine | 75 | 61 | 0 | 0 | 0 |
| Bn254G1Add | 76 | 3,623 | 0 | 0 | 0 |
| Bn254G1Mul | 77 | 1,150,435 | 0 | 0 | 0 |
| Bn254Pairing | 78 | 5,263,916 | 392,472,814 | 1,821 | 6,232,546 |
| Bn254FrFromU256 | 79 | 2,052 | 0 | 0 | 0 |
| Bn254FrToU256 | 80 | 1,133 | 0 | 312 | 0 |
| Bn254FrAddSub | 81 | 74 | 0 | 0 | 0 |
| Bn254FrMul | 82 | 332 | 0 | 0 | 0 |
| Bn254FrPow | 83 | 755 | 68,930 | 0 | 0 |
| Bn254FrInv | 84 | 33,151 | 0 | 0 | 0 |
| Bn254G1Msm | 85 | 1,185,193 | 41,568,084 | 73,061 | 229,779 |
| Bls12381G1Mul | 54 | 2,458,985 | 0 | 0 | 0 |
| Bls12381G1Msm | 55 | 2,347,584 | 94,135,478 | 109,494 | 266,603 |
| Bls12381Pairing | 63 | 10,558,948 | 632,860,943 | 2,204 | 9,340,474 |

### 1.2 Limits (same capture) [P]

| Limit | Value |
|---|---|
| tx CPU / ledger CPU | 400,000,000 / 580,000,000 |
| tx memory | 41,943,040 B |
| tx disk read entries / bytes | 200 / 200,000 |
| tx write entries / bytes | 200 / 132,096 |
| tx footprint entries | 400 |
| tx size | 132,096 B |
| events per tx | 16,384 B |
| Wasm size | 131,072 B |
| ledger entry / key size | 65,536 B / 250 B |
| ledger tx count / parallel clusters | 2,000 / 3 (`contract_parallel_compute_v0.ledger_max_dependent_tx_clusters`) |
| `fee_rate_per_instructions_increment` | 3 (unit [U]; believed stroops per 10,000 instructions) |

### 1.3 Host-function facts that affect cost [P: soroban-env-host 29.0.2 source]

* `bn254_g1_add`, `bn254_g1_mul`: points decoded with an on-curve check; scalar converted with `Bn254FrFromU256` (reduced mod `r`, not rejected).
* `bn254_g1_msm`: all points decoded and validated (`CheckOnCurveAndInSubgroup`), scalars converted, result encoded. Errors on empty or unequal vectors. Whether `Bn254DecodeFp` and `FrFromU256` are charged per point on top of the MSM linear term is **[U]**; the model assumes the linear term covers them (the optimistic reading). CE-001 decides.
* Fr operations each cost `FrFromU256` for every operand plus the operation plus `FrToU256` for the result: about 5.6K CPU per `fr_mul` end to end, not 332. A scalar-heavy verifier pays this per operation.
* Poseidon permutation cost is composed of Fr operations (CAP-75 section "Cost Metering"); not used here.

### 1.4 What is not known

* Real per-point MSM cost on a contract, including memory (CE-001/CE-002).
* Guest (Wasm) cost of everything around the host calls: XDR decode of payloads, storage reads/writes, event emission, arithmetic in Rust. Soroban charges 4 CPU per Wasm instruction; the amount of Wasm executed is unknown until a contract exists.
* **Wasm instantiation.** `VmInstantiation` is 417,482 + 45,712 per 128 units of input; if the unit is bytes, a 100 KB module costs about 36M CPU uncached and `VmCachedInstantiation` about 0.5M [I, unit [U]]. Whether a call hits the module cache is [U] (CE-002 measures). Keep the contract small; the Wasm size limit is 131,072 B.
* The cost parameters are validator votes and can change; protocol 30 votes 2026-11-03/23 and Project Thruput is in preview [P: `docs/ROADMAP.md`, `notes/privacy_tooling_ahead_of_mainnet.md`].
* Testnet's parameters may differ from mainnet's.

## 2. Formulas

Notation: `L = 4` limbs; `k` = sigma equations per limb (5 without auditor, 7 with); `q = L*k` equations; `b` = distinct base points (5 or 6: `G, H, P_s, P_r, P_I [, P_A]`); the batched verification MSM has `m = b + 2q` points (bases, statement points `Y_j`, proof commitments `A_j`).

| Quantity | Formula |
|---|---|
| `msm(m)` | `1,185,193 + 324,751*m` CPU (+ 2 encodes + 1 projective-to-affine, about 750) |
| `g1_mul` | `1,150,435 + 2*476 + 904 + 2,052 + 61 + 2*344` about 1,155,092 |
| `g1_add` | about 8,084 (4 decodes, 2 on-curve checks, add, convert, 2 encodes) |
| `fr_mul` end to end | `2*2,052 + 332 + 1,133` about 5,569 |
| `sha256(n bytes)` | `3,636 + 54.8*n` |
| `ed25519_auth` | about 378,566 (32-byte payload hash; smart-account issuers cost more, `__check_auth` plus its signature checks) |
| sigma points `m` | `b + 2*L*k`: **62** with auditor, **45** without |
| Sigma MSM CPU | `msm(62)` = 21.3M ; `msm(45)` = 15.8M |
| Transfer = sigma MSM + transcript SHA-256 (about 4.1 KB) + batching/challenge Fr ops (`q+6` end-to-end fr_mul) + sender balance update (2 x `msm(5)`) + receiver pending update (8 x `g1_add`) + 2 x `ed25519_auth` + log chain SHA-256 | see 3 |
| Stage-2 aggregated IPA verification | one MSM of `2n + 2*log2(n) + 7` points for `n` total bits; `n = 64`: 147 points; `n = 128`: 277 points |
| Memory of an MSM | `73,061 + 229,779/128 = 1,795` B per point plus constant; 62 points about 0.18 MB; 277 points about 0.57 MB (far under 40 MiB) |

## 3. Modelled results [I]

Produced by `python3 -I scripts/cost_model.py` from the data file above (re-run after any parameter refresh):

| Operation | CPU (M) | % of 400M tx | Naive tx per 580M ledger |
|---|---|---|---|
| `confidential_transfer`, stage 1, no auditor | 22.6 | 5.7% | 25 |
| `confidential_transfer`, stage 1, with auditor | 28.2 | 7.1% | 20 |
| `unwrap` (1 `g1_mul` + 1 `g1_add` + two auths) | 1.9 | 0.5% | 302 |
| `merge` (public part + 2 x `msm(5)` + auth) | 7.2 | 1.8% | 81 |
| `register_key` (Schnorr PoK as one `msm(3)`, SHA-256, auth) | 2.6 | 0.6% | 226 |
| `wrap` (no EC ops; excludes the underlying token transfer) | about 0 | 0% | n/a |
| Stage 2 range MSM, 64-bit balance only (147 points) | 48.9 | 12.2% | 11 |
| Stage 2 range MSM, 128-bit aggregate (277 points) | 91.1 | 22.8% | 6 |
| Stage 2 transfer = stage-1 transfer + 128-bit range MSM | about 115 to 120 | about 29% | about 4 to 5 |

Breakdown of the with-auditor transfer: sigma MSM 21.3M, sender balance update 5.6M, transcript hashing 0.28M, batching Fr ops 0.19M, two auths 0.76M, receiver update 0.06M, log chain 0.01M. **Excluded and unknown:** Wasm execution, VM instantiation, storage, XDR decoding, events, the underlying-token call (wrap/unwrap), smart-account auth. Applying a 2x allowance for the unknowns gives roughly 45 to 60M for a stage-1 transfer; the CE-002 gate in CRYPTO-SPEC.md section 11 is 60M.

"Tx per ledger" ignores every other transaction on the network and is only a way to see that 85 to 120M designs (UltraHonk, aggregated range proofs) compete for ledger budget far more than 25M designs do (the throughput caution in `notes/privacy_cross_chain_survey.md` section 3.2).

## 4. Fees (rough) [U]

If `fee_rate_per_instructions_increment = 3` means 3 stroops per 10,000 instructions, 28M instructions is about 8,400 stroops, under 0.001 XLM, before read/write/size/event/rent fees (`fee_write_ledger_entry` 1250, `fee_disk_read_ledger_entry` 781, `fee_tx_size1_kb` 203, `fee_contract_events1_kb` 2500, `rent_fee1_kb_*` in the capture). Compute the full resource fee from a simulation, not from this table. XLS-96 charges a flat 10x base fee for confidential transactions [P]; Soroban charges by resource, so no such multiplier is needed.

## 5. Spike plan and the fill-in table

CE-001 (local host): run `cargo run --manifest-path crates/sik-ce-bench/Cargo.toml --bin ce-bench`, record per row. CE-002 (testnet, Wasm): deploy a throwaway bench contract, call each primitive and a mock verifier of the exact MSM size, read resource usage from simulation; also record Wasm instantiation with and without the module cache effect, event bytes, and write bytes. Do **not** put real value or reusable keys on testnet (G-SECRETS).

Record in this table (commit it; CE-037 reads it as the baseline):

| Operation | Model [I] | Local host [V-local] | Testnet Wasm [P after CE-002] | Date | Commit | Notes |
|---|---|---|---|---|---|---|
| `g1_add` | 8,084 | | | | | |
| `g1_mul` | 1,155,092 | | | | | |
| `msm(1)` | 1,510,693 | | | | | |
| `msm(8)` | | | | | | |
| `msm(45)` | 15,799,722 | | | | | |
| `msm(62)` | 21,320,483 | | | | | |
| `msm(147)` | | | | | | |
| `msm(277)` | 90,817,123 | | | | | |
| `fr_mul` (end to end) | 5,569 | | | | | |
| `sha256(4 KiB)` | 228,052 | | | | | |
| Full stage-1 transfer (with auditor) | 28.2M + unknowns | | | | | gate: < 60M |
| Full stage-1 transfer (no auditor) | 22.6M + unknowns | | | | | |
| `merge` | 7.2M + unknowns | | | | | |
| `unwrap` | 1.9M + unknowns | | | | | |
| Wasm instantiation, 60-100 KB module | 0.5M to 36M [U] | | | | | |
| Memory of `msm(62)` | 0.18 MB | | | | | |

Decision rules (also in CRYPTO-SPEC.md section 11):

* If measured `msm(62)` is more than 1.5x the model: revisit equation count (merge the issuer and auditor equation groups, reduce limbs) before CE-018.
* If a whole transfer exceeds 60M on testnet: stop and redesign (fewer limbs, drop the auditor channel by default, or move sigma verification partly off-chain with the issuer re-verifying, which the issuer does anyway).
* If `VmInstantiation` dominates: split rarely used entry points (clawback, stage-2 verifier) into separate contracts; the range verifier is already a separate address.

## 6. Limits that bind design, summarised

* **Event bytes:** a transfer event is about 1.9 KB; the 16,384 B cap allows batching about 8 transfers' events per transaction, but we do not batch.
* **Write bytes (132,096) and entries (200):** a transfer writes two account entries (about 800 B each) plus instance storage: far below.
* **Ledger CPU (580M):** the binding constraint for throughput. A confidential token competes with all Soroban traffic.
* **Wasm size (131,072 B):** the sigma verifier plus codecs must fit with room; track in CE-003/CE-021.
* **Entry size (65,536 B) and key size (250 B):** not binding.
