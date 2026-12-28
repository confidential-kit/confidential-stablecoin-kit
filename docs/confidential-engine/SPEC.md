# SPEC: confidential-engine wrapper contract (stage 1)

> **DEMO-ONLY. Unaudited. Not zero-knowledge. Stage 1 amounts are visible to the issuer.** Testnet only. See [THREAT-MODEL.md](THREAT-MODEL.md), [CRYPTO-SPEC.md](CRYPTO-SPEC.md). Gates G-ZK, G-CRYPTO, G-VALUE, G-LEGAL are closed.

Status of this document: **normative for the skeleton** in `crates/sik-ce-contract` and `crates/sik-ce-crypto`. Items marked **PROVISIONAL** are frozen by the named ticket; implementers must not freeze them earlier. Date: 2026-10-31. Tags as in CRYPTO-SPEC.md.

Key words MUST, SHOULD, MAY are used as in RFC 2119.

## 1. Scope

A single Soroban contract, one deployment per wrapped public SEP-41 token and per issuer, that:

* wraps and unwraps a public SEP-41 token (amounts public);
* holds per-account encrypted balances split into `available` and `pending`;
* moves value between registered accounts with encrypted amounts, requiring the sender's authorisation and the issuer's co-signature over a context hash;
* keeps a registry of holder encryption keys, an issuer encryption key (epoched) and an optional contract-wide auditor key (epoched, forward-only; not built, see section 14 for the payer-chosen auditor);
* exposes an operator model (stage 1) and compliance hooks (freeze, optional clawback);
* is designed so that a range-proof mode (stage 2) replaces the issuer co-signature without changing state, events or ciphertexts.

Out of scope: section 12.

## 2. Interface

> Interface version 2 adds five functions, two storage keys, context operation 7, three events and three error codes. They are listed in section 14, which takes precedence over sections 2 to 9 where they differ.

Rust signatures are in `crates/sik-ce-contract/src/lib.rs`; this table is authoritative for behaviour. `Auth` lists the `require_auth` principals. `I` means `issuer.require_auth_for_args(vec![context_hash])` (section 7). "Paused" means blocked while paused.

| Function | Auth | Paused | Summary |
|---|---|---|---|
| `__constructor(params: InitParams)` | none | n/a | One-shot configuration (5.1) |
| `version() -> u32` | none | no | Interface version (`2`) |
| `name() / symbol() / decimals()` | none | no | SEP-41 metadata, copied at construction |
| `underlying() -> Address` | none | no | |
| `total_wrapped() -> i128` | none | no | Public pool backing counter |
| `range_mode() -> u32` | none | no | 0, 1, 2 |
| `register_key(account, key, pok)` | `account`, `I` | blocked | Register holder key (5.2) |
| `rotate_key(account, new_key, data)` | `account`, `I` | blocked | Re-encrypt `available` under a new key (5.3) |
| `get_key(account) -> Option<BytesN<64>>` | none | no | |
| `account_state(account) -> AccountState` | none | no | Full public account record |
| `wrap(from, to, amount)` | `from` | blocked | Public to confidential (5.4) |
| `unwrap(from, to, amount, data)` | `from`, `I` | blocked | Confidential to public (5.5) |
| `request_unwrap(from, to, amount, data) -> u32` | `from`, `I` | blocked | Delayed path for large unwraps (6.3) |
| `execute_unwrap(request_id)` | none (anyone) | blocked | |
| `cancel_unwrap(request_id)` | admin | no | |
| `merge(account, new_hint)` | `account` | **allowed** | Fold pending into available (5.6) |
| `confidential_transfer(from, to, data)` | `from`, `I` | blocked | (5.7) |
| `confidential_transfer_from(operator, from, to, data)` | `operator`, `I` | blocked | Stage 1 only (5.8) |
| `set_operator(account, operator, live_until_ledger)` | `account` | blocked | |
| `revoke_operator(account, operator)` | `account` | **allowed** | Revocation is never blocked |
| `is_operator(account, operator) -> bool` | none | no | |
| `schedule_auditor_key(key, activate_at_ledger, pok)` | admin | blocked | Forward-only epoch (5.9) |
| `auditor_key() / pending_auditor_key()` | none | no | |
| `schedule_issuer_key(key, activate_at_ledger, pok)` | admin and issuer | blocked | |
| `issuer_key() -> IssuerKeyInfo` | none | no | |
| `set_range_mode(mode, range_verifier)` | admin | blocked | Ratchet (5.10) |
| `set_paused(paused)` | admin | n/a | |
| `set_frozen(account, frozen)` | issuer | no | Policy freeze |
| `clawback(account, amount, destination, data)` | issuer and `I` | blocked | Only if `clawback_enabled` (5.11) |
| `extend_ttl(account)` | none | no | Anyone can keep an account entry alive |
| `log_head() -> BytesN<32>` | none | no | Hash chain head (8.2) |

SEP-41 note: there is intentionally **no** `balance`, `transfer`, `approve`, `allowance`, `transfer_from`, `burn` or `burn_from`. See section 10.

## 3. Types and encodings

All integers inside hashed or proven data are big-endian. All byte strings have fixed lengths unless stated.

