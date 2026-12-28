# Confidential Stablecoin Kit

**Confidential stablecoin payments on Stellar, with the evidence to trust them.**

> [!IMPORTANT]
> **DEMO-ONLY. TESTNET-ONLY. Unaudited. Do not hold value.** Nothing here is deployed to Stellar mainnet.
> The engine hides amounts from the public; the issuer sees every amount; it is not zero-knowledge.
> OpenZeppelin's `stellar-confidential` token encrypts amounts from the public and is not zero-knowledge until a ZK verifier is merged, released and audited (audit finding CR-03).

The kit is being assembled from three tools that were built separately:

| Tool | What it gives you | Language | Status (2026-12-27) |
|---|---|---|---|
| **confidential-engine** | An issuer-attested confidential stablecoin wrapper for Soroban: the public cannot read transfer amounts, the issuer checks and co-signs every transfer, and the chain refuses bad transfers | Rust | In the kit. Testnet runs 2026-11-08 and, with the payer-chosen auditor, 2026-12-27 |
| **confidential-viewer** | For holders and their accountants: read a confidential token's history, keep unknown amounts unknown, export books, and build disclosure packages an auditor can check (public amounts only so far) | TypeScript | Moved in 2026-12-27 (M5). Decryption with a viewing key not built yet |
| **zk-diff-harness** | Independent test evidence on the zero-knowledge verifiers that OpenZeppelin's token needs: what each accepts, rejects or crashes on, and what it costs | Rust | Moving in (M2). Its earlier result is being re-run after a forgery was published against one pinned verifier (M3) |

Plan: [MILESTONES.md](MILESTONES.md). Crypto rules: [docs/CRYPTO-RULES.md](docs/CRYPTO-RULES.md). Layout: [MIGRATION.md](MIGRATION.md) and [ADR-0001](docs/adr/ADR-0001-monorepo.md). Security reports: [SECURITY.md](SECURITY.md).

## Requirements

- Node.js 22.18 or later (24 recommended, `.nvmrc`), pnpm 10.22.0
- Rust 1.97.1 with `wasm32v1-none` and `wasm32-unknown-unknown` (`rust-toolchain.toml`)
- Stellar CLI (25.2.0 used here), to build the contract

## Demo

```sh
pnpm demo              # one fresh run on testnet with throwaway keys (about four minutes), then the page
pnpm demo --recorded   # the page with the committed recording; no testnet, no keys
```

The page shows the same payments as the public, the payer, the auditor and the issuer read them. `pnpm demo` writes the two auditors' keys to `.demo-keys/` (git-ignored). Load `auditor-1.json` under "Open as auditor" and one payment opens; `auditor-2.json` opens none. Decryption happens in the page. Amounts hidden from the public; issuer-visible; not zero-knowledge.

Browser test, after `cargo build -p sik-ce-client --bin ce`, with an installed copy of playwright-core and Chrome: `PLAYWRIGHT_CORE=<folder> pnpm --filter ./web test:browser`

## Check

```sh
pnpm install
bash scripts/check.sh   # every check in the repository; parts with nothing in them are skipped
```

## Layout

```
crates/      Rust crates, one Cargo workspace (engine sik-ce-*, harness sik-zkd-*)
adapters/    verifier adapters, one Cargo workspace each (soroban-sdk 26/27/28)
packages/    TypeScript packages, one pnpm workspace (viewer, engine testnet runner)
web/         one web console
vectors/     cross-language crypto test vectors
reference/   independent second implementation for the vectors
fixtures/ schemas/ reports/ scripts/ drafts/   per tool: <dir>/<tool>/
docs/        per-tool docs, ADRs, gates, design system
work/        one folder per ticket: contract, reviews, evidence
```

## Built before the hackathon

Submissions for [Stellar Hacks: Full Orbit](https://dorahacks.io/hackathon/stellar-hacks-full-orbit) are listed as open from 14 December 2026. Everything up to commit `4bdb759` (8 December 2026) was written earlier and is not presented as hackathon work:

- the engine: contract, proofs, client and the testnet run recorded on 8 November 2026
- the verifier test bench (`zk-diff-harness`)
- the viewer, written earlier as a separate project and copied in on 27 December without its web page or screenshots; code changes are file paths, one comment and package settings
- the look of the web page: colours, type and basic components (header, table, badges) come from an earlier demo

## Built during the hackathon

- **The payer picks the auditor, per payment.** An auditor registers a key; a company grants or revokes that auditor; a payment names one granted auditor or none. The contract checks that the auditor's encrypted copy holds the same amount as the payment. A revoke affects future payments only. ([SPEC section 14](docs/confidential-engine/SPEC.md))
- **Tests and a testnet run for it.** Wrong, revoked and swapped auditors, mismatched amounts and altered proofs are refused. The [recorded run of 27 December](fixtures/confidential-engine/testnet-run-v2/latest.json) has every transaction hash. Contract: [`CA7L5S6D…I7N4GH`](https://stellar.expert/explorer/testnet/contract/CA7L5S6DMI6LCYOTGA7E3L6XXGFTNZH76GBFSUDSDIJM3H2L2EI7N4GH)
- **An auditor opens payments in the browser.** The engine's Rust code runs in the page; the key is not stored or sent.
- **One web page and one command** that show the same payments as the public, the payer, the auditor and the issuer read them.

## Limits

- Testnet only. The proof has not been reviewed by an outside cryptographer.
- The issuer sees every amount. The payer chooses the auditor and may name none, so this is disclosure, not supervision. Which auditor a payment names is public.
- The proof does not show that amounts are in range: only the issuer checks that before it signs.

## Licence

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
