# DISCLOSURE: threshold auditor custody and scoped disclosure verification

> **DEMO-ONLY. Library and specification only. Nothing here is hosted. This repo never holds, generates, stores or transports an auditor key, a key share, or decrypted data.** Gates G-LEGAL (closed for hosted disclosure, relayers and pools; open for libraries and local-first tooling), G-CRYPTO (closed), G-SECRETS, and ADR-0003 apply. Not legal advice.

Date: 2026-10-31. Tags as in CRYPTO-SPEC.md.

## 1. Position

Institutions that put a regulator, auditor or counterparty in the loop need three things the existing Stellar confidential-token work leaves open: an auditor key that no single person holds, disclosure that is scoped to a transfer or a total instead of "everything", and a way for anyone to verify a disclosure without trusting the discloser. Prior art: OZ has a per-account auditor registry with single keys and off-chain selective-disclosure circuits (SDK unaudited) [P: `packages/confidential/docs/protocol/auditing.md`, `docs/selective-disclosure/`, via `notes/`]; SDF says custody belongs with a regulated operator using MPC/TEE [N: 2026-08-06 recap]; Starknet's STRK20 only "notes" a threshold auditor and l2beat flags retroactive de-anonymisation by the key holder [S]; Aptos assigns the auditor by governance and only forward-looking [S]; Arcane + Predicate announced an enterprise stack at Meridian, vendor self-report, scope unverified [S]. No open threshold-auditor implementation was found in a Stellar repo (`PRIOR-ART.md`).

What we ship: **a verifier-side library** (types, DLEQ verification, Lagrange combination, claim formats), a **specification** of the ceremony and workflow, and **test vectors**. What we do not ship: key generation, share storage, a coordinator service, a case-management product, a hosted decryption endpoint.

## 2. Who can read what

| Reader | Key | Reads | Does not read |
|---|---|---|---|
| Holder | `s` | Own balance and incoming/outgoing amounts | Anyone else's |
| Receiver | own `s` | Amounts credited to it (twisted handle) | Sender's balance |
| Issuer (stage 1) | `x_I` (its own custody) | Every transfer amount, through its ciphertext; every balance via its shadow ledger | No amount is secret from it |
| Auditor quorum | `x_A` shared t-of-n | Transfer amounts in the epochs for which that key was active | Earlier epochs, balances not reconstructed from transfers |
| Public | none | Parties, timing, wrap/unwrap amounts, counters | Amounts, balances |
| Third party told by a holder or custodian | none | Exactly what a disclosure proof states | Anything else |

## 3. Threshold auditor-key custody

### 3.1 Design

* **Shared secret:** `x_A in Z_r`, Shamir-shared with threshold `t` of `n` custodians. Group key `P_A = x_A G` is registered with `schedule_auditor_key` together with a Schnorr proof of knowledge (the on-chain check ties the key to someone who knew `x_A`; it does not tell you who holds the shares).
* **Why the auditor channel is plain exponent ElGamal** (CRYPTO-SPEC.md 3.2 item 3): decryption `E2 - x_A E1` is linear in `x_A`, so a partial decryption is `S_j = x_j E1` and the combination is a Lagrange sum. The twisted-ElGamal decrypt `C - s D` with `P = s^{-1} H` is not linear in the shared secret and would force an MPC inversion ceremony. This is spike CE-008; if the spike overturns the choice, this section changes.
* **Public parameters of a ceremony** (the only thing the library sees): group key `P_A`, threshold `t`, `n`, verification keys `X_j = x_j G` for `j = 1..n`. A consistency check anyone can run: for every `t`-subset `J`, `sum_{j in J} lambda_{j,J} X_j = P_A`.
* **Partial decryption with proof:** custodian `j` outputs `(j, S_j, pi_j)` where `pi_j` is a Chaum-Pedersen DLEQ proof that `log_G X_j = log_{E1} S_j`, domain `PartialDecryptDleq`, context = ciphertext hash, request hash, audience. Anyone can verify `pi_j`. A bad or malicious share is detected before it corrupts the combination.
* **Combine:** `S = sum_{j in J} lambda_{j,J} S_j = x_A E1`; `v G = E2 - S`; the requester recovers `v` per limb by baby-step giant-step. **Partials are sent to the requester, who combines locally**; there is no coordinator that sees plaintext.
* **Types and stubs** in `sik-ce-crypto::threshold`: `ThresholdPublicParams`, `PartialDecryption`, `verify_partial_decryption`, `combine_partials` (`todo!("CE-030")`).

