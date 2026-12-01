# PRIOR-ART: confidential-engine

> **DEMO-ONLY.** Searched 2026-10-31 (read-only: `gh api` GETs, crates.io and npm registry GETs, raw GitHub files). **We do not claim "first", "novel" or "nobody has built".** Under G-NOVELTY the only supportable statement is the narrow one in section 4. First-pass "nobody built it" verdicts in this programme were repeatedly wrong (AGENT_GUIDE); this search already corrected one of the discovery notes (section 3).

## 1. Searches run

GitHub repository search (`created:>=2026-01-01`, sorted by update): "confidential token stellar" (23 results, the first 22 reviewed by name and description), "soroban elgamal" (1), "soroban bulletproofs" (0), "stellar bulletproof" (0), "soroban range proof" (1), "soroban threshold decryption" (1), "stellar auditor threshold" (0), "soroban pedersen commitment" (1), "stellar confidential stablecoin issuer" (0), "soroban homomorphic" (1), "stellar selective disclosure auditor" (0), "threshold elgamal" (12), "bn254 elgamal" (4), "stellar auditor key" (1), "soroban auditor disclosure" (0), "stablecoin confidential soroban issuer" (0), "twisted elgamal" (0), "bulletproofs bn254" (3). Code search for `bn254_g1_msm`. crates.io: "bulletproofs", "ark bulletproofs". npm: `@noble/curves`. Zero results do not prove absence: GitHub search is name/description/topic based and misses unpublished, private and non-GitHub work.

## 2. Findings

