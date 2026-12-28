# THREAT-MODEL: confidential-engine

> **DEMO-ONLY. Unaudited. Not zero-knowledge. Stage 1 amounts are visible to the issuer.**
>
> Three statements that must survive every edit of this file:
> 1. **The issuer can read every stage-1 amount and balance.** Stage 1 hides amounts from the *public*, not from the issuer. If your threat model includes the issuer, stage 1 gives you nothing.
> 2. **Nothing here is zero-knowledge (gate G-ZK).** No range proof exists. Validity (non-negative, bounded, affordable) is asserted by the issuer's co-signature, not proven. No claim of "private", "hidden" or "zero-knowledge" may be made without the qualifier "encrypted from the public; visible to the issuer; not zero-knowledge".
> 3. **All prototype code is DEMO-ONLY (gate G-CRYPTO).** No audit, no independent test vectors yet, no external review. Testnet only; no mainnet writes by agents (gate G-VALUE, [ADR-0003](../../docs/decisions/ADR-0003-no-custody-testnet-first.md)).

Date: 2026-10-31. Tags as in CRYPTO-SPEC.md. This model covers the recommended design in [CRYPTO-SPEC.md](CRYPTO-SPEC.md) and the interface in [SPEC.md](SPEC.md).

## 1. System in one paragraph

A Soroban contract wraps a public SEP-41 token. Holders `wrap` public tokens into a confidential balance (amount public), `transfer` confidentially to a registered account (sender and receiver public, amount encrypted), and `unwrap` back (amount public). Every confidential transfer carries four things: ciphertexts for the receiver, the issuer and, if the payer names one, an auditor, a sigma proof that they all encrypt the same amount, the sender's Soroban authorisation, and the issuer's Soroban authorisation over a context hash (the "attestation"). The contract checks encodings, the sigma proof and both authorisations, updates homomorphic balances, and emits the ciphertexts in an event.

## 2. Assets

| Asset | Why it matters | Where it lives |
|---|---|---|
| A1 Public pool backing (the underlying tokens held by the contract) | The only thing that can be stolen. Bounds loss from any validity bug | Underlying token balance of the contract; public counter `total_wrapped` |
| A2 Amount confidentiality vs the public | The product | Ciphertexts in contract state and events |
| A3 Holder encryption secret `s` | Reading one holder's history | Holder device |
| A4 Issuer authorisation key (the account whose `require_auth_for_args` is the attestation) | **Can legitimise any transfer or unwrap up to the caps: inflation and pool theft** | Issuer HSM / MPC / multisig |
| A5 Issuer encryption secret `x_I` | Reads every amount ever encrypted to it | Issuer HSM / MPC |
| A6 Auditor secret `x_A` (optional) | Reads the amount of every payment that names this auditor | The auditor's own machine, not this repo |
| A7 Admin authority | Pause, mode ratchet. Cannot choose, replace or grant an auditor; a pause blocks new registrations and grants | Multisig + timelock |
| A8 Event/ciphertext archive | Needed to reconstruct balances; RPC retention is short | Holder, issuer, indexers |
| A9 Test vectors and generators | Evidence base for G-CRYPTO | Repo |
| A10 The issuer's shadow ledger (plaintext balances) | Contains everything; a data-protection liability | Issuer's own infrastructure |

## 3. Adversaries

| Adversary | Capabilities assumed | Goals |
|---|---|---|
| **Public observer** | Reads all ledger data, events, transactions, timing, fees; can run full nodes and indexers forever | Learn amounts and balances; link wraps to unwraps; infer holdings |
| **Malicious holder (sender)** | Holds registered keys and auth; crafts arbitrary payloads | Inflate its balance; spend more than it has; send ciphertexts that decrypt differently for different readers; grief receivers; double-spend by replay or races |
| **Malicious receiver** | Registered account | Claim it received more or less than sent; refuse to merge; hold a pending counter hostage |
| **Malicious or compromised issuer** | Holds the attestation key and may hold `x_I`; sees plaintext | Inflate (attest invalid transfers/unwraps), censor, freeze, leak the shadow ledger, collude with an observer |
| **Named auditor** | Holds its own `x_A`; opens every payment that names it | Leak or retain what it read, also after its grant is revoked; claim it cannot open a payment |
| **Relayer / fee payer / submitter** | Submits transactions built by others; may sponsor fees | Censor, delay, reorder, observe contents before inclusion, link payer to sender |
| **Admin / governance** | Pause, ratchet mode. Cannot choose, replace or grant an auditor; a pause blocks new registrations, grants and payments | Downgrade assurance; lock funds |
| **Validator / network** | Orders transactions; influences PRNG | Front-run; bias randomness (we use none on-chain) |
| **Implementation bug** | Cryptographic or logic error in this code or its dependencies | Forge proofs; skip checks; leak via encoding or logging |
| **Future cryptanalyst** | Stores today's ciphertext; has a better attack on BN254 or a quantum computer | Decrypt history |

