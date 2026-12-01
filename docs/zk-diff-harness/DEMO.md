# zk-diff-harness: demo

<!-- SPDX-License-Identifier: Apache-2.0 -->

Two ways to show it: the **report page** (offline, from the committed run, under a minute to start) and a **live re-run** of the harness (needs the toolchain and adapter builds; tens of minutes). Everything runs locally. Nothing touches any network except the one-time downloads in section 2.

## 1. Report page from a clean checkout (offline)

Needs Node 22.18+ and pnpm 10.

```bash
cd projects/zk-diff-harness/web
pnpm install            # --offline works if the pnpm store already has the packages
pnpm demo:data          # reads ../reports/latest/{matrix.json,run.json} -> src/data/report.json
pnpm test               # extractor tests (node --test)
pnpm build              # tsc --noEmit + vite build -> dist/
pnpm preview            # serves dist/ at http://localhost:4173
```

`src/data/report.json` is committed, so `pnpm build` works without `demo:data`; `demo:data` regenerates it from the committed run files and prints their SHA-256.

## 2. Re-run the harness (what produced the data)

Needs Rust 1.97.1 (`rust-toolchain.toml`) with the `wasm32v1-none` target, stellar-cli 25.2.0+, curl, git. Linux x86-64 (macOS hashes are pinned but untested).

```bash
cd projects/zk-diff-harness
scripts/check.sh                                   # fmt, clippy -D warnings, unit tests, pins check
eval "$(scripts/zk-toolchain.sh)"                  # nargo 1.0.0-beta.11 + bb 0.87.0, SHA-256 checked, into .toolchain/
scripts/fetch-circuits.sh                          # OZ stellar-contracts v0.8.0 circuits, sparse, into .cache/
cargo run -q -p sik-zkd-cli -- circuits check .cache/oz-stellar-contracts   # 6/6 committed VKs match the pins
cargo run -q -p sik-zkd-cli -- circuits reproduce-vks                       # rebuild the 6 VKs, compare byte for byte
cargo test -p sik-zkd-driver --test native -- --ignored --test-threads 1   # 12 native proofs + bb verify
scripts/build-adapters.sh                          # 3 x (probe Wasm + host binary) into target/adapters/
cargo run --release -p sik-zkd-cli -- run --out reports/latest              # the full matrix
```

Measured on this machine (4 cores, shared with another build, load average 10 to 27, 2026-11-08): toolchain download 11m38s on a slow link; adapter cold builds 19 min (nethermind_pr38) and 50 min (perch_zk); native proofs 94 s; the full run took 800 s (`reports/latest/run.json`, `duration_seconds`). `zkd run` exits 1 if any cell violates its expectation (`--allow-violations` to override); the report is written either way.

## 3. Investor demo script (3 to 5 minutes, report page)

Open the page (`pnpm preview`, or the built `dist/` on any static server).

1. **Top of the page (30 s).** "OpenZeppelin's confidential token verifies proofs with a non-ZK verifier, so on-chain proofs leak; two ZK ports exist and neither is reviewed. This is the independent test bench for them." Point at the badges: *G-ZK: not zero-knowledge*, *Unaudited*. Point at the figure panel: invalid inputs accepted by any verifier, out of N negative cells, with the chip saying it is a recorded local run with its date and file.
2. **The two notices (20 s).** Read the title lines. "We say what this is not: not an audit, not a proof of zero-knowledge, and the gate stays closed until upstream merges, releases and audits a verifier."
3. **Findings tiles (40 s).** Valid proofs handled as claimed; crashes; agreement with the native `bb verify` reference; OZ's six verification keys rebuilt byte for byte from source.
4. **Valid proofs table (40 s).** Two tables, non-ZK and ZK proofs, rows are OZ's six circuits. "The control rejects every ZK proof, as it should; the two ZK ports accept both flavours. Under each accept is the Soroban CPU cost."
5. **Invalid inputs (45 s).** By verifier, then by case family: proof byte flips, truncation, public-input swaps, seeded single-bit fuzz, proofs and keys from the wrong circuit, the wrong flavour required. Then *Where a port and native bb disagree*: "bb accepts a proof with trailing junk bytes; every port rejects it. The ports are stricter than the reference. That is the kind of difference reviewers want listed."
6. **Cost chart (30 s).** Bars against the dashed 400M per-transaction line; switch to *Table* to show exact numbers. "Test-host cost model, one invocation, this machine. Not a network fee."
7. **Witness-hiding (20 s).** Read the warning title. "ZK proofs of one witness all differ, non-ZK ones are identical. Necessary, not sufficient."
8. **Case explorer (30 s).** Pick *transfer*, *ZK proof*, family *flavour enforcement*: the control has no ZK entry point; the ports reject a non-ZK proof when ZK is required. Hover the sha256 to show every case is reproducible by hash.
9. **Method and limits (20 s).** Pinned toolchain hashes, the reproduce command, the limits list. Close: "What this needs next is maintainers' attention and an audit of the port that wins; the harness makes that review cheaper."

Do not say: "verified zero-knowledge", "secure", "audited", "first", "private". Say: "evidence for reviewers", "no violation among the cases run".
