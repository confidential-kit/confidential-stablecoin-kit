#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Build the contract Wasm with the Stellar CLI (25.2.0 pinned in docs/CONVENTIONS.md), from the
# repo root, with the kit's `release-wasm` profile. A plain `cargo build --target wasm32v1-none`
# fails by design with soroban-sdk 29, so there is no cargo fallback.
set -euo pipefail
cd "$(dirname "$0")/../.."
stellar contract build --package sik-ce-contract --profile release-wasm
ls -l target/wasm32v1-none/release-wasm/sik_ce_contract.wasm