### 3.1 Primitive encodings

| Name | Encoding | Rules |
|---|---|---|
| `Scalar` | 32 bytes, big-endian | MUST be `< r`; the host reduces silently so the contract MUST reject `>= r` before any host call |
| `G1` | 64 bytes `be(X) \|\| be(Y)` | `X, Y < p`; top two bits of byte 0 clear; `(0,0)` is infinity; every point supplied by a user MUST be non-identity and on curve unless stated |
| `TwistedCt` | `C \|\| D` = 128 bytes | `C = v G + r H`, `D = r P` |
| `ElGamalCt` | `E1 \|\| E2` = 128 bytes | |
| `AEADHint` | 36 bytes | 12-byte nonce, 8-byte balance ciphertext, 16-byte tag. PROVISIONAL (CE-006). Unverified by the contract |

Constants: `G = (1,2)`. `H` = PROVISIONAL, see CRYPTO-SPEC.md 4.2 (CE-005). Domain tags: `sik-ce-crypto::domain` (13 tags).

### 3.2 `TransferCiphertexts` wire form

Concatenation, all points, in this order, no padding, no length prefix:

```
commitments[0..4]       4 x 64 =  256 B   C_i
sender_handles[0..4]    4 x 64 =  256 B   Ds_i
receiver_handles[0..4]  4 x 64 =  256 B   Dr_i
issuer[0..4]            4 x (E1_I,i || E2_I,i) = 512 B
auditor[0..4]           4 x (E1_A,i || E2_A,i) = 512 B   present iff the payment names an auditor (14.3)
total: 1,280 B without auditor, 1,792 B with auditor
```

Any other length MUST revert `BadEncoding`. Implemented and tested in `sik-ce-crypto::types::TransferCiphertexts::from_wire`.

### 3.3 Stage-1 transfer proof wire form (PROVISIONAL, frozen by CE-018)

For `i` in `0..4`: the equation commitments `A_j` as points in the order `[A_C, A_Ds, A_Dr, A_E1I, A_E2I, (A_E1A, A_E2A)]`; then for `i` in `0..4`: the responses `[z_v, z_r, z_rho, (z_sig)]` as scalars. Length 1,664 B without auditor, 2,304 B with. The verifier derives the challenge itself; it is not transmitted.

### 3.4 Contract types (XDR-encoded where passed as `data: Bytes`)

```rust
InitParams { admin, issuer, underlying: Address, issuer_key: BytesN<64>,
             max_pending_credits: u32, max_total_wrapped: i128,
             unwrap_window_ledgers: u32, max_unwrap_per_window: i128,
             large_unwrap_threshold: i128, large_unwrap_delay_ledgers: u32,
             key_activation_delay_ledgers: u32, clawback_enabled: bool }

AccountState { key: BytesN<64>, available: Bytes /*128*/, pending: Bytes /*512*/,
               pending_public: u64, pending_credits: u32, version: u32,
               balance_hint: Bytes /*36*/, frozen: bool }

TransferPayload { ciphertexts: Bytes /*1280|1792*/, proof: Bytes /*1664|2304*/,
                  range_proof: Bytes /*empty in mode 0*/, from_version: u32,
                  issuer_epoch: u32, auditor_epoch: u32 /*0 = none*/,
                  valid_until_ledger: u32, new_sender_hint: Bytes /*36*/,
                  auditor: Option<Address> /*version 2, section 14.3*/ }

UnwrapPayload { from_version: u32, valid_until_ledger: u32,
                new_hint: Bytes /*36*/, range_proof: Bytes /*empty in mode 0*/ }

AuditorKeyInfo { epoch: u32, key: BytesN<64>, activate_at_ledger: u32 }
IssuerKeyInfo  { epoch: u32, key: BytesN<64> }
OperatorGrant  { live_until_ledger: u32 }
UnwrapRequest  { from, to: Address, amount: i128, executable_at_ledger: u32, data_hash: BytesN<32> }
```

Canonical XDR rule: `contracttype` structs serialise as `ScMap` with sorted field-name keys (host-enforced), so a payload has exactly one valid byte encoding (OZ relies on the same property [P: `docs/protocol/interface.md`]). The contract MUST reject payloads that fail to decode and MUST reject trailing bytes.

## 4. State layout

| Storage | Key | Value | Notes |
|---|---|---|---|
| Instance | `Config` | `InitParams` (minus fields marked mutable) | TTL extended on every call |
| Instance | `RangeMode` | `u32` | monotone non-decreasing |
| Instance | `RangeVerifier` | `Option<Address>` | set with mode >= 1 |
| Instance | `Paused` | `bool` | |
| Instance | `TotalWrapped` | `i128` | `0 <= x <= max_total_wrapped < 2^64` |
| Instance | `IssuerKey` | `IssuerKeyInfo` and optional pending | |
| Instance | `AuditorKey` | `Option<AuditorKeyInfo>` and optional pending | |
| Instance | `UnwrapWindow` | `{window_start_ledger: u32, total: i128}` | velocity counter |
| Instance | `LogHead` | `BytesN<32>` | |
| Instance | `NextUnwrapRequestId` | `u32` | |
| Persistent | `Account(Address)` | `AccountState` | about 800 B; TTL extended on every touch to `max_entry_ttl` |
| Persistent | `Operator(Address, Address)` | `OperatorGrant` | |
| Persistent | `UnwrapRequest(u32)` | `UnwrapRequest` | |