### 3.2 Ceremony and operations (specified, run by custodians, never by this repo)

1. **Choose parameters with counsel and the issuer's regulator:** custodians (for example a regulator-nominated party, an independent custodian, and the issuer's compliance function; examples, not recommendations), `t`, `n`, jurisdiction of each, who may request, what a valid request is.
2. **DKG:** a distributed key generation producing shares and the public parameters above, with verifiable secret sharing so a dishonest dealer is detected and proofs of knowledge so no custodian can choose a rogue contribution. Known subtlety to be reviewed by a cryptographer: some DKG variants allow a corrupt party to bias the distribution of the public key; whether that matters for ElGamal decryption keys must be argued, not assumed [I: from the DKG literature, not re-verified here]. **No DKG implementation exists in this repo and none is planned inside it.** CE-031 selects an externally reviewed implementation or MPC vendor and records whether any supports BN254 G1 [U]; if none does, the project decides between commissioning a reviewed implementation (G-CRYPTO, high effort) or dropping threshold custody from the pilot and using a single HSM-held key with dual control.
3. **Registration:** admin schedules the key with PoK; activation is delayed (`key_activation_delay_ledgers`, at least one day by default) so holders and monitors see it coming; epoch bumps.
4. **Request handling (human process):** a request names scope (a transfer, an account and window, an aggregate), legal basis reference, audience, expiry. Custodians independently review and, if approved, produce partials bound to the request hash. The request artifact format is specified in section 5.3 and the schema is part of CE-029. Approvals and refusals are logged by each custodian.
5. **Rotation drill (testnet only, CE-031):** schedule a new key; run a fresh DKG; confirm in-flight payloads fail with `AuditorEpochMismatch` as designed; confirm old-epoch ciphertexts still decrypt with the old quorum and new ones do not; destroy retired shares and record attestations. Also drill custodian replacement by proactive resharing (a standard technique that changes shares without changing `P_A`) [I]; whether to rotate instead is a governance decision.
6. **Compromise runbook outline:** suspected leak of `>= t` shares means everything the key can read, in its epochs, is exposed and cannot be un-exposed. Rotate immediately, tell holders, treat past epochs as disclosed.

### 3.3 Failure modes

| Failure | Effect | Mitigation | Residual |
|---|---|---|---|
| `>= t` custodians collude or are coerced | Full read of the key's epochs | Choose custodians in different jurisdictions; legal controls; epoch limits | Not cryptographically preventable |
| `> n - t` custodians unavailable or lose shares | Auditor access lost; the chain is unaffected | Resharing; backups under custodians' own policies | The ciphertexts of that epoch become unreadable by the quorum |
| Malicious dealer or rogue contribution in DKG | Corrupt or biased key | VSS and PoK in the ceremony; verification-key consistency check by the library | Depends on the reviewed ceremony implementation |
| Forged partial decryption | Wrong plaintext | DLEQ verified for every partial | Verifier bug (G-CRYPTO) |
| Retroactive reading by whoever holds an old key | By design, an old key reads its own epochs forever | Forward-only epochs; no balance mirror; no retroactive key assignment | The ledger is permanent |
| Admin schedules a key it controls | Admin gains read access to future transfers | Activation delay and event; admin is a multisig; threshold custody makes capture require `t` parties | Governance |

## 4. What disclosure can and cannot prove

| Claim | Disclosed by | Proof | Revealed | Not proven |
|---|---|---|---|---|
| "Transfer T moved `a` to B" (twisted channel) | The receiving holder | DLEQ with `s`: `H = s P` and `C_i - a_i G = s D_i` per limb | `a` | That T was valid or authorised; that nothing else moved |
| "Transfer T moved `a`" (issuer channel) | The issuer | DLEQ with `x_I`: `P_I = x_I G` and `E2 - a G = x_I E1` | `a` | Same |
| "Transfer T moved `a`" (auditor channel) | The auditor quorum | A set of verified partial decryptions | `a` | Same |
| "My available balance at ledger L is `b`" | The holder | DLEQ with `s` on the `available` ciphertext in the state at L (no discrete log search: the claimed `b` is checked, not recovered) | `b` | That `b` is unencumbered; later changes |
| "The total moved by set S of transfers is `A`" | Issuer or auditor | Homomorphic sum of the channel ciphertexts of S, then the same DLEQ or partials | Only `A`, not the individual amounts | That S is complete or the right set: the verifier must fetch all events of the scope and check them against `log_head` |

