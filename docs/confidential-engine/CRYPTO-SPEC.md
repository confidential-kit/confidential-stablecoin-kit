# CRYPTO-SPEC: confidential-engine

> **DEMO-ONLY. Nothing here is audited. Nothing here is zero-knowledge in the sense of gate G-ZK. Stage 1 amounts are visible to the issuer.** All cryptography described is a design for review (gate G-CRYPTO). No claim in this repo may say balances are "private", "hidden" or "zero-knowledge" without the qualifier "encrypted from the public; visible to the issuer; not zero-knowledge" until gates G-ZK and G-CRYPTO open.

Date: 2026-10-31. Fact tags: [P] primary source read by me on the date with URL or path, [S] secondary, [V] vendor, [I] inference, [E] estimate, [U] unverified. Every number marked [P] was re-read today; every number marked [I] is computed from [P] numbers and has not been run on a contract.

## 0. How to read this document

1. Section 1: what the system must do and the staging.
2. Section 2: what Soroban can actually do today, from primary sources (host functions, costs, limits), including quirks that change the design.
3. Section 3: the decision table for options (a) to (e), then the recommendation.
4. Sections 4 to 6: the recommended stage-1 construction (parameters, ciphertext layout, proofs).
5. Sections 7 to 9: transcript rules, replay/nonces/keys, and the issuer attestation.
6. Section 10: stage 2 and what blocks it.
7. Section 11: the spike list. Where the evidence does not support a choice, the choice is a spike, not a guess.

## 1. Requirements and staging

