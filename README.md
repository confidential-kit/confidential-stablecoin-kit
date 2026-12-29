<img src="docs/images/unseal-icon.svg" width="88" height="88" alt="Unseal logo: a wax seal with a keyhole in it">

# Unseal

**Stablecoin payments on Stellar where the public cannot read the amount, and the payer chooses which auditor can open each payment.**

Pay a supplier in stablecoins and everyone can see how much: competitors, other suppliers, staff. Businesses still have to show payments to auditors. The usual choices are to show everyone everything, or to give one auditor a key to everything.

Unseal is a confidential stablecoin kit: the payer names an auditor on a payment, or none. That auditor can open that payment, and not the ones that do not name them.

![The page after an auditor loads their key: 1 of 3 payments opened. The payment that names this auditor shows 75.25 DUSD; the other two stay encrypted.](docs/images/open-as-auditor.png)

*A run on Stellar testnet. This auditor was named on one payment of three, so one amount opens.*

> [!IMPORTANT]
> **DEMO-ONLY. TESTNET-ONLY. Unaudited. Do not hold value.** Nothing here is deployed to Stellar mainnet.
> The engine hides amounts from the public; the issuer sees every amount; it is not zero-knowledge.
> OpenZeppelin's `stellar-confidential` token encrypts amounts from the public and is not zero-knowledge until a ZK verifier is merged, released and audited (audit finding CR-03).