Mainnet TTL parameters: `max_entry_ttl` 3,110,400 ledgers, `min_persistent_ttl` 2,073,600 [P: network settings 2026-10-31]. Entry size limit 65,536 B and key size limit 250 B hold with large margins.

A newly registered account has `available` and `pending` set to all-zero ciphertexts (identity points, a valid encoding of the zero ciphertext), `version = 0`, `pending_public = 0`, `pending_credits = 0`.

## 5. Operation semantics

Common preconditions (referred to as **PRE**): the contract is initialised (`NotInitialized`); not paused where the table says so (`Paused`); amounts are in range (`AmountInvalid`); every address that must be registered is (`AccountNotRegistered`); frozen accounts neither send nor receive (`AccountFrozen`), except that they may `merge`.

Cost-of-failure ordering (normative for DoS resistance): cheap checks (flags, lengths, versions, deadlines) first; then `require_auth` of the sender/operator and the issuer; then the sigma proof (the expensive step); then state mutation. An unattested payload MUST NOT reach the MSM.

### 5.1 `__constructor(params)`

* Validates: `0 < max_pending_credits <= 65_535`; `0 < max_total_wrapped < 2^64`; `issuer_key` is a well-formed, non-identity, on-curve point; `key_activation_delay_ledgers >= 17_280` (about 1 day at 5 s) [E] unless the deployment is a test.
* Reads `name`, `symbol`, `decimals` from `underlying` and stores them.
* Sets `RangeMode = 0`, `IssuerKey.epoch = 1`, no auditor, `Paused = false`.
* Reverts `AlreadyInitialized` on a second call (Soroban constructors run once; checked anyway).

### 5.2 `register_key(account, key, pok)`

1. `account.require_auth()`; `I` over context op `REGISTER` (policy: only issuer-approved accounts may hold, the DTC-style "registered wallets only" rule [N: `docs/ARCHITECTURE.md`]).
2. Revert `AlreadyRegistered` if an entry exists (single use, prevents a third party from binding a key to someone else's account; same rule as OZ [P]).
3. `key` well-formed, non-identity, on curve.
4. Verify the Schnorr proof of knowledge `pok` (domain `KeyPok`, context = contract, network, account, key).
5. Store zero state. Emit `KeyRegistered`.

### 5.3 `rotate_key(account, new_key, data)`

Requires `account` and `I` (op `ROTATE`). Reverts `PendingNotEmpty` unless `pending_credits == 0` and `pending_public == 0` and the pending limbs are zero. `data` = new `available` ciphertext under `new_key`, PoK of the new key, equality proof old-to-new (domain `KeyRotation`), and a new hint. On success replaces `key`, `available`, `balance_hint`, increments `version`. PROVISIONAL statement, CE-020.

### 5.4 `wrap(from, to, amount)`

PRE; `from.require_auth()`; `to` registered and not frozen; `1 <= amount < 2^64`; `total_wrapped + amount <= max_total_wrapped` (`PoolCapExceeded`).
Effects: measure the contract's underlying balance, `underlying.transfer(from, this, amount)`, verify the balance rose by exactly `amount` (else `AmountInvalid`: fee-on-transfer tokens are not supported); `to.pending_public += amount` (checked, `u64`); `total_wrapped += amount`. `pending_credits` is **not** incremented (the public part carries no limb growth). No ciphertext arithmetic, no issuer authorisation (the issuer's veto is registration and freeze). Emit `Wrapped(from, to, amount)`.

### 5.5 `unwrap(from, to, amount, data)`

PRE; `from.require_auth()`; `I` over op `UNWRAP` including `amount`; decode `UnwrapPayload`; `valid_until_ledger >= now` (`DeadlineExpired`); `from_version == state.version` (`StaleVersion`); `1 <= amount < 2^64`; `amount <= total_wrapped` (`InsufficientPool`).
Mode checks: mode 0 requires empty `range_proof`; modes 1 and 2 require a valid stage-2 `range_proof` (not implemented in v0; see CRYPTO-SPEC.md 10).
Velocity: section 6.2. If `large_unwrap_threshold != 0 && amount >= large_unwrap_threshold` revert `DelayedPathRequired` (use 6.3).
Effects: `available.C := available.C - amount*G` (one `g1_mul` and one `g1_add`; `available.D` unchanged); `version += 1`; `balance_hint := new_hint`; `total_wrapped -= amount`; `underlying.transfer(this, to, amount)`. Emit `Unwrapped`.
Note: in stage 1 *nothing on-chain proves* `available >= amount`. The issuer attests it from its shadow ledger. If the attestation is wrong the account's `available` plaintext becomes negative (mod `r`, an astronomically large value) and the account is bricked while the pool pays out: this is the stage-1 inflation risk, bounded by section 6.

### 5.6 `merge(account, new_hint)`

Allowed while paused; allowed while frozen. `account.require_auth()`. Effects:

```
available.C += pending_public*G + sum_i 2^(16 i) * pending[i].C
available.D +=                    sum_i 2^(16 i) * pending[i].D
pending := zero ; pending_public := 0 ; pending_credits := 0
version += 1 ; balance_hint := new_hint
```

Two MSMs of at most six points (modelled 7.2M CPU). No proof, no issuer authorisation: the operation is a public homomorphic sum of ciphertexts already validated at receipt. Overflow of the 64-bit range is excluded by the pool cap (`total_wrapped < 2^64`) plus the issuer's per-credit validity.

### 5.7 `confidential_transfer(from, to, data)`

PRE (`from != to` else `SelfTransfer`; both registered; neither frozen); `from.require_auth()`.
Decode `TransferPayload` and check, in order, each with its error: length of `ciphertexts` is 1,280 or 1,792 and equals the length implied by the active auditor channel (`BadEncoding`); `valid_until_ledger >= now` (`DeadlineExpired`); `from_version == sender.version` (`StaleVersion`); `issuer_epoch == IssuerKey.epoch` (`IssuerEpochMismatch`); `auditor_epoch == active auditor epoch or 0 if none` (`AuditorEpochMismatch`; in interface version 2 the payment's own auditor decides and a mismatch is `BadEncoding`, section 14.3); mode 0 implies empty `range_proof` (`RangeModeViolation`); receiver `pending_credits < max_pending_credits` (`PendingFull`).
Then: compute `context_hash` (section 7); `I` over it (`AttestationMissing` on absence is a host auth failure); parse the bundle (`NonCanonicalPoint`, `PointNotOnCurve`); verify the sigma proof against the statement of CRYPTO-SPEC.md 6.1 (`ProofInvalid`); mode >= 1: verify `range_proof` through `RangeVerifier` (`ProofInvalid`).
Effects:

```
sender.available.C -= sum_i 2^(16 i) * C_i          sender.available.D -= sum_i 2^(16 i) * Ds_i
receiver.pending[i] += (C_i, Dr_i)  for i in 0..4   receiver.pending_credits += 1
sender.version += 1 ; sender.balance_hint := new_sender_hint
log_head := H(LogChain, log_head, H(envelope))
```

Emit `ConfidentialTransfer` carrying the full `ciphertexts`. Modelled cost 23M to 28M CPU (cost model), dominated by one 45- or 62-point MSM.

### 5.8 `confidential_transfer_from(operator, from, to, data)`

As 5.7 with these differences: `operator.require_auth()` instead of `from.require_auth()`; `Operator(from, operator)` MUST exist and `now <= live_until_ledger` (`NotOperator`, `OperatorExpired`); the context hash includes `operator`; reverts `FeatureDisabled` when `RangeMode != 0` (the stage-2 obstacle, CE-009). The cap on an operator's total or per-transfer amount is **issuer policy, not on-chain**, because amounts are encrypted. This is a real difference from ERC-7984's `setOperator`, which is also unbounded in amount.

### 5.9 Oversight keys

* `schedule_auditor_key(key, activate_at_ledger, pok)`: admin. `activate_at_ledger >= now + key_activation_delay_ledgers` (`ActivationTooSoon`). `key = None` schedules removal of the auditor channel. Allowed only if no key is already pending. Verifies a Schnorr PoK for `Some(key)`. New `epoch = current + 1` (epochs are never reused; auditor "none" is epoch value 0 in payloads but the stored epoch counter keeps increasing). Emits `AuditorKeyScheduled`.
* Activation is lazy: the first call at or after `activate_at_ledger` promotes the pending key. In-flight payloads built for the old epoch revert `AuditorEpochMismatch`; wallets SHOULD read `pending_auditor_key()` and avoid building across the activation ledger.
* `schedule_issuer_key`: same shape, authorised by admin **and** issuer; the previous key is retained by the issuer off-chain to read history.
* Forward-only: new keys apply to ciphertexts created after activation. There is no on-chain re-encryption of history (that is XLS-99's mirror problem; deliberately absent in v0, CRYPTO-SPEC.md 5.2).

### 5.10 `set_range_mode(mode, range_verifier)`

Admin. `mode >= current` (`InvalidModeTransition`). Modes >= 1 require a `range_verifier` address; the verifier is write-once per mode. Emits `RangeModeChanged`. The contract has no upgrade entry point in v0; changing verifier code requires a new deployment and holder migration through unwrap/wrap.

### 5.11 Freeze and clawback

* `set_frozen(account, frozen)`: issuer. A frozen account cannot send (transfer, unwrap, request_unwrap) or receive (transfer, wrap to it); it can `merge`, `revoke_operator`, and be read.
* `clawback(account, amount, destination, data)`: reverts `FeatureDisabled` unless `clawback_enabled`; issuer and `I` (op `CLAWBACK`, amount included); debits `available.C` by `amount*G`; pays `destination`; `total_wrapped -= amount`. Equivalent to a forced unwrap with the same stage-1 trust caveat. **G-LEGAL**: enabling it is a deployment decision for counsel, default off.

## 6. Invariants, caps and velocity

### 6.1 Invariants (MUST hold after every successful call)

| Id | Statement | Checkable on-chain? |
|---|---|---|
| I1 | `underlying.balance(this) >= TotalWrapped` | yes (callable by monitors; may exceed it by donations) |
| I2 | `TotalWrapped = sum wraps - sum unwraps - sum clawbacks`, and `0 <= TotalWrapped <= max_total_wrapped < 2^64` | yes |
| I3 | For each account, `version` never decreases; any change to `available` increments it | yes |
| I4 | `RangeMode` and every key `epoch` never decrease | yes |
| I5 | `pending_credits <= max_pending_credits` | yes |
| I6 | While paused only `merge`, `revoke_operator`, `cancel_unwrap`, `set_paused`, `set_frozen`, `extend_ttl` and views succeed | yes |
| I7 | Every point stored in state or emitted was well-formed, canonical, and (if user-supplied) non-identity and on curve | yes |
| I8 | **Sum over accounts of plaintext `available + pending + pending_public` equals `TotalWrapped`** | **no, stage 1**: only the issuer's shadow ledger can check it. Stage 2 makes a violation impossible except by verifier bugs |
| I9 | No state change occurs on a reverted call | Soroban semantics |

### 6.2 Velocity cap

`UnwrapWindow` tracks unwrapped amounts per window of `unwrap_window_ledgers`. If `window_start + unwrap_window_ledgers <= now`, reset. Revert `VelocityCapExceeded` if `total + amount > max_unwrap_per_window`. With `unwrap_window_ledgers == 0` the cap is disabled (testnet only; any value-bearing deployment MUST enable it: G-VALUE).

### 6.3 Large-unwrap delay

If `large_unwrap_threshold != 0` and `amount >= threshold`: `request_unwrap` (same checks and attestation as `unwrap`, same velocity accounting reserved at request time) stores an `UnwrapRequest` with `executable_at_ledger = now + large_unwrap_delay_ledgers` and does **not** move funds or debit the balance; `execute_unwrap(id)` after `executable_at_ledger` re-checks version and freeze, debits, pays; the admin can `cancel_unwrap(id)` during the delay. Purpose: a compromised issuer key can attest an inflated balance, but the unwrap amount is *public* and delayed, so monitors and the admin have a window. Cost: UX latency for large amounts. Both parameters are deployment-chosen; defaults in tests are 50,000 and 720 ledgers (about 1 hour).

### 6.4 Caps for any value-bearing deployment (G-VALUE)

`max_total_wrapped` MUST be set (it is mandatory in `InitParams`). Choosing it, enabling velocity and delay, and the written user approval are outside agents' authority.

## 7. Context hash and issuer attestation

```
context_hash = SHA-256(
    field("tag",         "SIK-CE/v1/attest/context")
 || field("contract",    XDR(ScAddress(this_contract)))
 || field("network",     env.ledger().network_id())            // 32 bytes
 || field("op",          u8: 0 REGISTER, 1 TRANSFER, 2 TRANSFER_FROM, 3 UNWRAP,
                              4 CLAWBACK, 5 ROTATE, 6 REQUEST_UNWRAP)
 || field("from",        XDR(ScAddress(from or account)))
 || field("to",          XDR(ScAddress(to)) or "")
 || field("operator",    XDR(ScAddress(operator)) or "")
 || field("from_version",u32)
 || field("issuer_epoch",u32) || field("auditor_epoch", u32)
 || field("range_mode",  u8)
 || field("valid_until", u32)
 || field("ct_hash",     SHA-256(ciphertexts or rotation blob or "" ))
 || field("amount",      i128, 16 bytes; 0 where not applicable)
)
field(name, bytes) = u8(len(name)) || name || u32(len(bytes)) || bytes
```

The sigma proof's own transcript absorbs `context_hash` (CRYPTO-SPEC.md rule T3), so the proof cannot be moved to another context. Enforcement: `issuer.require_auth_for_args(vec![context_hash.into_val(env)])` inside the entry point being executed. This yields: nonce-based single use, expiry through the auth entry's `signature_expiration_ledger`, multisig/smart-account support, and no custom signature verification. PROVISIONAL: CE-007 verifies that issuer-signed auth entries compose with user-built transactions (simulation, footprint, expiry); if not, the fallback is an ed25519 signature over `context_hash` verified in-contract.

Issuer service requirements (reference tooling only, CE-032; the issuer runs it): re-verify the sigma proof, decrypt its channel, check per-limb range, sufficiency, policy and caps, then sign. It MUST NOT sign a hash it cannot reproduce from the bytes it was shown.

## 8. Events

Emitted with `#[contractevent]` (soroban-sdk 25). Per-tx event bytes are capped at 16,384 on mainnet; the largest event here is `ConfidentialTransfer` (about 1.9 KB). Event data is not state: consumers MUST NOT treat the RPC as an archive.

### 8.1 Event table

| Event | Topics | Data |
|---|---|---|
| `KeyRegistered` | `account` | `key` |
| `Wrapped` | `from`, `to` | `amount` |
| `Unwrapped` | `from`, `to` | `amount` |
| `Merged` | `account` | `version` |
| `ConfidentialTransfer` | `from`, `to` | `ciphertexts`, `from_version`, `issuer_epoch`, `auditor_epoch`, `log_head` |
| `OperatorSet` | `account`, `operator` | `live_until_ledger` |
| `AuditorKeyScheduled` | none | `epoch`, `activate_at_ledger` |
| `RangeModeChanged` | none | `mode` |

Skeleton defines these eight. The implementation tickets add `KeyRotated`, `IssuerKeyScheduled`, `Frozen`, `Clawback`, `UnwrapRequested`, `UnwrapExecuted`, `UnwrapCancelled`, `Paused`.

### 8.2 `log_head`

`log_head' = SHA-256(DomainTag::LogChain || log_head || SHA-256(envelope))`, with `envelope = op:u8 || XDR(from) || XDR(to) || ct_hash(32) || from_version:u32`, updated on every operation that emits ciphertexts. An archive that replays events and recomputes the chain proves it missed nothing. PROVISIONAL (CE-023).

## 9. Error codes

Numbers are stable API. The authoritative list is `crates/sik-ce-contract/src/errors.rs` and a test enforces uniqueness.

| Code | Name | Meaning |
|---|---|---|
| 1 | NotInitialized | |
| 2 | AlreadyInitialized | |
| 3 | Unauthorized | Caller lacks role |
| 4 | Paused | |
| 5 | FeatureDisabled | |
| 100 | BadEncoding | Wrong length, undecodable payload, trailing bytes |
| 101 | NonCanonicalScalar | `>= r` |
| 102 | NonCanonicalPoint | `>= p`, flags set, wrong length |
| 103 | PointNotOnCurve | |
| 200 | ProofInvalid | Sigma or range proof |
| 201 | AttestationMissing | Issuer authorisation not supplied |
| 202 | StaleVersion | |
| 203 | RangeModeViolation | |
| 204 | DeadlineExpired | |
| 205 | AuditorEpochMismatch | |
| 206 | IssuerEpochMismatch | |
| 300 | AccountNotRegistered | |
| 301 | AlreadyRegistered | |
| 302 | PendingFull | |
| 303 | PendingNotEmpty | |
| 304 | InsufficientPool | |
| 305 | AmountInvalid | Negative, zero where forbidden, `>= 2^64`, or fee-on-transfer mismatch |
| 306 | SelfTransfer | |
| 400 | AccountFrozen | |
| 401 | NotOperator | |
| 402 | OperatorExpired | |
| 403 | PolicyDenied | |
| 404 | InvalidModeTransition | |
| 500 | PoolCapExceeded | |
| 501 | VelocityCapExceeded | |
| 502 | DelayedPathRequired | |
| 503 | UnwrapNotReady | |
| 504 | UnwrapRequestNotFound | |
| 505 | ActivationTooSoon | |

## 10. Compatibility

### 10.1 SEP-41

Compatible: `name()`, `symbol()`, `decimals()` with the underlying token's values; `Wrapped`/`Unwrapped` events carry public amounts; the underlying token itself remains a normal SEP-41 token, SAC or contract.
Deliberately incompatible: `balance(id)`, `transfer`, `approve`, `allowance`, `transfer_from`, `burn`, `burn_from` are **absent**. A function named `balance` returning anything but the true balance would mislead wallets; returning the true balance would defeat the product. Wallets that probe SEP-41 will fail visibly (missing function) rather than show a wrong number. The same choice is made by ERC-7984, which does not implement ERC-20 [P: ERC-7984 Draft via survey]. Explorers will show `Wrapped`/`Unwrapped` but not confidential amounts.

### 10.2 OpenZeppelin `stellar-confidential` (read-only check, 2026-10-31)

OZ's token (stellar-contracts v0.8.0, released 2026-10-20, MIT, audited by OZ with 0 critical and 0 high findings; SDK and selective-disclosure tooling explicitly unaudited [P: README, release page via `notes/zk_verifier_deep_dive.md`]) is the nearest neighbour. **We do not duplicate it.** It is a circuit-based design (Noir, UltraHonk, Pedersen on Grumpkin); this project is a sigma-proof design with an explicit issuer trust assumption. They are different products for different trust models, and they can coexist on one network.

| Aspect | OZ `stellar-confidential` v0.8.0 | This project |
|---|---|---|
| Balance object | One unchunked Pedersen commitment on Grumpkin, range `[0, 2^127)`, enforced in circuits | Twisted ElGamal on BN254 G1, 64-bit through 16-bit limbs |
| Proof system | Noir circuits, UltraHonk, Nethermind Soroban verifier; Aztec Ignition SRS | AND-composed sigma proofs on host MSM; no circuits, no SRS, no ceremony |
| Validity (range, affordability) | In circuits | **Issuer co-signature in stage 1**; BP-style range proofs in stage 2 (gated) |
| Zero knowledge today | **Not on-chain**: verifier is non-ZK flavour; audit finding CR-03 shows spending-key recovery after about 700 proofs; mitigation closes one channel only [P] | Sigma proofs designed to be simulatable, **unreviewed**; no ZK claim (G-ZK) |
| Hidden from issuer | n/a (issuer is a token admin) | **No** in stage 1 |
| Auditor model | `auditor_id` per account in a registry; two auditors per transfer (sender's, recipient's); versioned optional | One issuer channel and one optional auditor channel (interface version 2: an auditor the payer names per payment, section 14; the global key with epochs is not built); threshold custody as a library |
| Delegation | Capped, time-limited spender with allowance escrow (`set_spender`, `confidential_transfer_from`) | Operator grant (stage 1 only); stage 2 design open (CE-009) |
| Compliance | Hooks: freeze, SAC `authorized()` passthrough, external policy, clawback proved by the auditor | Issuer co-signature on every state change except merge/wrap; freeze; optional clawback |
| Decryption | ECDH-derived masks, Poseidon2 sponge | Baby-step giant-step on exponent ElGamal |
| Wrapper over SEP-41 | Yes (`deposit`/`withdraw`) | Yes (`wrap`/`unwrap`) |
| Interface names | `register`, `deposit`, `merge`, `withdraw`, `confidential_transfer`, `confidential_transfer_from`, `set_spender`, `revoke_spender` | `register_key`, `wrap`, `merge`, `unwrap`, `confidential_transfer`, `confidential_transfer_from`, `set_operator`, `revoke_operator`. Names align where semantics match |
| Status | Audited contracts, testnet, mainnet-ready per OZ; privacy claims unsafe | Scaffold only |
| Licence | MIT | Apache-2.0 (no OZ code copied; G-LICENCE) |

Why this exists anyway: (1) a regulated issuer that is already the operator, freezer and clawback authority can pilot amount-hiding-from-the-public **now**, without waiting for a ZK-flavour verifier to be merged and audited (SDF's stated ask: pick a jurisdiction and "go be the operator" [N]); (2) no dependency on Nethermind's verifier or OZ's circuits; (3) a transparent-setup upgrade path (stage 2); (4) the threshold-auditor and scoped-disclosure library is useful to either token.

What would end the case for this project: OZ's token adopts an audited ZK-flavour verifier and the issuer-trusting variant offers nothing the OZ variant with an issuer-controlled auditor cannot. That re-evaluation is a scheduled decision point (BUILD-PLAN.md M2).

Wallet interoperability: the commitment scheme differs from OZ's (BN254 G1 vs Grumpkin), so OZ's SDK does not carry over [I: survey section 4].

## 11. Versioning

`version()` returns the interface version (currently 2; section 14). Any change to function signatures, error codes, event shapes, wire forms or domain tags increments it. Contracts are not upgradeable in v0. Proof-system or key changes happen by deploying a new contract and migrating through `unwrap`/`wrap`.

## 12. Out of scope

Anonymity, mixers, shielded pools, relayers that obscure the payer, stealth addresses; hiding wrap/unwrap amounts or total supply; hiding amounts from the issuer; zero-knowledge validity; post-quantum security; confidential supply; transfer fees; hosting any service (auditor console, decrypted data, case management); key custody; a UI; an indexer (OZ's `indexer.md` and community implementations exist [N]); a wallet SDK (the library crates here are building blocks); cross-chain bridging; DvP/atomic settlement (a later brief); any mainnet deployment.

## 13. As implemented in the MVP build (2026-11-08)

This section freezes the choices the stage-1 MVP build made where sections 2 to 8 left them open. It does not widen scope; everything not listed here behaves as specified above or reverts `FeatureDisabled` (5).

| Item | Implemented as | Ticket |
|---|---|---|
| Address encoding in hashes | `XDR(ScVal::Address)` bytes (what `Address::to_xdr` returns), for `contract`, `from`, `to` | CE-022 |
| `register_key` context | op `REGISTER`, `from = account`, `to = ""`, `from_version = 0`, `valid_until = 0`, `ct_hash = SHA-256(key)`, `amount = 0`. The key PoK statement absorbs this same hash | CE-020, CE-022 |
| `unwrap` context | op `UNWRAP`, `ct_hash = SHA-256("")`, `amount` = the public amount | CE-022 |
| Transfer proof wire form (3.3) | frozen at 1,664 B, no auditor: per limb `[A_C, A_Ds, A_Dr, A_E1I, A_E2I]`, then per limb `[z_v, z_r, z_rho]` | CE-018 |
| Transfer transcript | `TransferValidityStatement::FIELDS` (12 fields, `sik-ce-crypto::sigma`), then `proof_commitments` before `e`, then `proof_responses` before `omega`; batching weights `omega^j` | CE-013, CE-019 |
| Key PoK | Schnorr on `P = u*H`, wire `A || z` (96 B), challenge over `KeyPokStatement` then `pok_commitment` | CE-020 |
| `ConfidentialTransfer.from_version` | the version the payload was bound to (equal to the context-hash field), so archives can recompute the context hash and the log chain from events | CE-023 |
| Payload decoding | strict: undecodable XDR or bytes that do not re-encode identically (trailing bytes, non-canonical map) revert `BadEncoding` | CE-014 |
| Balance hint | stored unverified; must be empty or 36 B (`BadEncoding` otherwise); no AEAD scheme in this build | CE-006 |
| Identity points | user-supplied identity points revert `PointNotOnCurve` (rule T7) | CE-019 |
| Constructor | additionally reverts `FeatureDisabled` if `clawback_enabled` or `large_unwrap_threshold != 0` (delayed path and clawback are not built) and `ActivationTooSoon` if `key_activation_delay_ledgers < 17,280` | CE-021, CE-026 |
| Velocity cap (6.2) | implemented | CE-026 |
| Not built, revert `FeatureDisabled` | `rotate_key`, `request_unwrap`, `execute_unwrap`, `cancel_unwrap`, `confidential_transfer_from`, `set_operator`, `revoke_operator`, `schedule_auditor_key`, `schedule_issuer_key`, `clawback`, `set_range_mode(mode >= 1)` | CE-020, CE-024, CE-025, CE-026 |
| Views without state in this build | `is_operator` returns `false`; `auditor_key` and `pending_auditor_key` return `None` | CE-024, CE-025 |
| Events not emitted yet | `OperatorSet`, `AuditorKeyScheduled`, `RangeModeChanged` (their operations are not built); `Frozen`/`Paused` events not added | CE-024 to CE-026 |

## 14. Interface version 2: payer-chosen auditor (approved 2026-12-27; built, not reviewed by an outside cryptographer)

Ticket CSK-006. Where this section and an earlier one differ, this section applies to interface version 2. The contract-wide auditor key of 5.9 stays unbuilt (`FeatureDisabled`).

### 14.1 State

| Tier | Key | Value |
|---|---|---|
| Persistent | `Auditor(auditor)` | `AuditorInfo { key: BytesN<64>, registered_at_ledger: u32 }` |
| Persistent | `AuditorGrant(account, auditor)` | `u32`, ledger of the grant |

### 14.2 Functions

* `register_auditor(auditor, key, pok)`: not paused; `auditor.require_auth()`; reverts `AuditorAlreadyRegistered` if an entry exists. `key = x_A*G`, not the identity. `pok` is a 96-byte Schnorr proof of knowledge of `x_A` in base `G`, domain tag `SIK-CE/v1/sigma/auditor-key-pok`, over the context hash with op `AUDITOR_REGISTER` (7), `from = auditor`, `to = ""`, versions, epochs and `valid_until` 0, `ct_hash = SHA-256(key)`, `amount = 0`. No issuer approval: registering gives no access. Emits `AuditorRegistered { auditor, key }`.
* `grant_auditor(account, auditor)`: not paused; `account.require_auth()`; `account` registered and not frozen (`AccountNotRegistered`, `AccountFrozen`); `auditor` registered (`AuditorNotRegistered`). Granting twice succeeds and keeps the first ledger. Emits `AuditorGranted { account, auditor }`.
* `revoke_auditor(account, auditor)`: allowed while paused or frozen; `account.require_auth()`; reverts `AuditorNotGranted` if there is no grant. Emits `AuditorRevoked { account, auditor }`.
* `auditor_info(auditor) -> Option<AuditorInfo>`, `is_auditor_granted(account, auditor) -> bool`: views.

### 14.3 Transfer

`TransferPayload` gains `auditor: Option<Address>`. The `auditor` key is always present in the payload map, with a void value when no auditor is named; a payload without the key is refused (`BadEncoding`). The auditor, its epoch and the two lengths must agree, else `BadEncoding`:

| `auditor` | `auditor_epoch` | `ciphertexts` | `proof` |
|---|---|---|---|
| `None` | 0 | 1,280 B | 1,664 B |
| `Some(a)` | 1 | 1,792 B | 2,304 B |

After the existing cheap checks and before any authorisation: `a` is registered (`AuditorNotRegistered`) and `AuditorGrant(from, a)` exists (`AuditorNotGranted`). The contract reads `P_A` from its own state; it is never taken from the payload. The proof is verified against CRYPTO-SPEC 6.1 with seven equations per limb: wire order as in 3.3, equation order `[C, Ds, Dr, E1I, E2I, E1A, E2A]`, responses `[z_v, z_r, z_rho, z_sig]`, one MSM of 62 points. `ConfidentialTransfer` gains `auditor: Option<Address>` as data; the event leaves the key out when no auditor is named.

### 14.4 Context hash

When `auditor` is present, one field is appended after `amount`: `field("auditor", XDR(ScVal::Address(auditor)))`. When absent, the hash is exactly that of section 7. The two cannot collide: `auditor_epoch` is part of both and differs. The log chain (8.2) is unchanged and does not commit to the auditor's address; the event and the issuer's signed hash do.

### 14.5 Errors

`AuditorNotRegistered` = 600, `AuditorAlreadyRegistered` = 601, `AuditorNotGranted` = 602.

### 14.6 What the auditor learns

The amount of each payment that names it. Not balances, and not payments that name another auditor or none. Which auditor a payment names is public. Revoking stops future payments only: an auditor can always open payments that already named it. The issuer still reads every amount.

The auditor can open a payment only if every limb is below 2^16. The proof shows that all copies hold the same limbs, not that they are in range; in stage 1 only the issuer checks the range (CRYPTO-SPEC.md 8). If the issuer approves a payment without that check, the auditor may be unable to open it, and the tools return no amount, exactly as for a wrong key.