| Id | Requirement | Stage 1 | Stage 2 |
|---|---|---|---|
| R1 | Amounts and balances are not readable by a public observer | encrypted (exponent ElGamal / Pedersen); **not hidden from the issuer** | same |
| R2 | The receiver, the issuer, and (optionally) an auditor can each decrypt the amount of a transfer, and **everyone can verify that all copies encrypt the same amount** | sigma proofs, checked on-chain | same |
| R3 | A transfer cannot create value: amounts are non-negative and bounded, the sender can afford it | **issuer attestation** (the issuer decrypts and co-signs) | range proofs (transparent setup, no circuit, no ceremony) replace the co-signature |
| R4 | Public pool backing bounds the damage of any bug in R3 | public counter `total_wrapped`, wrap/unwrap amounts public | same |
| R5 | Auditor visibility is key-scoped, rotatable, forward-only, and custody can be threshold (never held by this repo's runtime) (contract-wide auditor key, not built; for the payer-chosen auditor of interface version 2 see SPEC.md 14) | yes ([DISCLOSURE.md](DISCLOSURE.md)) | same |
| R6 | State, events and ciphertext layout do not change between stages | yes by design | yes |
| R7 | Nothing hand-writes elliptic-curve arithmetic that holds value | skeleton has none; real code uses host functions on-chain and an audited-or-reviewed library off-chain (CE-004) | same |

Staging contract: stage 2 must be a pure addition of two proof statements (ciphertext/commitment equality for the new balance, and range proofs) plus a mode flag. The ciphertexts that exist at the end of stage 1 must remain valid inputs at stage 2 with no migration transaction. If a design choice would break this, it is rejected here.

## 2. What Soroban can do today (primary sources)

Read 2026-10-31. Protocol on mainnet: 29 [P: `getVersionInfo`, per `notes/zk_verifier_deep_dive.md`]. Protocol 30 votes 2026-11-03 (testnet) and 2026-11-23 (mainnet) [P: `docs/ROADMAP.md`]; it has no privacy content [N]. Re-run all measurements after it.

### 2.1 Host functions

| Capability | Function | CAP | Protocol | Notes (all [P] unless marked) |
|---|---|---|---|---|
| BN254 G1 add | `bn254_g1_add` | 74 (Final) | 25 | Inputs checked on curve (host: `CheckOnCurve`, no subgroup check needed: G1 has cofactor 1 [I]). Encoding `be(X) \|\| be(Y)`, 64 B, high two bits of byte 0 must be 0, infinity is `(0,0)` |
| BN254 G1 scalar mul | `bn254_g1_mul` | 74 | 25 | Scalar is a `U256`; **the host reduces it mod r silently** (`Fr::from_le_bytes_mod_order`, soroban-env-host 29.0.2 `crypto/metered_scalar.rs`). A contract that wants unique encodings must reject `>= r` itself |
| BN254 multi-pairing check | `bn254_multi_pairing_check` | 74 | 25 | G2 inputs get on-curve and subgroup checks. Not needed by the recommended design |
| BN254 G1 MSM | `bn254_g1_msm` | 80 (Final) | **26** | Errors on empty or unequal-length vectors; points validated on curve. Added in soroban-sdk **26.0.0** (`Bn254::g1_msm`); **absent in soroban-sdk 25.3.2** (read both sources) |
| BN254 Fr add/sub/mul/pow/inv | `bn254_fr_*` | 80 | **26** | `U256` in and out. `fr_inv(0)` errors. Same SDK note |
| BN254 G1 on-curve | `bn254_g1_is_on_curve` | 80 | 26 | |
| BLS12-381 G1/G2 add/mul/msm, pairing, `map_fp_to_g1`, `hash_to_g1`, `hash_to_g2`, Fr ops, on-curve | | 59 (Final), 80 | 22 / 26 | A hash-to-curve exists only for BLS12-381. **There is no BN254 hash-to-curve host function** (grep of CAP-74/75/80 and soroban-sdk 29.0.1 `crypto/bn254.rs`); generators on BN254 must be derived off-chain and stored (see 4.2) |
| Poseidon / Poseidon2 permutation | `poseidon_permutation`, `poseidon2_permutation` | 75 (Final) | 25 | Fields `BLS12_381` and `BN254`; only the permutation, no sponge; in soroban-sdk it is behind the `hazmat-crypto` feature and the docs point to `rs-soroban-poseidon`. Not used by the recommended design (SHA-256 is cheaper to reason about and review) |
| SHA-256, Keccak-256 | `compute_hash_sha256`, `compute_hash_keccak256` | core | (earlier protocols) | Used for transcripts and context hashes. Cost types `ComputeSha256Hash` and `ComputeKeccak256Hash` read from mainnet settings |
| ed25519 verify, secp256k1 recover, secp256r1 verify | | core, CAP-51 (Final, protocol 21) | | Signatures only; **no Curve25519 or Ristretto group operations**, no Grumpkin, no BN254 G2 arithmetic beyond pairing input, no inner-product-argument primitive [P: `notes/privacy_cross_chain_survey.md` section 3.1, searched stellar-protocol `core/`] |

Sources: https://github.com/stellar/stellar-protocol/blob/master/core/cap-0074.md, `cap-0075.md`, `cap-0080.md`, `cap-0059.md` (status and protocol fields read 2026-10-31); soroban-sdk 25.3.2, 26.0.0 and 29.0.1 `src/crypto/bn254.rs` and `src/crypto.rs`; soroban-env-host 29.0.2 `src/host.rs`, `src/crypto/bn254.rs`, `src/crypto/metered_scalar.rs` (crates.io sources in the local cargo registry).

Consequences that shape the design:

* **S1.** Everything must live in BN254 G1 plus Fr. G1 has prime order r and cofactor 1, so "valid point" means "on curve" and nothing more.
* **S2.** Points are 64 bytes and there is no compressed form accepted by the host. Ciphertexts are big (section 5.4); the per-tx event limit (16,384 B) and entry limit (65,536 B) matter.
* **S3.** Scalar canonicality is the contract's job (S-rule E2 below), because the host reduces instead of rejecting.
* **S4.** Generators must be nothing-up-my-sleeve points derived off-chain, with the derivation reproduced independently (CE-005).
* **S5.** The MSM host function is what makes verifying many sigma equations or a Bulletproof-style inner-product argument affordable, and it needs soroban-sdk >= 26. CONVENTIONS pins "the SDK the CLI 25.2.0 template uses" (25.x). The two collide; CE-003 resolves it. The bench crate cannot share a lockfile with SDK 25 (verified: `soroban-wasmi` links conflict between soroban-env-host 25.0.1 and 29.0.1), so it is a separate workspace.

### 2.2 Cost parameters (mainnet, 2026-10-31)

Obtained with `stellar network settings --rpc-url https://mainnet.sorobanrpc.com ...` (stellar-cli 25.2.0). The CLI warned it understands protocol 25 while the network runs 29; the 86 cost entries were mapped by index to `ContractCostType` using stellar-xdr 28.0.0 (indexes 70 to 85 are the BN254 types, matching the CAP-74/75/80 enum values). Saved with provenance at [`data/mainnet-cost-params-2026-10-31.json`](data/mainnet-cost-params-2026-10-31.json). Cost model: `const + linear * n / 128` (the `/128` reading reproduces the 324,750 per MSM point and 3,066,194 per pairing pair quoted in the discovery notes; the unit of `n` per cost type is [U] until CE-001).

| Primitive | CPU const | CPU linear (per 128 of n) | Effective per unit |
|---|---|---|---|
| Wasm instruction | 4 | 0 | 4 per instruction |
| BN254 G1 add | 3,623 | | |
| BN254 G1 scalar mul | 1,150,435 | | |
| BN254 G1 MSM | 1,185,193 | 41,568,084 | about 324,751 per point |
| BN254 pairing | 5,263,916 | 392,472,814 | about 3,066,194 per pair |
| BN254 Fr from U256 / to U256 | 2,052 / 1,133 | | |
| BN254 Fr add-sub / mul / inv | 74 / 332 / 33,151 | | |
| BN254 decode Fp / encode Fp / G1 on-curve | 476 / 344 / 904 | | |
| SHA-256 | 3,636 | 7,013 | about 54.8 per byte |
| Keccak-256 | 6,481 | 5,943 | about 46.4 per byte |
| ed25519 verify | 377,551 | 4,059 | about 31.7 per byte |
| BLS12-381 G1 mul / MSM | 2,458,985 / 2,347,584 | 0 / 94,135,478 | about 735,433 per MSM point |

### 2.3 Limits (mainnet, 2026-10-31) [P]

| Limit | Value |
|---|---|
| CPU instructions per transaction / per ledger | 400,000,000 / 580,000,000 |
| Memory per transaction | 41,943,040 B (40 MiB) |
| Disk read entries / bytes per tx | 200 / 200,000 |
| Write entries / bytes per tx | 200 / 132,096 |
| Footprint entries per tx | 400 |
| Transaction size | 132,096 B |
| Contract events size per tx | 16,384 B |
| Contract Wasm size | 131,072 B |
| Ledger entry (contract data) size / key size | 65,536 B / 250 B |
| Ledger close target | 5,000 ms |

The earlier survey's "400M instructions, 40 MiB" is confirmed. Its Bulletproof estimates (about 49M for a 64-bit proof and about 91M for a 128-bit aggregate) reproduce from the table above but are **models, not measurements** [I]; see section 11 (CE-001, CE-002, CE-010).

## 3. Options and decision

### 3.1 Evaluation

Criteria: C1 hides amounts from a public observer; C2 receivers can recover amounts without the sender's help; C3 consistency of all ciphertext copies is publicly verifiable (no trusted party); C4 non-negativity and solvency can be enforced cryptographically (stage 2); C5 maps onto the Soroban host functions that exist; C6 no trusted setup or circuit; C7 how much new cryptographic code must be written and reviewed (G-CRYPTO exposure); C8 friendly to threshold auditor custody; C9 survives the stage 1 to stage 2 transition without a state migration.

| Option | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| **(a)** Additive-homomorphic ElGamal on BN254 G1 + sigma proofs + issuer-co-signed range/policy attestation | yes | yes: decrypt limb in exponent with small BSGS | **yes**: every copy, including the receiver's, is provably the same plaintext (pure sigma statements) | stage 1 no (issuer); stage 2 yes (Bulletproofs-style) | MSM + Fr + SHA-256 only | yes | medium: sigma verifier (small), transcript, codecs | good if oversight channels are plain ElGamal (linear decryption) | **yes** if the commitment part is a Pedersen commitment shared by all copies (twisted variant) | **Recommended, in its twisted-ElGamal form** |
| **(b)** Pedersen commitments + issuer-signed openings | yes | only via a hybrid encryption of the opening whose correctness is **not** sigma-provable; the receiver may be fed a bad opening | **no**: only the issuer can check what it can read; the receiver's copy is unverifiable on-chain | stage 2 yes (commitment is already Pedersen) | fine | yes | low crypto, high protocol trust | poor | yes | Rejected: griefing and stuck-funds failure (a sender commits to v and encrypts v' to the receiver, and nobody but the receiver can tell). OZ avoids this with a circuit; we have none |
| **(c)** Hash commit/reveal | commitments hide | by off-chain reveal | no homomorphism: the contract cannot update balances; every balance is an issuer assertion | no | trivial | yes | lowest | n/a | no | Rejected: it is a private issuer ledger with hash anchors (Tempo Zones / survey R5 shape), not a confidential token. Kept as a *fallback label* in the threat model |
| **(d)** Reuse OZ's Pedersen/Grumpkin + Noir/UltraHonk | commitments hide; **but non-ZK proofs currently leak** (audit finding CR-03: spending-key recovery after about 700 proofs [P: OZ audit PDF via `notes/zk_verifier_deep_dive.md`]) | yes (ECDH masks) | via circuits | yes (circuits) | UltraHonk verify about 80M CPU non-ZK, 135M ZK-flavour (stale base) [P: Nethermind blog, PR #38] | uses Aztec Ignition SRS | none new, but depends on Nethermind and OZ | OZ auditor registry, single key | n/a | **Not duplicated.** It is a different product: circuits, verifier dependency, G-ZK closed. We interoperate at the level of interface shape only (SPEC.md section 10) |
| **(e)** Stage 2: Bulletproofs-style inner-product range proofs on BN254 G1 | n/a (range only) | n/a | n/a | **yes**, transparent setup | one MSM of about 2n + 2 log2 n + c points: 147 pts for 64 bits, 277 for a 128-bit aggregate; modelled 49M / 91M CPU [I] | yes | **high**: a new verifier and prover; Solana's transcript bug is the documented failure class. No Rust BN254 implementation found (dalek `bulletproofs` 5.0.0 is Ristretto-only; `ark-bulletproofs` 4.1.1 last updated 2023-05-12 [S: crates.io]). **A Go one exists**: `nixprotocol/bulletproofs-bn254` (Apache-2.0, created 2026-03-30, pushed 2026-08-12, 0 stars, on gnark-crypto, aggregate proofs) with `nixprotocol/elgamal-bn254` and a Cosmos SDK module, i.e. this same primitive family on the same curve [P: READMEs read 2026-10-31; audit status [U]]. It is a design reference and a candidate independent implementation, not a Soroban verifier (different transcript, compressed encodings, Go) | n/a | yes | Go/no-go gated by [AUDIT-PLAN.md](AUDIT-PLAN.md); spike CE-010 first |