## 4. What stage 1 hides and does not hide

### 4.1 Hidden from the public observer (design intent, unaudited)

* Individual confidential transfer amounts (exponent ElGamal, DDH assumption on BN254 G1; about 100-bit discrete-log security [P: OZ README quoting the figure]).
* `available` and `pending` balances.
* The plaintext of balance hints (AEAD under a key derived from `s`).

### 4.2 NOT hidden from the public observer

| Item | Why |
|---|---|
| Sender and receiver addresses of every transfer | Confidentiality, not anonymity ("same lane as OZ": public parties) |
| Operation type, ledger, fee, fee payer, memo-less timing | Public transaction data |
| **Wrap and unwrap amounts** | Needed to keep the pool counters checkable. Same design as XLS-96 conversions [P: XLS-0096 section 14.3] and OZ deposit/withdraw |
| Total wrapped (`total_wrapped`) and the underlying token balance of the contract | Public counters; they are the loss bound |
| Number of confidential transfers per account (`version`) and the pending credit counter | Public state fields. Reveals activity levels |
| **Which auditor a payment names (its address)**, or that it names none; every auditor's address and key; who granted or revoked which auditor; the issuer key epoch | Public fields and events (SPEC.md 14) |
| Account key registration time and key rotations | Public events |
| Sizes: all ciphertext objects are fixed-length, so length leaks nothing beyond "auditor present or absent" | Layout choice |

### 4.3 NOT hidden from the issuer (stage 1)

Everything above, plus **every transfer amount, every balance, and every holder's complete history**, because the issuer holds `x_I`, and because the issuer's co-signature requires it to read each amount before signing. The issuer also learns the *intent* of every transfer before it is submitted (it is asked to sign), including ones that never land.

### 4.4 NOT hidden from the auditor a payment names

The amount of each payment that names it, for as long as it keeps its key. Not payments that name another auditor or none. Not balances, unless reconstructed from those payments and public wrap/unwrap amounts.

This is disclosure the payer chooses, not supervision. The payer can name nobody, or an auditor that is a friend or the payer itself, so a missing or unknown auditor is normal and an auditor never sees the payments that left it out. The party that always reads every amount is the issuer.

### 4.5 What a public observer can still infer (metadata and timing)

| Leak | Mechanism | Severity | Mitigation / residual |
|---|---|---|---|
| **Amount matching across the boundary** | A wrap of X, then transfers, then an unwrap of X from a different account within a short time | High for single-user flows | Users should vary amounts; cannot be fixed by protocol without mixing (a non-goal and a G-LEGAL red line) |
| **Balance bounds via unwrap** | An unwrap of Y proves the account held at least Y | Medium | Inherent |
| **Activity graph** | Who pays whom and how often is public | High | Non-goal: anonymity |
| **Counter side channels** | `version` and `pending_credits` increase on every outgoing/incoming operation | Low to medium | Inherent; could be coarsened at a cost |
| **Pending-cap griefing as a probe** | An attacker fills a victim's pending counter with dust; observer sees `PendingFull` | Low | Issuer policy rejects unknown senders; the receiver can merge any time |
| **Timing of the issuer's co-signature** | The auth entry is attached before submission; submission delay reveals nothing about amount | Low | None needed |
| **Cancellation test** | A sender who knows its own credit's randomness can craft a credit that cancels it and observe whether the pending commitment becomes the identity | Medium, open | Spike CE-008 (reject identity results, receiver re-randomisation, or document) |
| **Event vs state diffing** | Ciphertext in events equals ciphertext added to state; nothing extra | None | |
| **Store-now-decrypt-later** | Ciphertexts are public forever | High over decades | Not post-quantum; BN254 about 100-bit. State plainly in README; do not use for data that must stay confidential beyond that horizon |
| **Fee payer correlation** | Sponsors and fee-bumps are public | Low | Non-goal: we do not build payer-obscuring relayers (G-LEGAL) |