Binding: every disclosure proof absorbs `DomainTag::DisclosureTransfer` or `DisclosureBalance`, the scope, the ciphertext hash, the audience identifier and an expiry ledger. This stops reuse of one proof for another audience or statement. It does not retract a value once shown.

The verifier fetches the ciphertexts **itself** from the ledger or an archive it trusts, never from the discloser. The discloser supplies the claim and the proof only.

Library surface (`sik-ce-crypto::disclosure`): `DisclosureScope` (`Transfer {ledger, event_index}`, `BalanceAt {ledger}`; aggregates are a later extension, CE-029), `DisclosureClaim`, `verify_disclosure` (`todo!("CE-029")`).

## 5. Formats (PROVISIONAL, frozen by CE-029)

### 5.1 Disclosure proof (DLEQ)

`{version: 1, scope, discloser_key, ct_ref: {ledger, event_index, limb}, claimed_amount_limb, challenge: Scalar, response: Scalar}` for single-secret DLEQ; for threshold: `{version: 1, scope, params_ref, partials: [{index, S_j, challenge, response}] , claimed_amount}` with `len(partials) >= t`.

### 5.2 Verification inputs

The verifier needs: the public keys involved (from `get_key`, `issuer_key`, `auditor_key`, at the epoch bound in the event), the ciphertext (from the event or state), the scope, the proof. It outputs accept/reject with a reason code (`BadEncoding`, `ProofInvalid`, `ScopeMismatch`, `EpochMismatch`).

### 5.3 Request artifact (JSON, schema to be added by CE-029)

`{request_id, requester, audience, scope, legal_basis_ref, expires_at, created_at}`; `request_hash = SHA-256(canonical JSON)`; custodians bind `request_hash` into their partial decryption proofs. The artifact contains no secret and no decrypted data.

## 6. G-LEGAL: gate list

Nothing below is done by this repo. Each item needs counsel (and in several cases a regulated operator) before anyone runs it, and each is a reason the hosted variant is not built.

1. **Auditor-key custody and DKG:** who may hold shares, in which jurisdictions, under which licence; liability for loss and for compelled disclosure.
2. **Hosted disclosure or decryption endpoints, case management with decrypted data:** data-controller/processor status; access logging duties; breach notification.
3. **The issuer's shadow ledger:** it is a plaintext register of every holder's balance and history; data-protection, retention and confidentiality duties of the issuer, not of this project.
4. **Immutability vs erasure:** ciphertexts are public and permanent. Whether destroying keys satisfies an erasure obligation ("crypto-shredding") is a question for counsel.
5. **Sanctions screening and policy in the attestation path:** screening decisions are the issuer's; the contract exposes hooks only. Freeze and clawback are legal acts for the issuer, not defaults (`clawback_enabled` is off unless a deployment turns it on).
6. **Relayers or fee payers that obscure the payer, mixers, shielded pools, anonymity sets:** red line; Tornado Cash precedent in `notes/privacy_tooling_ahead_of_mainnet.md`. Not built.
7. **Cross-border access:** regulator access to an auditor quorum in one jurisdiction for holders in another; EU AMLR (from 2027-07-01), MiCA transfer-of-funds/Travel Rule interplay: the survey did not read the primary texts [U: `notes/privacy_cross_chain_survey.md` section 6]; ask counsel.
8. **Operating as the "operator":** SDF's ask is "pick a jurisdiction and a use case and go be the operator" [N]; the operator is a licensed party, not this project.
9. **Disclosure to counterparties and tax authorities by holders:** the holder's decision and exposure; the library only verifies.

## 7. Tickets

| Ticket | Deliverable | Gates |
|---|---|---|
| CE-008 | Spike: auditor channel structure (plain vs twisted) | G-CRYPTO |
| CE-017 | Oversight-channel ElGamal encrypt/decrypt (client library) | G-CRYPTO |
| CE-029 | `verify_disclosure` for single-secret DLEQ scopes (transfer, balance) and request artifact schema | G-CRYPTO |
| CE-030 | `verify_partial_decryption`, `combine_partials`, DKG-output consistency check | G-CRYPTO, G-LEGAL |
| CE-031 | Spike and drill: DKG implementation selection, testnet rotation drill, custody runbook | G-LEGAL, G-SECRETS |
| CE-032 | Issuer reference tooling (local shadow ledger and attestation signer; runs in the issuer's own environment) | G-LEGAL, G-CRYPTO |
