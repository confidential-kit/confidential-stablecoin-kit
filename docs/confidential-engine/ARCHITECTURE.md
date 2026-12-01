# ARCHITECTURE: confidential-engine

> **DEMO-ONLY. Unaudited. Not zero-knowledge. Stage 1 amounts are visible to the issuer.**

Date: 2026-10-31. Read [CRYPTO-SPEC.md](CRYPTO-SPEC.md) and [SPEC.md](SPEC.md) first; this file maps them onto code and records the structural decisions.

## 1. Modules

```
crates/
  sik-ce-crypto/      no_std. Types, encodings, domain tags, transcript trait, backend traits,
                      statement and verifier interfaces. NO curve arithmetic.
  sik-ce-contract/    Soroban contract (cdylib + lib). Storage, auth, state machine, events.
                      Depends on sik-ce-crypto; will depend on a host backend (CE-015).
  sik-ce-testvectors/ Vector format (serde), loader, checker for implemented kinds, gen stub.
  sik-ce-bench/       STANDALONE workspace (own lockfile, soroban-sdk 29): host-side spike harness.
planned (tickets):
  sik-ce-backend-host   G1/Fr over soroban_sdk::crypto::bn254          (CE-015)
  sik-ce-backend-native G1/Fr over the library chosen in CE-004        (CE-015)
  sik-ce-client         twisted/plain ElGamal, BSGS, prover, wallet     (CE-016..018, CE-033)
  sik-ce-issuer-tool    local shadow ledger + attestation signer        (CE-032)
  independent/          TypeScript independent implementation          (CE-028)
tools/                  Python generators (independent of Rust)
vectors/  schemas/  data/  scripts/
```

Dependency rule: `sik-ce-crypto` depends on nothing (no curve crate); backends implement its traits. The contract never contains a curve library: it calls host functions through the host backend. Off-chain code uses the native backend. A differential test (CE-015) ties the two.

## 2. Data flow, stage 1 transfer

```
holder wallet (sik-ce-client)                 issuer (own infra, sik-ce-issuer-tool)      chain
  build ciphertexts + sigma proof  ----------> verify proof off-chain, decrypt issuer
  (witness never leaves the device)            channel, check limbs/affordability/policy
                                               sign auth entry for context_hash <-----------+
  build tx with sender auth + issuer auth entry --------------------------------------------> contract:
                                                                  cheap checks, from.require_auth,
                                                                  issuer.require_auth_for_args(ctx),
                                                                  sigma proof (one MSM), update
                                                                  balances, emit event
  receiver / issuer / auditor read the event (and archive it) and decrypt their channel
```

The issuer sees the plaintext before the transaction exists; that is the stage-1 trust assumption.

## 3. Decisions

| # | Decision | Reason | Revisit when |
|---|---|---|---|
| D1 | Twisted ElGamal for holders, plain ElGamal for oversight | Shared commitment for a single stage-2 range proof; linear decryption for threshold custody | CE-008 |
| D2 | Issuer co-sign via Soroban `require_auth_for_args` | No custom signature code; nonce, expiry, multisig for free | CE-007 |
| D3 | No upgrade function; mode ratchet only forward | A verifier swap is a trust event; migration by unwrap/wrap | Never in v0 |
| D4 | No SEP-41 `balance`/`transfer` | Misleading either way (SPEC.md 10.1) | Wallet ecosystem asks |
| D5 | Public caps are mandatory constructor parameters | Value is capped (G-VALUE); bounds issuer-key compromise | Audit |
| D6 | Libraries and local tools only; no services | G-LEGAL, ADR-0003 | Counsel |
| D7 | Bench is a separate workspace | `soroban-wasmi` link conflict between SDK 25 and 29 | CE-003 |
| D8 | Proof-of-knowledge and transcript rules mirrored from Solana's failure | The documented failure class | Never relax |
| D9 | No hand-written curve arithmetic anywhere | G-CRYPTO | Never |
| D10 | Non-crypto vectors generated in Python, checked in Rust | Establish independent-implementation habit early | CE-028 |

## 4. Interfaces to other projects

Consumers (by published interface only, `docs/ARCHITECTURE.md` rules): `confidential-viewer` (decodes this contract's events and decrypts holder-side; needs the wire forms in SPEC.md 3 and event table 8, plus the disclosure verifier). No source-level imports. Shared artefacts owned here: the test-vector schema (`schemas/testvector.schema.json`) and the SPEC.md wire forms. Nothing here depends on `zk-diff-harness`, `dtc-kit` or other projects.

## 5. What would change the architecture

* OZ's token gets an audited ZK-flavour verifier: reassess the whole project (BUILD-PLAN M2 decision).
* CE-007 fails: the attestation becomes an in-contract signature check (custom code, more audit surface).
* CE-008 overturns D1: ciphertext layout changes (before any freeze).
* Stage-2 GO: add `sik-ce-range` crate, feature-gated, separate audit scope.