Not evaluated in depth (outside the brief): Groth16 circuits with a ceremony (per-circuit toxic waste, survey R3); FHE and TEE designs (cannot run on Soroban, survey 3.2); the Avalanche eERC circuits (licence restricts use to Avalanche, survey 2.4).

### 3.2 Recommendation (ONE stage-1 design)

**Twisted ElGamal on BN254 G1 for holder and receiver, plain exponent ElGamal for the issuer and auditor channels, AND-composed sigma proofs of ciphertext validity and cross-channel plaintext equality verified on-chain with one MSM, and a mandatory issuer co-signature (Soroban `require_auth_for_args` on a context hash) that attests range, balance sufficiency and policy.**

Why this and not the neighbours:

1. **Publicly verifiable consistency is the property that rules out (b) and (c).** Exponent ElGamal makes "ciphertext under key P encrypts the same v as commitment C" a Schnorr-type statement, so the contract, not a trusted party, checks that the receiver, issuer and auditor all got the same amount.
2. **The shared Pedersen commitment is what makes stage 2 additive.** In twisted ElGamal the commitment `C = v*G + r*H` is independent of the recipient key; only the handle `D = r*P` depends on it (Solana Token-2022 and Aptos use this family [P: solana-program.com confidential-balances docs, AIP-143; via survey]). A range proof attaches to `C` once, for all recipients. With plain ElGamal per recipient there would be one commitment-equivalent per key and no single object to range-prove.
3. **Plain ElGamal for oversight channels is chosen for threshold custody, not for elegance.** Twisted decryption is `C - s*D` with `P = s^{-1}*H`, which is *not linear in the secret*; sharing it t-of-n needs an MPC inversion ceremony (the DKG must output shares of `s` while the public key is `s^{-1}H`). Plain ElGamal decrypts with `E2 - x*E1`, linear in `x`, so Shamir shares plus Chaum-Pedersen partial-decryption proofs suffice ([DISCLOSURE.md](DISCLOSURE.md)). The price is one extra point pair per limb per oversight channel (section 5.4) and one more equation group in the sigma proof. This split is a judgement call and is spike CE-008 with a decision rule.
4. **The issuer co-signature is the only trusted step, and it is small and explicit.** It attests what cannot be proven without range proofs. Everything else (consistency, key knowledge, encodings) is checked by the contract. A bug in the sigma verifier cannot, by itself, create value in stage 1 because the issuer will not attest an unaffordable transfer; it can corrupt what receivers or the auditor decrypt. A bug in the issuer's judgement or a compromised issuer key *can* create value up to the public pool backing (section 9, and the caps in SPEC.md section 6).
5. **No new circuit language, no ceremony, no verifier dependency on Nethermind or OZ.** Host functions only. This is also why stage 1 can be built while G-ZK is closed: it makes no zero-knowledge validity claim.
6. **Issuer co-signature through Soroban's native authorisation, not a hand-rolled signature check.** `issuer.require_auth_for_args([context_hash])` gives nonce-based replay protection, signature expiry and support for multisig or smart-account issuers for free, and removes a class of "custom signature verification" bugs. Verified API: `Address::require_auth_for_args(Vec<Val>)` exists in soroban-sdk 25.3.2 `src/address.rs`. Whether the issuer's pre-signed auth entry composes cleanly with a user-built transaction is spike CE-007.

