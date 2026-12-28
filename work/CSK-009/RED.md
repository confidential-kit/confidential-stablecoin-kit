<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-009 red run
Test author, 2026-12-28. Node 24.24.0, no network. Nothing under `packages/engine-testnet/pq/` exists yet, and `options.ts` is unchanged.

```
set -o pipefail
node --test packages/engine-testnet/test/pq-issuer.test.ts packages/engine-testnet/test/options-quantum.test.ts
```

Exit code 1. 53 tests: 52 fail, 1 passes.

| File | Tests | Fail | Pass |
|---|---|---|---|
| `test/pq-issuer.test.ts` | 49 | 48 | 1 |
| `test/options-quantum.test.ts` | 4 | 4 | 0 |

## Failing, and why
| Tests | Count | Fails with |
|---|---|---|
| `signIssuerEntry`: the approved call; input not changed; 8 refusals; another key, one bit flipped, another payment's approval | 13 | `ERR_MODULE_NOT_FOUND`: `pq/issuer.ts` |
| `issuerAccountArgs`, `PQ_TESTNET` | 2 | `ERR_MODULE_NOT_FOUND`: `pq/issuer.ts` |
| `checkIssuerRule`: 1 accepted rule, 28 refused | 29 | `ERR_MODULE_NOT_FOUND`: `pq/issuer.ts` |
| `keyDataFor`; published key and signature; `ozDigest` | 3 | `ERR_MODULE_NOT_FOUND`: `pq/mldsa.ts` or `pq/oz.ts` |
| The copied files name their source | 1 | `ENOENT`: `pq/mldsa.ts` |
| `--quantum-issuer` | 4 | `quantumIssuer` is `undefined` (1); `Unknown option '--quantum-issuer'` (3) |

The modules are imported inside each test, so each test fails by itself.

## Passing already
`the digest built in this file matches the published OpenZeppelin 0.8 vector`: checks the test file's own digest code against `pq-kit`'s vector. It does not test the kit.

## Check of the tests themselves
In this run the pq tests stop at the import, so their later checks did not run. To see that they can be met, they were run in a scratch folder against `pq-kit`'s `mldsa.ts` and `oz.ts` and a throwaway stand-in for `issuer.ts` and `options.ts`: 53 of 53 passed, and the types checked. Nine altered stand-ins (no account check, no call check, rule 1, two rules, signing before the check, the 0.7 digest, no signer count, no policy check, expiry 0 taken as none) each made at least two tests fail. The stand-in is not in the kit and was not given to the implementer.

## Conflict to settle before the code
`test/options.test.ts` (existing, unchanged) compares the whole result of `parseOptions` in two tests. With `quantumIssuer: false` in the result, both fail. The contract asks that all existing tests pass. Either those two expectations get the new field, or the interface changes.

## What these tests do not show
- **The seed.** That the runner never writes, logs or records the ML-DSA seed cannot be shown offline by a test of these modules. It needs a reading of `run.ts` and a check of the saved run's output and recording. No test claims it.
- **The chain.** The four on-chain refusals, the rule read back from the contract, the unchanged Wasm hash and the cost need the testnet run. `verifyLocal` is `@noble/post-quantum`, not the verifier contract.
- **The runner's use of the checks.** Nothing here shows that `run.ts` calls `signIssuerEntry` and `checkIssuerRule`.
- **Other credential kinds.** Entries use version 1 address credentials. The newer kinds (CAP-71) are not covered.
- **Where a run is saved** with `--quantum-issuer` and no `--out`: the interface does not say, so it is not tested.