| Repo / work | Last push (2026-) | Licence | What it covers | What it misses (relative to this project) | Verdict |
|---|---|---|---|---|---|
| OpenZeppelin/stellar-contracts `stellar-confidential` v0.8.0 | 10-24 (release 10-20) | MIT | Circuit-based confidential token, auditor registry, compliance hooks, spender escrow, selective-disclosure docs | Verifier is non-ZK today (CR-03); different trust model; single-key auditors; SDK unaudited | **Nearest neighbour; not duplicated** (SPEC.md 10.2) |
| NethermindEth/rs-soroban-ultrahonk (PR #38 ZK port) | repo 10-12; PR updated 07-11, open, 0 reviews as of today | MIT OR Apache-2.0 | Soroban UltraHonk verifier | ZK flavour unmerged | Dependency of OZ, not of us |
| stellar-registry/perch and 3 other ZK-flavour verifier ports | per `nethermind_zk_stance.md` | mixed | ZK verifier attempts | Unaudited | Context only |
| NethermindEth/stellar-private-payments (SPP) | 10-29 (per notes) | Apache-2.0 | Groth16 UTXO privacy pool with ASP and selective-disclosure receipts, optional global view key | Different design (pool, ceremony); testnet; unaudited | Different product |
| 0xbow Privacy Pools v2 (Soroban) | 10-20 | BUSL-1.1 core | Pools, relayer | Licence blocks reuse; relayer is a G-LEGAL red line | Not reusable |
| whoisgautxm/stellar-confidential-token ("Nebula") | 07-03 | none | BabyJubJub ElGamal + Groth16 on Soroban, ported from Avalanche eERC | Unlicensed; circuits under an Avalanche-only licence; research prototype | Not reusable |
| ToluLabs/Lucent | 10-28 | MIT | Product on top of OZ's token (payroll, escrow, auditor console) | Built on OZ, not a new scheme | Adjacent |
| ZKELLA-org/zkella | 10-31 | Apache-2.0 | Groth16/BN254 shielded notes, epoch-scoped auditor viewing keys, governance, compliance | Different scheme (notes, ceremony, single-contributor dev setup); no threshold custody | Adjacent; has an auditor-key registry with epochs |
| ThaisFReis/velum | 08-06 | MIT | Holder-attested compliance for OZ tokens | Policy layer on OZ | Adjacent |
| Remi-FZC-LLC/stellar-confidential-token | 08-16 | MIT | Wrapper deployment of OZ's contracts | No new cryptography | Adjacent |
| brozorec/stellar-confidential-token-sdk (+ demo), aguilar1x/stellar-confidential-token-sdk | 10-24 / 08-08 | MIT / Apache-2.0 | OZ TS SDK, indexer, fixtures, selective disclosure (D-recipient, D-sender) | OZ-specific schemes | Possible consumers/model for disclosure UX, not for our math |
| Trustless-Work/privacy-poc, anchorshield | 08-04 / 07-10 | MIT / Apache-2.0 | Escrow spender PoC; Groth16 eligibility gate | Different problems | Context |
| stellar-huub/stellar-confidential, Caxton-Dev-Hub/stellar-confidential, fhish-tech/fhish-stellar (FHE port), Venrable18/STELLAR-EPay, Sakibimam/ZeroPayroll, hackathon wallets | various | mostly none | Infrastructure ideas, FHE experiment, payroll ideas | Early or unlicensed | Not relevant to the scheme |
| Arcane + Predicate "Enterprise Privacy Stack" | announced 2026-10-28 | vendor | Bank-targeted compliance and audit-request workflow | Scope unverified; vendor self-report | Possible overlap in the disclosure workflow; **not verified** |
| **nixprotocol/elgamal-bn254, bulletproofs-bn254, confidential-module** | all 08-12 (created 03-30/31) | Apache-2.0 | **ElGamal over BN254 G1, sigma/DLEQ/equality proofs, aggregated Bulletproofs, auditor key, available/pending split, escrow-only wrapper invariant, Cosmos SDK module** (Go, gnark-crypto) | Not Soroban; unaudited as far as READMEs say; transcripts and encodings differ | **The closest primitive-level prior art**; confirms feasibility, gives hardening lessons (NUMS `H`, single encoding, randomness binding, key-derivation bug) and a candidate cross-check |
| systemslibrarian/crypto-lab-threshold-decrypt, Urban-Verified/thresholdELGamal (AGPL), saksi-framework/saksi | 10-29 / 10-10 / 10-17 | MIT / AGPL-3.0 / Apache-2.0 | Threshold ElGamal demos and voting systems on other curves | Not BN254-for-Soroban; AGPL not reusable | Ideas only |
| XRPL XLS-96 (Final), XLS-99 (Draft) | spec updated 2026-09-10 / 08-31 | open standard | EC-ElGamal, sigma, Bulletproofs, issuer/auditor mirrors, key rotation | Not Stellar; amendment not enabled on mainnet as of 2026-10-31 per survey | Design source |
| Solana Token-2022 confidential transfers; Aptos AIP-143; Zama/ERC-7984; Starknet STRK20; Aleo; Midnight | per survey | various | See `privacy_cross_chain_survey.md` | Not Stellar | Design sources |
| dalek-cryptography/bulletproofs 5.0.0 | 2024-07-23 | MIT | Ristretto Bulletproofs | Not BN254 | Cannot be used |
| arkworks `ark-bulletproofs` 4.1.1 | 2023-05-12 | (not read) | Generic-curve Bulletproofs | Old, low use | Unknown quality |

## 3. Corrections to the discovery notes

* `privacy_cross_chain_survey.md` section 3.4 says there is no repo for Bulletproofs/sigma-proof confidential balances on Stellar. Still true for Stellar. But the same primitive family on BN254 **does** exist in Go (nixprotocol), created 2026-03-30, and the survey's "nobody has it" framing must be read as "not on Stellar" only. The survey's cost modelling (49M/91M) is reproduced here from the live parameters but remains a model.
* Survey "Nebula" entry still holds (no licence, Avalanche-licensed circuits).

## 4. What may be said (G-NOVELTY)

Supportable: "As of 2026-10-31, in the searches listed in section 1, we found no Soroban contract implementing issuer-attested twisted-ElGamal confidential balances over BN254 with an on-chain sigma verifier, and no open threshold-auditor-custody verifier library for Stellar." Not supportable and not to be written: "first", "novel", "nobody has built". The primitive family itself is established elsewhere (Solana, XRPL, Aptos, nixprotocol on Cosmos).

## 5. Not searched

Other code hosts (GitLab, Codeberg), private repos, vendor products and closed betas (Arcane, Predicate, Fireblocks, Utila, Dfns), Discord/Telegram, SCF submissions database, Drips waves, academic literature beyond what the survey cited, any SDF repo not matched by the queries, repos created before 2026-01-01 other than known ones, a full read of every result's code (only READMEs and metadata), and audit reports of any dependency.
