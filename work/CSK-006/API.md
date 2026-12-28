<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-006 interface (names and signatures only)
Lead, 2026-12-27. Behaviour is in SPEC section 14 and CONTRACT.md. Existing public signatures not listed here do not change.

## sik-ce-crypto
- `domain::DomainTag::AuditorKeyPok` = `"SIK-CE/v1/sigma/auditor-key-pok"`; `ALL` becomes 13.
- `context::AttestOp::AuditorRegister = 7`.
- `context::AttestationContext` gains `auditor: &'a [u8]` (XDR of the address, or empty). `context_hash` returns `Err(CryptoError::FeatureUnsupported)` unless `auditor.is_empty() == (auditor_epoch == 0)`. Field appended last, only when non-empty.
- `sigma`: `EQS_PER_LIMB_AUDITED = 7`, `RESPONSES_PER_LIMB_AUDITED = 4`, `TRANSFER_PROOF_A_LEN_AUDITED = 1792`, `TRANSFER_PROOF_LEN_AUDITED = 2304`, `TRANSFER_MSM_POINTS_AUDITED = 62`.
- `sigma::verify_transfer_validity`: same signature. Handles both shapes. `Err(FeatureUnsupported)` when exactly one of `context.auditor_key` / `ciphertexts.auditor` is present; `Err(BadLength)` when the proof length does not match the shape.
- `sigma::AuditorKeyPokStatement<'a> { context_hash: &'a [u8; 32], key: &'a G1Point }`, `sigma::auditor_key_pok_challenge(b, &st, &a)`, `sigma::verify_auditor_key_pok(b, &st, proof: &[u8])`. Same shapes as the holder versions; base `GEN_G`; statement fields `context_hash, generator_g, key`.

## sik-ce-client
- `keys::AuditorKey`: `generate()`, `from_secret(&Scalar)`, `secret()`, `public()`, `mul_e1(&G1Point)`, `prove_pok(&[u8; 32]) -> Result<[u8; KEY_POK_LEN], CryptoError>`. `Debug` prints `AuditorKey(<secret>)`; wiped on drop; not `Clone`.
- `transfer::prove_transfer_audited(context_for_bundle, sender_key, receiver_key, issuer_key, auditor_key, amount) -> Result<ProvenTransfer, CryptoError>`.
- `transfer::auditor_decrypt_transfer(&AuditorKey, &TransferCiphertexts, &Bsgs) -> Result<Option<u64>, CryptoError>`: `Ok(None)` when a limb is out of range (wrong key, or a payment the issuer should have refused); `Err(FeatureUnsupported)` when there is no auditor copy.
- `issuer::check_transfer_audited(...)`: arguments of `check_transfer` plus a last `auditor_key: Option<&G1Point>`.
- `ce` tool: `keygen` accepts kind `auditor`; new `auditor-register` and `auditor-decrypt`; `transfer` and `issuer-check` accept optional `auditor_key` and `ctx.auditor`.

## sik-ce-contract
Functions, storage, payload field, event fields and error codes exactly as SPEC 14. `INTERFACE_VERSION = 2`. View return type `AuditorInfo { key: BytesN<64>, registered_at_ledger: u32 }`. Argument order as in SPEC 14.2.

## sik-ce-web (new crate, `crates/ce-web`, `cdylib` + `rlib`)
- `open_payment(secret: &[u8; 32], ciphertexts: &[u8]) -> Result<Option<u64>, CryptoError>`: safe function used by tests and by the browser exports. Wipes nothing it does not own; its own parsed copy and key are overwritten, best effort; stack copies can remain (RISKS R22).
- Browser exports: `ce_alloc(len) -> ptr`, `ce_free(ptr, len)`, `ce_open_payment(secret_ptr, ct_ptr, ct_len, out_ptr) -> i32`: 0 = opened, amount written as 8 little-endian bytes; 1 = this key does not open it, or a part of the amount is out of range; 2 = bad input.
- `getrandom` `custom` feature with nothing registered: code that asks for randomness does not link. Only for `wasm32-unknown-unknown`; native builds keep the operating system source.