## 4. Parameters

### 4.1 Groups and fields

* Group: BN254 G1, `y^2 = x^3 + 3` over `Fp`, prime order `r`, cofactor 1. Standard generator `G = (1, 2)` [P: CAP-74/EIP-196 parameters; (1,2) satisfies the curve equation, checked].
* `p = 0x30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd47` [P: CAP-74]. `r = 0x30644e72e131a029b85045b68181585d2833e84879b9709143e1f593f0000001` (21888242871839275222246405745257275088548364400416034343698204186575808495617).
* Security level: about 100 bits for discrete log on BN254 [P: stated in OZ's `packages/confidential/README.md` v0.8.0]. Not post-quantum. Ciphertexts are public forever, so a future break decrypts history (THREAT-MODEL.md section 5).
* Encodings: scalar 32 B big-endian `< r`; point 64 B `be(X)||be(Y)`, `X,Y < p`, high two bits of byte 0 clear, infinity `(0,0)`. Implemented and tested in `sik-ce-crypto::encoding` (syntax only; on-curve is the host's job).

### 4.2 Pedersen generator H (candidate)

`H` must have unknown discrete log relative to `G`. Candidate procedure and value, produced by [`tools/derive_generator_h.py`](tools/derive_generator_h.py) (try-and-increment on SHA-256 of `"SIK-CE/v1/gen/H" || 0x00 || ctr_be32`, even `y`):

```
counter = 1
H = 1253fbddf906c1ee63ffcf54b46353e3b85062fc527f69e98aa4150099ea4f34
    256581698537b0e404c6b66d3b52e1ce40ccd5840d8637abfc91d6d90d213bd4
```

Status: **candidate, unused**. CE-005 must reproduce it in a second language, confirm it with `bn254_g1_is_on_curve` on the host, and either ratify it or replace the procedure (for example with a hash-to-curve standard). Until then no code may rely on it.

### 4.3 Amount layout

* Amounts are `u64` (`< 2^64`), carried as `L = 4` little-endian limbs of `b = 16` bits. Public pool total is capped below `2^64`, so no honest balance exceeds 64 bits.
* Why limbs: holders and the issuer must recover amounts from exponent ciphertexts by baby-step giant-step (BSGS). A 16-bit limb needs a table of `2^8` to `2^16` entries; a 64-bit value is infeasible. Solana uses 16 + 32 bit pieces and caps pending credits; Aptos uses 16-bit chunks and an explicit `normalize` [P: via survey]. We copy the 16-bit limb size; the count and the carry/normalisation policy are **spike CE-006** (see 5.3), not a settled choice.
* A *transfer* carries four independent limb ciphertexts. An *available* balance is **one** twisted ciphertext of the whole 64-bit value (never DL-decrypted; the holder reads it through a hint, or the issuer tells it). A *pending* balance accumulates the four transfer limbs separately, up to `MAX_PENDING_CREDITS` credits, so each pending limb stays `<= MAX_PENDING_CREDITS * (2^16 - 1)` and stays decryptable by BSGS. Default `MAX_PENDING_CREDITS = 255` [E]; with it a pending limb is below `2^24` and BSGS needs about `2^12` baby steps and `2^12` giant steps [I]. `merge` folds `sum_i 2^(16 i) * pending_limb_i` into available with no proof (two MSMs of five points, section 5 and the cost model).

## 5. Ciphertext layout

### 5.1 Notation

Public keys: holder `P = s^{-1} H` (secret `s`), issuer `P_I = x_I G`, auditor `P_A = x_A G`. Per limb `i in 0..4` of a transfer of `v = sum v_i 2^(16 i)`:

```
Twisted channel (sender, receiver)        Oversight channels (plain exponent ElGamal)
C_i   = v_i*G + r_i*H     (shared)        issuer:  E1_I,i = rho_i*G ; E2_I,i = v_i*G + rho_i*P_I
Ds_i  = r_i*P_sender                      auditor: E1_A,i = sig_i*G ; E2_A,i = v_i*G + sig_i*P_A   (if active)
Dr_i  = r_i*P_receiver
```

Randomness `r_i, rho_i, sig_i` is independent per limb and per channel. Reusing one `rho` across limbs would leak limb differences (`E2_i - E2_j = (v_i - v_j) G`); this is why each oversight limb carries its own `E1`.

### 5.2 Why this shape (and what each reference chain does)

| Choice | Reference | Why here |
|---|---|---|
| Parallel ciphertexts per party in each transfer | XLS-96: holder, issuer and optional auditor encryptions tied by one compact sigma proof [P: XLS-0096 section 5.3, 14.2] | A single proof binds every reader to one hidden value, so a sender cannot show different amounts to different readers |
| Shared commitment, per-party handle | Solana Token-2022 (decrypt handles), Aptos twisted ElGamal [P docs via survey] | One object to range-prove in stage 2 |
| Separate pending/available | Solana, XRPL (`CB_IN`/`CB_S`), OZ (receiving/spendable) [P] | Incoming credits must not invalidate a sender's in-flight proof |
| Version counter bound into proofs | XLS-96 `ConfidentialBalanceVersion` [P section 7.1] | Stale/replayed proofs fail |
| Public amount on wrap/unwrap | XLS-96 convert/convert-back, OZ deposit/withdraw [P] | Keeps public pool counters checkable (R4); amounts crossing the boundary are public by design |
| Auditor channel optional, forward-only, rotatable (contract-wide auditor key, not built; for the payer-chosen auditor of interface version 2 see SPEC.md 14) | Solana (updatable auditor), Aptos AIP-143 (post-assignment only), OZ (versioned registry optional) [P] | Matches the oversight model institutions can accept; threshold custody in DISCLOSURE.md |
| No on-chain issuer/auditor *balance mirror* in v0 | XLS-96 stores them; XLS-99 needs epochs to rotate them [P] | Mirrors make key rotation a state migration. v0 relies on per-transfer ciphertexts plus an event hash chain; a mirror is a later option (CE-011) |

### 5.3 State layout (summary; normative table in SPEC.md section 4)

Per account: `key P` (64 B), `available` (C||D, 128 B), `pending` (4 x C||D, 512 B), `pending_public` (u64 plaintext sum of public wrap credits since last merge), `pending_credits` (u32), `version` (u32), `balance_hint` (36 B AEAD, convenience), `frozen`. About 800 B per account; fits the 65,536 B entry limit by two orders of magnitude.

Open design points (each is a spike, none is decided):

* Limb count and width, carry/normalisation when pending limbs exceed 16 bits at merge, and the maximum pending credits (CE-006).
* Whether to keep a holder-readable *balance hint* (AEAD under a key derived from `s`) or require replay; the hint is unverified, so a wrong hint can only hurt its owner, but a malicious operator can overwrite it (CE-006, CE-009).
* **Chosen-randomness / cancellation leak.** A sender chooses the randomness of the ciphertext it adds to a receiver's pending balance and knows it. XLS-96 §16 mitigates ciphertext cancellation by re-randomising receiver credits [P]. On Soroban there is no secure on-chain randomness (the host PRNG is seeded with public, validator-influenced data and "should never be used to generate secrets" [P: soroban-sdk 25.3.2 `src/prng.rs` module docs]). A sender can send a zero-amount credit with randomness chosen to cancel its own previous credit, and observe whether the receiver's pending commitment becomes the identity, learning a bit about other credits. Candidate mitigations: reject identity results (reveals via failure), receiver-side re-randomisation at `merge` (client supplies a fresh encryption of zero with a proof), or accept and document. Decision: CE-008 (or a dedicated ticket under it).

### 5.4 Sizes (wire)

| Object | Bytes |
|---|---|
| Point / scalar | 64 / 32 |
| Twisted ciphertext `C \|\| D` | 128 |
| Oversight ciphertext `E1 \|\| E2` | 128 |
| Transfer ciphertext bundle, no auditor: 4 x (C + Ds + Dr + issuer pair) = 4 x 320 | **1,280** |
| Transfer ciphertext bundle with auditor: + 4 x 128 | **1,792** |
| Stage-1 sigma proof (commitments `A_j` + responses), 28 equations + 16 scalars (no auditor: 20 eq + 12 scalars) | about 2,304 B (1,664 B) [I, provisional] |
| Event for one transfer | about 1.9 KB to 4.2 KB with proof, far below the 16,384 B per-tx event cap [I] |

The event carries the ciphertext bundle but not the proof (the proof is in the transaction). Stage 2 adds one aggregated range proof (about 1 to 1.5 KB for 128 bits, scheme-dependent) [E].

## 6. Stage-1 sigma proofs

### 6.1 Statement

Per transfer, public: context hash `h`, `G, H`, `P_s, P_r, P_I` (and `P_A` if active), and the bundle of section 5.1. Witness per limb: `(v_i, r_i, rho_i, sig_i)`. The AND-composition (seven equation shapes, five without an auditor):

```
C_i   = v_i G + r_i H            E1_I,i = rho_i G
Ds_i  = r_i P_s                  E2_I,i = v_i G + rho_i P_I
Dr_i  = r_i P_r                  E1_A,i = sig_i G ;  E2_A,i = v_i G + sig_i P_A
```

A transfer proof does **not** involve the sender's secret `s`. Spending authority in stage 1 is Soroban authorisation of the sender account plus the issuer attestation; `s` only decrypts. This is deliberate: it lets an operator (ERC-7984-style) build transfers without holding the holder's key. It also means a sender can create ciphertexts for amounts it does not have; stopping that is the issuer's job in stage 1 and the range proof's in stage 2 (section 10, including why operators then need a delegated capability, CE-009).

### 6.2 Protocol (non-interactive, Fiat-Shamir)

Prover: sample uniform `k_v, k_r, k_rho, k_sig` per limb (hedged: derived from witness, statement and fresh randomness; see N1 below), form commitments `A_j` for each equation (for example `A_C,i = k_v G + k_r H`, `A_Ds,i = k_r P_s`, ...), absorb the statement and all `A_j` into the transcript (rules T1 to T14), squeeze `e`, respond `z_v = k_v + e v_i`, `z_r = k_r + e r_i`, `z_rho = k_rho + e rho_i`, `z_sig = k_sig + e sig_i`.

Verifier (one MSM): recompute `e`; squeeze a batching scalar `omega` (after absorbing the proof); check `sum_j omega^j (A_j - [responses] + e*Y_j) = 0` as a single MSM over `{G, H, P_s, P_r, P_I, P_A} ∪ {Y_j} ∪ {A_j}`. With the auditor, 28 equations and 62 points; without, 20 equations and 45 points. Modelled cost: 21.3M and 15.8M CPU for the MSM, about 28M and 23M for the whole transfer including balance updates and auth [I, `scripts/cost_model.py`; CE-001/002 measure]. Batching soundness: weights are powers of one challenge derived after all proof elements are absorbed; soundness error is at most (number of equations)/r, about `2^-248` [I].

Informal properties targeted (to be reviewed, not asserted): completeness; special soundness (extraction of `(v_i, r_i, rho_i, sig_i)` from two transcripts), which gives that all channels encrypt the same `v_i` for the committed `C_i`; honest-verifier zero-knowledge, made non-interactive in the random-oracle model by Fiat-Shamir. **None of this is reviewed; G-ZK stays closed.** Soundness does not imply range: an extracted `v_i` is a field element, not necessarily `< 2^16`.

### 6.3 Other stage-1 statements

* Key registration: Schnorr proof of knowledge of `s` for `P = s^{-1} H` (equivalently knowledge of `u = s^{-1}` for `P = uH`); domain `KeyPok`.
* Key rotation: knowledge of old and new keys plus equality of the re-encrypted `available` and an empty pending; domain `KeyRotation` (CE-020).
* Oversight key registration (`schedule_auditor_key`): Schnorr PoK of `x_A`, supplied by the key ceremony, verified on-chain at scheduling (prevents rogue-key choices correlated to holders').
* Auditor key registration (`register_auditor`, SPEC.md 14.2): Schnorr PoK of `x_A` for `P_A = x_A G`, base `G`; domain `AuditorKeyPok`.
* Wrap, merge, unwrap: no sigma proof (public amounts or homomorphic sums). Unwrap relies on the issuer attestation for sufficiency in stage 1.

## 7. Transcript, encoding and nonce rules

These are requirements for CE-013 onward. They exist because Solana's ZK ElGamal proof program was disabled from 2025-06-19 until about 2026-06-04 after a Fiat-Shamir transcript omission: a component of the percentage-with-cap sigma proof (`c_max_proof`) was not absorbed into the challenge hash, so proofs could be forged, with no known exploit [P: agave PR #6523, `feature` accounts via RPC, via `notes/privacy_cross_chain_survey.md` section 2.1; the solana.com post-mortem itself was behind a bot challenge and was not read].

Transcript rules:

* **T1 Bind every public input.** Each statement type declares the complete list of public inputs in `Statement::FIELDS`; the verifier absorbs all of them before squeezing. The list is generated from one source of truth and compared with SPEC.md tables in CI (CE-013, CE-040).
* **T2 Domain separation.** First item is a `DomainTag` (`sik-ce-crypto::domain`, 13 tags, unique and prefix-free, tested) and a protocol version. Stage-1 and stage-2 statements use different tags.
* **T3 Context binding.** Absorb the context hash (section 8): contract id, network id, operation, parties, versions, epochs, deadline, and the hash of the ciphertext bundle.
* **T4 Fixed, length-prefixed encodings.** Every absorbed item has a label and a 4-byte big-endian length. Only the canonical encodings of section 4.1.
* **T5 Absorb proof elements before the challenge that depends on them** (all `A_j` before `e`; whole proof before `omega`).
* **T6 Wide reduction.** Challenges are 512-bit hashes (two SHA-256 blocks with counters) reduced mod `r`: `hi*K + lo` with `K = 2^256 mod r`, evaluated with `bn254_fr_mul/add` on the host. Never truncate, never reduce a 256-bit digest directly (non-uniform because `r` is about 2^253.6).
* **T7 No identity or off-curve points** anywhere in a bundle or proof. Reject, do not skip.
* **T8 Reject non-canonical scalars and coordinates** (the host would reduce silently).
* **T9 Coverage test.** A recording transcript proves every declared field was absorbed exactly once (`TranscriptRecorder`, demonstrated in the skeleton test `coverage_detects_missing_field`).
* **T10 Mutation test.** For every byte of a valid statement and proof, flipping it must make verification fail (CE-034).
* **T11 No custom hash.** SHA-256 from the host on-chain; RustCrypto `sha2` off-chain (audit status [U]).
* **T12 Statement/proof version byte** first, so a verifier cannot be confused between layouts. Deliberate decision under rule C15: `SIGMA_VERSION` stays 1 for transfer proofs with and without an auditor. The two shapes already differ by length-prefixed statement items (`auditor_key_or_absent` and `auditor_ct_or_absent` are empty without an auditor) and by a fixed proof length (1,664 B or 2,304 B), and proofs without an auditor stay byte-compatible with interface version 1.
* **T13 Known-discrete-log regression.** If a prover knows `dlog_G(H)` it can open any commitment to any value and, in stage 2, prove anything is in range (an unlimited mint). The vector suite must contain a test that builds such a forgery with a deliberately known `H` and shows the verifier-side checks (generator pinning) reject it. `nixprotocol/bulletproofs-bn254` ships exactly this regression test, which is why the requirement is visible there [P: confidential-module README, 2026-10-31].
* **T14 One encoding per object.** Only the uncompressed 64-byte point form; no flag bits; reject anything else. A library that reads the format from flag bits can leave trailing bytes ignored, giving one ciphertext many valid byte strings, which breaks anything that deduplicates or keys state by proof bytes (same source, same page).

Nonce and randomness rules:

* **N1 Hedged deterministic nonces** for sigma commitments: `k = H_wide(domain || witness || statement || 32 fresh random bytes)`. Reusing a nonce across two challenges reveals the witness.
* **N2 Ciphertext randomness** (`r_i, rho_i, sig_i`) from a CSPRNG per limb; never derived from the amount alone.
* **N3 No remote proving by default.** The witness contains the amount and randomness; a remote prover learns both. Remote proving requires explicit opt-in per request in any SDK (matches OZ's SDK spec [P: `docs/sdk/proving.md` via notes]).
* **N4 Resubmission-safe randomness.** Client randomness must be derived from a context binding chain, contract, operation, amount, receiver **and** a value that changes on every attempt (not only the sequence number): a resubmitted transaction that reuses a sequence number would reuse ElGamal randomness and leak the relation between the two ciphertexts. This was a bug class in the nixprotocol client (fixed by binding amount and receiver) [P: same README].
* **K1 Holder encryption keys are never derived from public values.** nixprotocol v0.1.3's browser client derived the confidential spending key from the account's public key, so anyone could recompute it and decrypt that balance; they withdrew it and advise v0.1.4 [P: same README]. CE-012 must show the derivation input includes a secret the attacker lacks and a test that the key differs from any function of public data.

Replay and staleness:

* **P1** Soroban authorisation nonces make each auth entry single-use; `signature_expiration_ledger` bounds its life.
* **P2** The sender `version` is bound into the payload and the context hash and incremented on every sender state change; `merge` also bumps it.
* **P3** `valid_until_ledger` bounds how long a built payload is acceptable.
* **P4** The context hash contains the contract id and `env.ledger().network_id()` so a payload cannot be replayed on another deployment, network, or after redeployment.
* **P5** Issuer and auditor key epochs are bound; a rotation invalidates in-flight payloads (they fail with `IssuerEpochMismatch` / `AuditorEpochMismatch`), as OZ documents for its auditor rotation [P]. In interface version 2 a payer-chosen auditor key does not rotate and its epoch is always 1 (SPEC.md 14).
* **P6** An append-only `log_head` hash chain over event envelopes lets archives prove completeness (RPC event retention is short; OZ also makes a durable archive normative [N]).

## 8. Issuer attestation (stage 1)

The issuer account `I` (a Stellar `Address`; recommended: a smart account / multisig, never a bare hot key) must authorise:

```
context_hash = SHA-256( DomainTag::AttestationContext
                        || len-prefixed( contract_id, network_id, op_code,
                                         from, to, operator-or-empty,
                                         from_version, issuer_epoch, auditor_epoch,
                                         range_mode, valid_until_ledger,
                                         SHA-256(ciphertext_bundle),
                                         public_amount (unwrap) or 0,
                                         auditor (only when the payment names one) ) )
```

by an auth entry for `I` on the invocation `(contract, <function>, [context_hash])`, enforced in-contract with `I.require_auth_for_args(vec![context_hash])`. The issuer service:

1. Fetches the pending request out-of-band (the user submits the unsigned payload to the issuer's endpoint; hosting is the issuer's own, not ours; G-LEGAL).
2. Re-verifies the sigma proof off-chain (same verifier library), decrypts its channel, checks `0 <= v_i < 2^16` per limb, sender balance sufficiency against its shadow ledger, policy (allowlists, sanctions, limits), and the pool/velocity caps.
3. Signs the Soroban authorisation entry for `context_hash`.

Properties: the issuer signs only a hash, so it cannot be tricked into approving different ciphertexts than it saw (the hash covers them); replay is blocked by nonce and `version`; a wrong or missing attestation reverts with `AttestationMissing`.

With a payer-chosen auditor (SPEC.md 14), `auditor_epoch` is 1 and the auditor's address is the last field, so the issuer's signature covers which auditor the payment names. An issuer must take `P_A` from the contract's record for that address, never from the payer: the testnet runner does, and `ce` checks whatever key it is given. The issuer does not approve auditors: they register themselves. Its range check in step 2 is also what lets the auditor open the payment: the proof does not show that limbs are below 2^16 (SPEC.md 14.6).

Honest limits: the issuer is a full-information party. Its attestation is the *only* barrier against inflation inside the pool in stage 1. Caps in SPEC.md section 6 (total wrapped cap, unwrap velocity cap, unwrap delay) bound the damage of a compromised issuer key to the cap, not to the whole pool.

## 9. Key management

| Key | Holder | Use | Storage | Rotation | Compromise impact |
|---|---|---|---|---|---|
| Holder auth key (Stellar ed25519 / passkey / smart account) | holder | `require_auth` | wallet | normal Stellar practice | spends the holder's funds, with issuer attestation |
| Holder encryption key `s` | holder | decrypt own balance and incoming amounts | derived from a wallet signature (CE-012) or separate backup; **never** the auth key itself | `rotate_key` (requires empty pending) | reads that holder's history; cannot spend |
| Issuer auth account | issuer | co-signature | HSM/MPC-backed multisig | change signer set of the account | **inflation up to the caps**; steals the pool up to the caps |
| Issuer encryption key `x_I` | issuer | read all stage-1 amounts | HSM/MPC; threshold optional | new epoch; old key retained to read history; in-flight payloads rejected | **reveals every amount ever encrypted to it**; cannot revoke past ciphertexts |
| Auditor key `x_A` (optional, payer-chosen, SPEC.md 14) | the auditor | read the amounts of payments that name it | the auditor's own machine, never this repo's runtime | none: one key per address, for good; a new key needs a new address and new grants | reveals the amount of every payment that named it, past and future, until payers stop naming it |
| Admin | multisig + timelock | mode ratchet, pause | | | can pause; can ratchet only toward stronger assurance; cannot change code (no upgrade function in v0) |

Rotation semantics are forward-only (Aptos and OZ behave the same [P]): a new key reads from its epoch onward; old ciphertexts stay decryptable by the old key only. Historical disclosure after a rotation uses per-transfer disclosure proofs ([DISCLOSURE.md](DISCLOSURE.md)).

## 10. Stage 2: replacing the co-signature

Added by the stage-2 payload (fields already present and empty in stage 1):

1. **Equality statement** (`BalanceEquality`): the sender's new `available` ciphertext (computed by the contract) and a fresh Pedersen commitment `V = b' G + gamma H` with a known blinding encode the same `b'`; requires the holder's secret `s`. Solana does the same (a ciphertext-commitment equality proof) because a holder does not know the blinding inside a commitment accumulated from other senders' randomness [P: Token-2022 docs via survey].
2. **Range proofs** (`RangeProof`): each transfer limb in `[0, 2^16)`, `b'` in `[0, 2^64)`, as one aggregated inner-product argument over BN254 G1 (one MSM of about 277 points for 128 bits, modelled 91M CPU [I]).
3. **Mode ratchet:** `IssuerAttested -> ProofAndIssuer -> ProofOnly`, never backward ([`RangeMode::can_transition_to`](crates/sik-ce-crypto/src/types.rs), tested). `ProofAndIssuer` is a deliberate soak period: both checks must pass.

Open obstacles that make stage 2 a decision, not a promise:

* **Operators.** In stage 2 the prover needs `s` (for the equality statement), so an ERC-7984-style operator cannot build a sender's transfer unless given a delegated capability. OZ solves this with a capped, time-limited spender whose allowance is escrowed under a delegation key [P: `docs/protocol/interface.md`]. Stage 1 can offer a plain operator because it needs no `s`; stage 2 needs a design (CE-009).
* **Verifier code.** There is no Rust BN254 inner-product-argument implementation we can rely on. A Go implementation (`nixprotocol/bulletproofs-bn254`, unaudited as far as its README says) can inform the design and cross-check vectors, but a Soroban verifier with host-function MSM, canonical 64-byte encodings and our transcript still has to be written and reviewed; that is the single largest G-CRYPTO exposure in the project (CE-010, CE-036, [AUDIT-PLAN.md](AUDIT-PLAN.md) go/no-go).
* **Throughput.** About 115-120M CPU per transfer (modelled) means at most about 4 to 5 such transfers per ledger network-wide against a 580M ledger limit, before any other traffic [I].
* **Zero-knowledge claim.** Even with range proofs, G-ZK requires an audited verifier; range proofs here are transparent but unreviewed.

## 11. Spike tickets (summary; full text in TASKS.md)

| Ticket | Question | Decision rule |
|---|---|---|
| CE-001 | What do BN254 add/mul/MSM/Fr/SHA-256 cost on the local host, per size, vs the model? | If MSM per-point cost is more than 1.5x the model, redo section 6 sizing; if the 62-point transfer MSM exceeds 40M CPU, revisit batching and limb count |
| CE-002 | Same, on testnet with a throwaway contract in Wasm | Gate: whole stage-1 transfer under 60M CPU (15% of tx) or reduce limbs/channels |
| CE-003 | Which soroban-sdk version for the contract (25 vs 26+/29)? | Needs `g1_msm` and Fr ops: SDK >= 26. Choose the lowest version that has them and is compatible with `stellar contract build` from CLI 25.2.0; record in an ADR; merge the bench workspace |
| CE-004 | Which off-chain BN254 G1 library? Audit status? Constant-time? no_std? | arkworks (also the host's library) states it is an unreviewed prototype [P: algebra README]; adopt only with a stated review plan; otherwise block G-CRYPTO |
| CE-005 | Ratify or replace `H` | Reproduced independently and host-verified |
| CE-006 | Limb width/count, pending cap, carry handling at merge, hint scheme | Pick the smallest ciphertext that keeps decryption under 100 ms in a browser and the merge MSM under budget |
| CE-007 | Does an issuer-signed auth entry for `require_auth_for_args` compose with a user-built tx (simulation, footprint, expiry)? | If not, fall back to ed25519 signature over `context_hash` verified in-contract (more custom code) |
| CE-008 | Plain-ElGamal oversight channels vs twisted handle + MPC inversion; chosen-randomness cancellation mitigation | Prefer the design needing no MPC multiplication; size delta must stay under 500 B per transfer |
| CE-009 | Operator model under stage 2 | Design only; blocks stage-2 go decision |
| CE-010 | IPA verifier MSM size and CPU for 16/64/128 bits on BN254; library survey | Feeds go/no-go |
| CE-011 | Event/entry/rent budgets; issuer mirror ciphertext; archive requirements | Report |
| CE-012 | Holder encryption key derivation across ed25519 and passkey wallets | If passkeys cannot derive deterministically, require a separate key backup |

## 12. References

* Stellar: CAP-0074, 0075, 0080, 0059 at https://github.com/stellar/stellar-protocol/tree/master/core (read 2026-10-31); soroban-sdk and soroban-env-host source from crates.io; mainnet settings via stellar-cli 25.2.0.
* OZ `stellar-confidential` v0.8.0, MIT, read-only: `packages/confidential/README.md`, `docs/protocol/interface.md`, `docs/protocol/auditing.md` (https://github.com/OpenZeppelin/stellar-contracts).
* XRPL XLS-0096 (Final), XLS-0099 (Draft): https://github.com/XRPLF/XRPL-Standards.
* Solana Token-2022 confidential balances: https://www.solana-program.com/docs/confidential-balances (via `notes/privacy_cross_chain_survey.md`).
* Aptos AIP-143, Zama ERC-7984 Draft: via the same survey.
* arkworks algebra README (no review warning): https://github.com/arkworks-rs/algebra.
* Discovery notes: `notes/privacy_cross_chain_survey.md`, `zk_verifier_deep_dive.md`, `privacy_tooling_ahead_of_mainnet.md`, `nethermind_zk_stance.md`.
