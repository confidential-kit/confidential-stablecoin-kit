<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-009 interface (names and signatures only)
Folder `packages/engine-testnet/pq/`. Imports from tests: `../pq/issuer.ts`, `../pq/mldsa.ts`, `../pq/oz.ts`.

- `pq/mldsa.ts`, `pq/oz.ts`: copied from `pq-kit` commit `76bb8ef`, with a header naming the source. Same exported names: `SoftwareMlDsaSigner`, `keyDataFor`, `sigDataFor`, `verifyLocal`, `ALGS`; `ozDigest`, `mlDsaExternal`, `externalSignerScVal`, `signSmartAccountEntry`, `ExternalSigner`.
- `pq/issuer.ts`:
  - `PQ_TESTNET: { accountWasmSha256: string; verifierWasmSha256: string; verifier: string }`
  - `signIssuerEntry(entry, want: ExpectedCall, signer: ExternalSigner, o: { account: string; validUntilLedger: number; networkPassphrase: string }): Promise<xdr.SorobanAuthorizationEntry>`: throws `refusing to sign: …` unless the entry is for `account` and asks for exactly `want` (`checkAuthEntry`); then signs for context rule 0. Nothing is signed when it throws.
  - `issuerAccountArgs(signer: { verifier: string; keyData: Uint8Array }): xdr.ScVal[]`: constructor arguments (name, one external signer, no policies).
  - `checkIssuerRule(rule: unknown, expected: { verifier: string; keyData: Uint8Array }): void`: takes the native value of `get_context_rule(0)`; throws unless it is the Default rule, without expiry or policies, and its only signer is `expected`.
- `options.ts`: `RunOptions.quantumIssuer: boolean`, from `--quantum-issuer`, default false.
- `auth-check.ts`: unchanged. `net.ts`: gained `land` (see CONTRACT, decisions after the reviews).

On-chain refusals (another ML-DSA key; flipped signature bit; approval of another payment's hash; ed25519 signature) are steps of the testnet run, active only with `--quantum-issuer`; each must end `FAILED` on the ledger with an `Error(...)` code fixed in the runner.

Added by the Lead after RED: `scripts/demo.mjs` accepts `--quantum-issuer` (not together with `--recorded`). A run records `issuer_approval: { signature: 'ed25519' | 'ML-DSA-65', account, verifier?, account_wasm_sha256?, key_commitment? }`; older recordings without the field are read as ed25519.
