# zk-diff-harness: deploy and publish checklist (later phase)

<!-- SPDX-License-Identifier: Apache-2.0 -->

Nothing here has been done. This is the list for when the user decides to publish. Nothing in this project touches mainnet or testnet: there are no contracts to deploy and no keys, now or later (G-VALUE, G-SECRETS).

## 1. What would be published

| Artefact | Where | Build command | Notes |
|---|---|---|---|
| Report page | any static host (GitHub Pages, Cloudflare Pages, Netlify) | `cd web && pnpm install --frozen-lockfile && pnpm demo:data && pnpm build` -> `web/dist/` | Fully static, relative base (`./`), no env vars, no runtime network calls. Fonts are bundled. |
| Run evidence | the repository (`reports/latest/`, `reports/vk-reproduction/`) | `cargo run --release -p sik-zkd-cli -- run --out reports/<date>` | User decides whether `reports/` is tracked (BUILD-PLAN "needs the user" 4). Contains hashes, verdicts and costs; no proofs, no keys, no OZ test vectors. |
| `zkd` CLI | crates.io (optional), or GitHub releases | `cargo build --release -p sik-zkd-cli` | Crates are `publish = false` today. Before publishing: set `publish = true`, fill `repository`, run `cargo package -p <crate>` for `sik-zkd-core`, `-driver`, `-verifiers`, `-harness`, `-report`, `-cli` in dependency order. Crate names follow `sik-<project>-<part>`. |
| Adapters | not published | `scripts/build-adapters.sh` | They link third-party git dependencies at pinned commits and the soroban-sdk `testutils` feature; ship as source only. |
| CI recipe | GitHub Actions in the user's repo (ZKD-028) | see section 3 | Not written to `.github/` here; nothing is enabled. |

## 2. Before publishing anything

- [ ] Re-read `drafts/` and decide what, if anything, to send to Nethermind, OpenZeppelin or Perch, and when. Agents never send it (G-OUTREACH).
- [ ] If any run shows an invalid input **accepted** by a verifier: do not publish that run; tell the maintainer privately first (AGENTS.md rule 3).
- [ ] `docs/THIRD_PARTY.md` and `NOTICE` rows for the git dependencies and the downloaded tools (programme-docs owner; see `PROVENANCE.md`).
- [ ] Re-run `zkd pins verify` online (ZKD-002, not built yet): confirm each pinned commit is still reachable; PR #38's fork branch can be force-pushed.
- [ ] Re-read the Soroban per-transaction limits (`stellar network settings --network mainnet`, read-only) before quoting the 400M / 40 MiB comparison.
- [ ] Copy pass on the page: no "first", "novel", "private", "zero-knowledge" outside the gate wording (G-NOVELTY, G-ZK).

## 3. CI outline (for the user's repository; not enabled)

```yaml
# runs-on: ubuntu-24.04
# cache keys: .toolchain/ (by pins/toolchain.json hash), .cache/oz-stellar-contracts, ~/.cargo, adapters/*/target
- run: rustup target add wasm32v1-none
- run: cargo install --locked stellar-cli --version 25.2.0
- run: scripts/check.sh
- run: eval "$(scripts/zk-toolchain.sh)" && scripts/fetch-circuits.sh && cargo run -q -p sik-zkd-cli -- circuits reproduce-vks
- run: scripts/build-adapters.sh
- run: eval "$(scripts/zk-toolchain.sh)" && cargo run --release -p sik-zkd-cli -- run --out reports/ci
- run: cd web && pnpm install --frozen-lockfile && node scripts/demo-data.mjs ../reports/ci && pnpm test && pnpm build
```

Env vars: none required. `NARGO`, `BB`, `ZKD_TOOLCHAIN_PROFILE` come from `scripts/zk-toolchain.sh`; `ZKD_TOOLCHAIN_DIR` optionally moves `.toolchain/`; `ZKD_PROBE_WASM` overrides the probe Wasm path for one adapter (debugging only).

## 4. Must never happen

- Any mainnet or testnet transaction from this project. There is no reason for one: the harness measures in a local Soroban test host.
- Committing `.toolchain/`, `.cache/` (including the scratch output under `.cache/zk-diff-harness/`), `third_party/` or `adapters/*/target/` (git-ignored).
- Describing the report as an audit or as evidence of zero-knowledge.

## 5. Open before hosting (from the 2026-11-08 audit)

- Run `pnpm audit` online and `cargo audit` against each `adapters/*/Cargo.lock` (only the root workspace was audited).
- Optionally lazy-load `web/src/data/report.json` (705 kB single chunk).
