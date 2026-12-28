# Event layout of OZ stellar-confidential v0.8.0 (CV-004)

<!-- SPDX-License-Identifier: Apache-2.0 -->

Confirmed 2026-11-08 [P] by decoding 866 balance events from four testnet tokens (`fixtures/testnet/`). Read together with `src/decode/specs.ts`.

- `topic[0]` is the event name as a snake_case `Symbol` (`register`, `deposit`, `merge`, `withdraw`, `transfer`, ...). Fields marked `#[topic]` follow as topics, in declaration order. Holder accounts can be `G…` or `C…` addresses. Two of the captured tokens have contract (`C…`) holders.
- The data is an **`ScMap` keyed by the Rust field name** (the soroban-sdk 28 `#[contractevent]` map format). This settles the scaffold's [U] question in SPEC 4.1. An `Option` that is `None` is left out of the map. Points (`r_e_point`) are 64-byte `BytesN` (`x||y`). Scalars and ciphertexts are 32-byte `BytesN`. Amounts are `i128`.
- The decoder is strict. A missing field, an extra field, a wrong topic count or a wrong type is `E_DECODE`. An unknown symbol is reported as `skipped`.
- RPC `getEvents` returns `transactionIndex` and `operationIndex` per event (testnet RPC, 2026-11-08). `transactionIndex` is the tx application order the viewer needs for the total order. The event `id` is `<TOID>-<event index>`, where `TOID = ledger << 32 | tx << 12 | op`.
- Constructor-time events seen in the captures: `underlying_asset_set`, `verifier_set`, `auditor_set`, `address_as_field_set`, and, on compliant tokens, `compliance_config_changed`. They are archived and skipped.
- None of the four captured wasm hashes (`c8464491…` for three tokens, `36eab1ba…` for one) equals `examples/confidential/factory/testdata/confidential_compliant_token_example.wasm` at v0.8.0 (`557c8c44…`). The event layout matches v0.8.0 exactly. They are other builds of the library, not the committed example wasm [I].