**Try it:** `pnpm demo`. It makes a fresh run on testnet and opens a page where you can send payments, allow or remove an auditor, and see the contract refuse. [What you need first](#requirements) · [What the demo does](#demo) · [Limits](#limits)

| Who | What they can read |
|---|---|
| The public | who paid whom, when, and which auditor is named; not the amount |
| The payer and the receiver | the amounts of their own payments |
| The auditor named on a payment | the amount of that payment |
| The issuer | every amount |

Money going in and out of the contract is public. The issuer can also approve payments with a [quantum-resistant signature (ML-DSA)](#demo); the amounts are not quantum-resistant.

## Requirements

- Node.js 22.18 or later (24 recommended, `.nvmrc`), pnpm 10.22.0
- [rustup](https://rustup.rs). It installs Rust 1.97.1 with `wasm32v1-none` and `wasm32-unknown-unknown` (`rust-toolchain.toml`) at the first build; a Rust without rustup does not
- A C linker for Rust (`cc`, from gcc or clang)
- [Stellar CLI](https://developers.stellar.org/docs/tools/cli) to build the contract. Only version 25.2.0 was tried

## Demo

```sh
pnpm demo              # one fresh run on testnet with throwaway keys (about four minutes), then the page, where you can send payments
pnpm demo --recorded   # the page with the committed recording; no testnet, no keys
pnpm demo --quantum-issuer   # a fresh run in which the issuer approves with ML-DSA (about four minutes)
```

The first `pnpm demo` also installs the packages and builds the Rust code, so it takes longer than the four minutes, which are for the run on testnet. `--recorded` needs Rust too, but not the Stellar CLI.

The page shows the same payments as the public, the payer, the auditor and the issuer read them. `pnpm demo` writes the two auditors' keys to `.demo-keys/` (git-ignored). Load `auditor-1.json` under "Open as auditor" and one payment of the run opens; `auditor-2.json` opens none of them. Decryption happens in the page. Amounts hidden from the public; issuer-visible; not zero-knowledge.

`pnpm demo` stays running after the page opens, and under "Send a payment" you can send DUSD from Alice to Bob on testnet yourself. Type an amount, name auditor 1, auditor 2 or none, and allow or remove an auditor. The refusals are real:

- More than Alice's balance: the issuer refuses, and nothing is signed or sent.
- An auditor who is not allowed: the contract refuses, and the failed transaction is on the ledger.

A new payment that names an auditor opens with that auditor's key file. The keys of Alice, Bob and the issuer stay in the memory of the program on your computer; the page has none of them. Ctrl+C ends the program and those keys are gone. With `--recorded` there is nothing to send.

With `--quantum-issuer` the issuer can approve payments with a quantum-resistant signature (ML-DSA, FIPS 204). The issuer is then an OpenZeppelin smart account on testnet with one signer, an ML-DSA-65 key that is made for the run and discarded. See [Limits](#limits) for what this does not cover.

Browser test, after `cargo build -p sik-ce-client --bin ce`, with an installed copy of playwright-core and Chrome: `PLAYWRIGHT_CORE=<folder> pnpm --filter ./web test:browser`

## Using it with USDC or another token

The contract is built to hold any standard Stellar token (SEP-41), which includes assets issued on Stellar such as USDC. It has been tried only with DUSD, a test dollar that the demo creates. `pnpm demo` has no switch for another token yet.

1. **Deploy one contract per token.** The token's contract address is the `underlying` setting, chosen at deployment and fixed after that. Name, symbol and decimals are read from the token.
2. **Deposit (`wrap`).** A user sends the token to the contract and gets the same balance inside it. The amount is public.
3. **Pay.** Payments between registered accounts carry encrypted amounts, and the payer names an auditor or none, as in the demo.
4. **Withdraw (`unwrap`).** The contract pays out the normal token. The amount is public.

**Who the "issuer" is.** In this kit the issuer is whoever runs that contract. In the demo it is also the company that issues DUSD. For USDC it could be another company, and Circle would not have to take part. The two roles are different:

| | Operator of the contract (called "issuer" here) | Company that issues the token |
|---|---|---|
| Reads the encrypted amounts | yes, all of them | no, unless it is also the operator |
| Approves registrations, payments and withdrawals | yes | no |
| Can freeze an account inside the contract | yes | no |
| Keeps its own powers over the token | no | yes. If it can freeze a balance, it can freeze the balance of the whole contract |

What this means for users:

- They trust the operator. The proof does not cover the size of an amount or the payer's balance; the operator checks both. If its approval key is stolen, balances with no token behind them can be created and withdrawn, up to the contract's limits on deposits and withdrawals.
- A token whose issuer must approve each holder needs that approval for the contract too.
- Tokens that take a fee on each transfer are refused.

Testnet only: holding a real stablecoin would first need an outside audit and legal advice.

## What is in the kit

Three tools that were built separately, now in one repository:

| Tool | What it gives you | Language | Status (2026-12-28) |
|---|---|---|---|
| **confidential-engine** | The contract, proofs and client behind the demo: the issuer checks and co-signs every transfer, and the chain refuses bad transfers | Rust | Runs on testnet: 2026-11-08, with the payer-chosen auditor 2026-12-27, with ML-DSA approval 2026-12-28 |
| **confidential-viewer** | A command line tool for holders and their accountants: read a confidential token's history, keep unknown amounts unknown, export books, and build disclosure packages an auditor can check | TypeScript | Works with public amounts only. It cannot decrypt with a viewing key yet; the web page can, for this kit's own payments |
| **zk-diff-harness** | Independent test evidence on the zero-knowledge verifiers that OpenZeppelin's token needs: what each accepts, rejects or crashes on, and what it costs | Rust | Being repaired. Its earlier result is being re-run after a forgery was published against one pinned verifier |

This kit's contract is its own; it is not OpenZeppelin's `stellar-confidential` token.

Plan: [MILESTONES.md](MILESTONES.md). Crypto rules: [docs/CRYPTO-RULES.md](docs/CRYPTO-RULES.md). Layout: [MIGRATION.md](MIGRATION.md) and [ADR-0001](docs/adr/ADR-0001-monorepo.md). Security reports: [SECURITY.md](SECURITY.md).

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
- [`pq-kit`](https://github.com/iamsenpaimarie/pq-kit): the ML-DSA verifier contract and the smart account code on testnet, and the signing code copied into `packages/engine-testnet/pq/` (`mldsa.ts`, `oz.ts`)
- the look of the web page: colours, type and basic components (header, table, badges) come from an earlier demo

## Built during the hackathon

- **The payer picks the auditor, per payment.** An auditor registers a key; a company grants or revokes that auditor; a payment names one granted auditor or none. The contract checks that the auditor's encrypted copy holds the same amount as the payment. A revoke affects future payments only. ([SPEC section 14](docs/confidential-engine/SPEC.md))
- **Tests and a testnet run for it.** Wrong, revoked and swapped auditors, mismatched amounts and altered proofs are refused. The [recorded run of 27 December](fixtures/confidential-engine/testnet-run-v2/latest.json) has every transaction hash. Contract: [`CA7L5S6D…I7N4GH`](https://stellar.expert/explorer/testnet/contract/CA7L5S6DMI6LCYOTGA7E3L6XXGFTNZH76GBFSUDSDIJM3H2L2EI7N4GH)
- **An auditor opens payments in the browser.** The engine's Rust code runs in the page; the key is not stored or sent.
- **The issuer can approve payments with a quantum-resistant signature (ML-DSA).** `--quantum-issuer` makes the issuer a smart account whose only signer is an ML-DSA-65 key. The engine contract is unchanged. Approvals with another key, a changed signature, a signature from another payment or an ed25519 key are refused on testnet. Measured for one payment that names no auditor: 38,657,650 instructions, 13,320 bytes and a fee of 0.0053579 XLM, against 35,175,866 instructions, 7,736 bytes and 0.0041125 XLM with ed25519. This compares two separate runs: the [ML-DSA run of 28 December](fixtures/confidential-engine/testnet-run-ml-dsa/latest.json) and the [ed25519 run of 27 December](fixtures/confidential-engine/testnet-run-v2/latest.json). Contract of the ML-DSA run: [`CBZQIKIJ…WPR4AV`](https://stellar.expert/explorer/testnet/contract/CBZQIKIJN2YSD6CWCLSIAV3UHPFD7NIHKH6PLAXWBQ3MZVZSFFWPR4AV)
- **One web page and one command** that show the same payments as the public, the payer, the auditor and the issuer read them.

## Roadmap

Planned, not built. Today a payment names one auditor or none, and the payer and recipient are public.

**More control over auditors**

- **Access for a set time.** An auditor's key opens payments from an agreed period only, such as one quarter, and the permission ends by itself.
- **More than one auditor.** A payment can name several auditors, and each opens it with their own key.
- **Remove an auditor at any time.** This works today for new payments. Next: remove one of several auditors without affecting the others. An auditor keeps what they could already open; no system can take back what someone has read.

**Choose what the public sees**

The payer and the recipient agree the setting for each payment:

| Setting | Payer | Recipient | Amount |
|---|---|---|---|
| Today | public | public | encrypted |
| Recipient not shown | public | not shown to the public | encrypted |
| Payer not shown | not shown to the public | public | encrypted |
| Only the amount is public | not shown to the public | not shown to the public | public |

The issuer would still see both parties and the amount of every payment. Not showing a party needs a new contract and a different kind of proof, because every Stellar transaction shows the accounts that take part. It would need an outside cryptography review and legal advice before any use with real money.

## Limits

- Testnet only. The proof has not been reviewed by an outside cryptographer.
- The issuer sees every amount. The payer chooses the auditor and may name none, so this is disclosure, not supervision. Which auditor a payment names is public.
- With `--quantum-issuer` only the issuer's approval uses ML-DSA. The amounts use elliptic-curve encryption, so a future quantum computer could read recorded ones. Payer, auditor and admin accounts, the account that issues DUSD, transaction fees and the network itself still use ed25519. `pq-kit`, its verifier and this kit are unaudited.
- Sending from the page works only with `pnpm demo` running on the same computer. Its program answers on 127.0.0.1 only, and only requests that carry the page's own address, one at a time. Any program on this computer, also one of another user, can send such requests: it can make payments, change auditors, and read Alice's balance and the amounts. The accounts are throwaway testnet accounts and hold nothing of value.
- If testnet does not answer and it is not certain whether a payment happened, the demo takes no more payments and asks you to restart it.
- The proof does not show that amounts are in range: only the issuer checks that before it signs.

## Licence

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
