# confidential-viewer: demo

> Written for the separate project on 2026-11-08. Its web app and screenshots are not in this kit. The command line tool is now in `packages/viewer`, its fixtures in `fixtures/confidential-viewer`.

<!-- SPDX-License-Identifier: Apache-2.0 -->

**G-ZK: amounts are encrypted from the public; not zero-knowledge (OZ audit finding CR-03). TESTNET ONLY, DEMO-ONLY, unaudited.** The demo reads committed captures of real testnet events. It signs nothing, sends nothing and loads no key.

## 1. Run it from a clean checkout

Needs Node >= 22.18 (24.x used) and pnpm 10.22.0. No network is needed after install, except for the optional live checks marked below.

```bash
cd projects/confidential-viewer
pnpm install                    # root: CLI + tests
pnpm run check                  # tsc --noEmit + node --test
pnpm run fixtures:check         # strict decode of every committed capture

pnpm demo:data                  # fixtures/testnet/* -> web/src/data/demo-data.json (no network)
cd web
pnpm install
pnpm build                      # tsc --noEmit + vite build -> web/dist/
pnpm preview                    # http://localhost:4327/
```

The CLI on the same data:

```bash
LOG=fixtures/testnet/token-cceb.eventlog.json
node src/cli.ts decode --log $LOG
mkdir -p out
node src/cli.ts timeline --log $LOG --account GDW6EPDKSHWZZFOANYK6Y7ZZJO5QNV6ANUVMIEKI2SEWGRGEWE6656XU --symbol XLM --out out/tl.json --force
node src/cli.ts export --timeline out/tl.json --out out/books
node src/cli.ts disclose build --timeline out/tl.json --out out/pkg.json --force
node src/cli.ts disclose verify --package out/pkg.json --log $LOG      # exit 0, VERIFIED lines
```

Optional live, read-only checks (testnet RPC; please stay at or under 2 requests/s):

```bash
node src/cli.ts sync --contract CCEBMJKQ5LQP6JNSCSLCFESXZFQYF5ZQNDXCESLKYC5RMUZGOYWVJGLK --from 5522000 --out out/live.json --force
node src/cli.ts disclose verify --package out/pkg.json --rpc https://soroban-testnet.stellar.org
```

After about 2026-11-09 the earliest captured events will have aged out of RPC. `sync` then reports the gap instead of returning them, and `verify --rpc` fails for those statements. The committed captures keep working.

## 2. Investor walk-through (about 4 minutes)

Open `http://localhost:4327/`. The G-ZK notice sits at the top of every screen.

1. **Overview (30 s).** "OpenZeppelin's confidential token on Stellar encrypts transfer amounts on chain. We captured four real testnet tokens other teams deployed on or before 2026-11-08." Point at the figure **683 transfers of 866 decoded balance events** (the other 183 are registrations, merges, deposits and withdrawals) whose transfer amount a public observer cannot read, and its chip (*Testnet capture, 2026-11-08*). Point at the tile **Amounts decrypted in this demo: Not yet available**: "we show what we have not built, we never mock it."
2. **Holder timeline (90 s).** Click *Open timeline*. Token `token-cceb`, holder `GDW6EPDK…`. Walk the table: register, deposit **40 XLM (public on chain)**, merge **40 XLM (from public amounts)**, then a transfer out marked **Encrypted**. From then on the spendable balance is Encrypted, never zero and never a guess. Hover *Encrypted* to show the reason.
3. **Cut the history (30 s).** In *Replay from ledger*, choose *Drop everything before ledger 5,522,090*. Balances become **Unknown (missing history)**, and the warning `W_HISTORY_GAP` appears. "RPC keeps 7 days; the tool says what it cannot know."
4. **Your viewing key (20 s).** Point at the NOT YET AVAILABLE panel (CV-005): the holder's own key would turn Encrypted into amounts locally. That needs the pinned SDK backend, which is not in this build.
5. **Books export (40 s).** *Books export*: tiles for public, derived and unknown rows. Download `books.csv` and `unknown.csv`. Every file starts with the G-ZK comment row, and every hash is SHA-256 over the downloaded bytes. Optionally paste `XLM,2026-11,0.1` into the price box: `journal.csv` gains balanced lines for known amounts only.
6. **Disclosure (50 s).** *Disclosure*: two public statements (deposit 40, withdraw 10), the claims, and the limitations sealed into the package. Click **Verify package**: *Verified: 2 of 2*. Click **Edit an amount**, then Verify: `E_PACKAGE_INTEGRITY`. Click **Edit and re-seal**, then Verify: the file is self-consistent, but the chain says 40, so verification fails on the amount. Point at *Transfer statements: NOT YET AVAILABLE* (needs CV-005).
7. **Evidence (20 s).** Capture table with contract and wasm hashes. Click **Check now** for a live `getHealth` (live chip) and the column "Still in RPC window". End on the status table: five items work, three are not built, and each says why.

## 3. What not to say

Do not say "private", "hidden" or "zero-knowledge" about balances (G-ZK). Do not say "first" or "novel" (G-NOVELTY; see PRIOR-ART.md: SDK-level replay exists in brozorec's SDK and Lucent). Do not imply anything was decrypted.
