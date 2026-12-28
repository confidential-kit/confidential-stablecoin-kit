# Testnet captures

<!-- SPDX-License-Identifier: Apache-2.0 -->

Real, read-only captures of OpenZeppelin `stellar-confidential` token events from the public testnet RPC (`https://soroban-testnet.stellar.org`). Each `<label>.eventlog.json` is a `cvw-event-log/1` document. Each `<label>.provenance.json` records the following: RPC URL, `getHealth` at capture time, requested range, first and last event ledger, capture time, event-log digest, the contract's wasm hash and instance addresses, and the underlying token's symbol and decimals (read by simulation, never submitted).

| Label | Contract | Underlying | Events (raw / decoded) | Ledgers | Captured |
|---|---|---|---|---|---|
| token-cceb | `CCEBMJKQ…JGLK` | XLM (native SAC) | 15 / 10 | 5,522,080 to 5,522,100 | 2026-11-08 |
| token-ccw2 | `CCW2HZS5…2KBK` | USDC (testnet SAC `CAQCFVLO…RCJU`) | 37 / 33 | 5,521,283 to 5,545,642 | 2026-11-08 |
| token-camd | `CAMDDXPE…D4PX` | XLM | 62 / 57 | 5,572,836 to 5,573,103 | 2026-11-08 |
| token-cbpo | `CBPOETC6…S6Y6` | XLM | 771 / 766 | 5,574,722 to 5,577,329 | 2026-11-08 |

These are third-party deployments, found by scanning `getEvents` for the `merge` symbol and then tallying each candidate's event symbols [P 2026-11-08]. Every log starts with the token's constructor-time config events, so it covers the token's whole history. The skipped events are those config events. No keys exist in this data, and no holder's key is known to this project.

**Retention:** testnet RPC keeps about 120,960 ledgers (about 7 days). At capture time the oldest served ledger was about 5,502,900, so the earliest of these events drop out of RPC around 2026-11-09. After that the captures are the only copy this project has.

Commands:

```bash
node scripts/capture-testnet-events.ts --contract C... --label token-xxxx   # read-only capture
node scripts/capture-testnet-events.ts --check                             # decode every capture (strict)
```