## 5. Failure modes, by adversary

### 5.1 Malicious holder

| Attack | Defence | Residual |
|---|---|---|
| Send a bundle where receiver, issuer or auditor ciphertexts encrypt different amounts | Sigma proof of equal plaintext across channels (CE-019); fails closed | Verifier bug = silent divergence (G-CRYPTO). Mutation and differential tests required (AUDIT-PLAN.md) |
| Encode a negative or huge limb (`v_i` outside `[0, 2^16)`) so homomorphic arithmetic wraps mod `r` | **Stage 1: issuer decrypts and refuses.** Stage 2: range proof | Entirely trust in the issuer in stage 1 |
| Spend more than the balance | Same | Same |
| Replay a captured payload | Auth nonce single-use, `version` bump, `valid_until_ledger`, context binds contract and network (CRYPTO-SPEC P1 to P5) | |
| Race two transfers against one balance | Second fails on `StaleVersion` | Liveness cost for the sender |
| Fill a receiver's pending counter with dust | `MAX_PENDING_CREDITS`; issuer attestation refuses unknown senders | Receiver must merge; stage 2 without issuer policy has no sender filter |
| Craft cancelling credits to probe a receiver's pending balance | CE-008 | Open |
| Rogue-key registration (choose a key that is a function of others') | Schnorr proof of knowledge on `register_key` and on `register_auditor` | |
| Register a key then refuse to ever read funds (self-grief) | None needed | |

### 5.2 Malicious or compromised issuer

| Attack | Effect | Defence | Residual |
|---|---|---|---|
| Attest an invalid transfer (inflate a balance) then unwrap | Steals pool tokens | Caps: `max_total_wrapped`, per-window unwrap cap, unwrap delay with admin cancel (SPEC.md section 6); monitoring against `total_wrapped`; stage 2 removes the attack | **Stage 1 cannot prevent it.** It is the design's central trust assumption |
| Refuse to attest | Censorship; with no unilateral exit in stage 1, holders cannot unwrap | Not defended in stage 1. Mitigation options: admin-triggered recovery mode with issuer-signed balance snapshot (needs design, CE-011), stage 2 range proofs enabling unilateral exit | **Liveness depends on the issuer.** State this in any pilot agreement |
| Freeze/clawback abuse | Policy risk | Freeze exists as a stablecoin norm; clawback feature compile-time/deploy-time gated (`clawback_enabled`, default off); G-LEGAL | |
| Leak shadow ledger or `x_I` | Total loss of confidentiality | HSM/MPC for `x_I`; data-protection programme; forward rotation | Past ciphertexts stay exposed |
| Collude with a public observer | Same as above | None | Not a goal to defend |
| Sign an attestation for a context the user did not intend | Hash binds ciphertexts, parties, versions, deadline | | |
| Equivocation: shadow ledger diverges from chain | Mis-attests | Reconciliation: spot-check holder disclosures against the ledger; compare `total_wrapped` to the sum of the shadow ledger; AUDIT-PLAN.md | |

### 5.3 Payer-chosen auditor (SPEC.md 14)

| Attack or limit | Defence | Residual |
|---|---|---|
| Anyone registers as an auditor, under any claimed role | Registering needs only the account's own signature and a proof that it knows its key; it gives no access until an account grants it and names it in a payment | The issuer does not approve auditors and the contract says nothing about who one is. Payers must check the address themselves |
| The payer names nobody, or a friendly auditor | None, by design | Disclosure the payer chooses, not supervision. The issuer can refuse to co-sign such payments as its own policy |
| Auditor key leaks or is lost | None on chain: a key cannot be rotated or removed | A leaked key opens every payment that named the auditor. Payers must revoke; the auditor needs a new address and new grants |
| Auditor reads after a revoke | A revoke stops future payments from naming it | It affects future payments only: the auditor can always open payments that already named it |
| The payer gives the auditor a different amount than the receiver | Sigma proof of equal amounts over all copies; the contract uses its own record of the auditor key | Verifier bug = silent divergence (G-CRYPTO) |
| The auditor cannot open a payment that named it | The issuer refuses limbs of 2^16 or more | In stage 1 only the issuer checks this. If it skips the check, the contract accepts a payment whose auditor copy the tools cannot open. They then return no amount, exactly as for a wrong key |
| Someone shows the auditor bytes that never reached the chain, or hides which auditor was named | The event and the hash the issuer signs both carry the auditor's address | Opening a payment does not show where its bytes came from: read the event from the contract and check the named address. The log chain (`log_head`) does not commit to the auditor's address, so an archive checked only against `log_head` does not prove who was named |
| Auditor or grant entry expires | Registering, granting and each payment that names the auditor extend these entries | The contract's `extend_ttl` covers account entries only. Anyone can extend these entries with the network's own `ExtendFootprintTTL` operation, which this kit does not do. Archival and restoring are untested; until restored, payments that name the auditor may fail |

The contract-wide scheduled auditor key of SPEC.md 5.9, with its epochs and activation delay, is not built (`FeatureDisabled`). Its own threats (an admin swapping the key, custodians reading beyond their epoch) must be modelled again before it is.

### 5.4 Relayer / submitter / fee payer

| Attack | Defence | Residual |
|---|---|---|
| Censor or delay a transaction | None on-chain (any submitter works); sender can resubmit via another path | |
| Change arguments | Auth entries sign the invocation and arguments | |
| Read payload before inclusion | Payload is already ciphertext; but a relayer given the plaintext *witness* (remote proving) would learn the amount | N3: no remote proving by default |
| Obscure the payer (anonymising relayers) | **Not built.** G-LEGAL red line (Tornado precedent in `notes/privacy_tooling_ahead_of_mainnet.md`) | |

### 5.5 Admin

| Attack | Defence |
|---|---|
| Downgrade proof requirement | `RangeMode` ratchet is one-way; the contract has no upgrade function in v0 |
| Lock funds with `pause` | Pause blocks transfers and unwraps but never `merge`; a timelock on `set_paused(false)` is not needed, but a **maximum pause duration with automatic expiry** is a design option (CE-026) |
| Hijack issuer role | `issuer` is immutable in v0 (constructor) |

### 5.6 Implementation and ecosystem

| Failure | Consequence | Defence |
|---|---|---|
| **Fiat-Shamir transcript omission** (Solana 2025-06) | Forged sigma proofs | Rules T1 to T14; coverage and mutation tests; independent reimplementation |
| Scalar or coordinate non-canonicality | Malleable proofs; two encodings of one statement | Reject `>= r`, `>= p`, flagged bytes (implemented in `sik-ce-crypto::encoding`, vectors in `vectors/noncrypto-v1.json`) |
| Host silently reduces scalars mod `r` | Hidden aliasing | Contract-side canonical check before every host call (S3) |
| Identity or degenerate points | Trivial proofs | Reject (T7) |
| Wrong `H` (dlog known) | Pedersen binding broken: commitments can be opened to any value | `H` derivation reproduced independently, host-verified (CE-005); candidate only today |
| Nonce reuse in prover | Witness (amount, randomness) leaks | N1 hedged nonces, test vectors with fixed seeds, review |
| Ill-chosen randomness | Same | N2 |
| Side channels in off-chain library | Secret key / amount leakage | CE-004 requires a stated constant-time position; arkworks documents itself as an unreviewed prototype [P: algebra README]; G-CRYPTO stays closed for value |
| SDK or host cost model drift (protocol 30, 31) | Transactions exceed budget | Re-run CE-001/002 per protocol; CI gate CE-037 |
| Dependency compromise | Anything | Pinned Cargo.lock, minimal dependency set, `cargo deny` / `cargo vet` at audit freeze |
| Logging secrets | Leak | G-SECRETS; tests grep for secret-bearing types in `Debug` output; vectors contain throwaway secrets only |
| Stale documentation making a "private" claim | Legal and reputational | CE-040 docs linter for forbidden phrases |

### 5.7 State and liveness hazards

* **Rent/TTL.** Persistent entries that expire can strand a balance; extend TTL on every touch and provide a public `bump(account)`. Restoration is possible but costs fees (CE-011).
* **Entry size.** About 800 B per account: safe. No unbounded vectors in state.
* **Event retention.** Soroban RPC retains events briefly (7 days by default [N: `privacy_tooling_ahead_of_mainnet.md`]); holders who lose local state may be unable to reconstruct without an archive. `log_head` lets archives prove completeness; at least two independent archives should run (OZ's spec says the same for its token [N]).
* **Pause.** `merge` and views always work, so a pause cannot strand pending funds in an unreadable state.

### 5.8 Stage-1 contract notes from the 2026-11-08 read-through

Reviewed by reading `crates/sik-ce-contract/src/lib.rs` (no exploit found; unaudited, not a substitute for Gate C). Auth is `account.require_auth` plus the issuer's `require_auth_for_args(context_hash)`, with the context bound to contract, network, sender, receiver, version, deadline, ciphertext hash and amount; replay is blocked by the version and the auth nonce; a fee-on-transfer wrap is rejected by the balance difference; the key proof of knowledge is context-bound; the contract has no upgrade path. Things a reader must know (also RISKS.md R24):

1. Unwrap and transfer solvency rest only on the issuer co-signature in stage 1 (no range proof on chain).
2. One admin key can pause unwrap and lock funds.
3. A holder's own `merge` bumps their version and invalidates an in-flight issuer-signed transfer.
4. Account-entry TTL is extended only on writes; `extend_ttl` is public, so anyone can bump.
5. The balance hint is stored unverified.

## 6. Trust assumptions (explicit)

| # | Assumption | If false |
|---|---|---|
| T-1 | The issuer attests only valid transfers and unwraps (stage 1) | Inflation up to the caps; theft of pool up to the caps |
| T-2 | The issuer keeps `x_I` and its shadow ledger confidential | Total loss of amount confidentiality |
| T-3 | DDH holds on BN254 G1 at about 100-bit security | Amounts decryptable |
| T-4 | SHA-256 behaves as a random oracle for Fiat-Shamir | Proof forgery or leakage |
| T-5 | The Soroban host functions (CAP-74, CAP-80) are correct and correctly metered | Anything |
| T-6 | `H` has unknown discrete log relative to `G` | Commitments equivocate |
| T-7 | The sigma verifier implements exactly the statement (no omitted field) | Divergent decryptions, forged consistency |
| T-8 | Holder devices keep `s` and RNG sound | That holder's history leaks |
| T-9 | Soroban `require_auth` and nonce semantics hold | Replay |
| T-10 | Admin multisig is not captured | Pausing without cause. It cannot replace an auditor key |

## 7. Explicit non-goals

* **Anonymity or unlinkability** of sender and receiver. No stealth addresses, mixers, anonymity sets, shielded pools, or relayers that obscure the payer (G-LEGAL; mixer exposure per Tornado Cash precedent in the discovery notes).
* **Hiding wrap/unwrap amounts**, total supply, or the pool counter.
* **Hiding amounts from the issuer in stage 1.** (Stage 2 does not hide them either unless the issuer channel is removed, which defeats the oversight model; it removes only the issuer's role as validity oracle.)
* **Zero-knowledge validity** in stage 1; any ZK claim (gate G-ZK).
* **Post-quantum security.**
* **Hosting anything:** no hosted auditor console, no hosted decrypted data, no key custody, no hosted issuer service. This repo ships libraries and local tools (ADR-0003, G-LEGAL).
* **A new token standard that duplicates OZ.** See SPEC.md section 10.
* **Compliance determination** (sanctions screening, KYC decisions): the issuer's policy, not ours. We provide hooks only.
* **High throughput.** Each transfer is modelled at 23M to 28M CPU on a 580M-CPU ledger.
* **Mainnet deployment, or any value-bearing use** before G-VALUE and G-CRYPTO open.

## 8. Residual risk summary

| Rank | Risk | Gate |
|---|---|---|
| 1 | The issuer is both the validity oracle and a full-information party; a compromised issuer key empties the pool up to the caps | G-VALUE, G-LEGAL |
| 2 | Home-grown sigma verifier and (stage 2) range-proof verifier; no maintained BN254 reference; Solana's omission bug is the class | G-CRYPTO |
| 3 | Public ciphertexts are forever; BN254 is about 100-bit and not post-quantum | G-ZK wording |
| 4 | No unilateral exit in stage 1 | G-VALUE |
| 5 | Auditor and issuer key custody and data-protection obligations | G-LEGAL |
