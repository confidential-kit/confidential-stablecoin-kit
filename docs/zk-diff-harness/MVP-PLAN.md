# zk-diff-harness: MVP plan

Written 2026-11-08 before implementation; updated at the end of the session with what actually happened (section 7). Tags: [P] measured or read here, [I] inference, [E] estimate.

## 1. Current state (read 2026-11-08)
- Scaffold from 2026-10-31: six workspace crates, 57 unit tests, pins and cross-checks, mutation engine, witness-hiding statistic, report generator. `scripts/check.sh` passed at scaffold time.
- Stubs on the core path: `BbProofGenerator::prove` (ZKD-007), every adapter's `verify` (ZKD-008/010/011), `harness::run::run` and `zkd run` (ZKD-020). So today the harness cannot produce a single real cell.
- Nothing installed in the project: `.toolchain/` and `.cache/` are absent (the 2026-10-31 run used `/tmp`). The three verifier git checkouts are in `~/.cargo/git` and the adapters' lockfiles exist, so adapter builds work offline.
- No earlier MVP agent output exists (no MVP-PLAN.md, web/ or site/).

## 2. MVP definition (what an investor sees in 3-5 minutes)
A static report site that shows, from one real run on this machine:
1. **The matrix**: 3 verifiers x 6 OZ circuits x 2 proof flavours, each cell accept/reject/crash against what was expected, with the native `bb verify` verdict beside it.
2. **Negative results**: counts of byte-mutation, public-input and cross-circuit/cross-flavour cases per verifier, and every violation listed by name (zero is a result; so is any non-zero).
3. **Cost**: Soroban CPU instructions and memory per positive verification, measured in the Soroban test host by invoking each verifier compiled to a Wasm contract, drawn against the 400M / 40 MiB transaction limits, labelled "test host, not a network measurement".
4. **Witness-hiding sanity statistic**: N proofs of one witness per circuit and flavour; non-ZK identical, ZK all different; with the disclaimer that this is not a proof of zero-knowledge.
5. **Provenance**: toolchain versions and hashes, pinned commits, run date, machine class, and the G-ZK gate banner at the top of every page.

## 3. Surface choice
`web/` (changed from the recommended `site/` Astro report site; reason below): Vite + React + Tailwind v4 single-page report using the kit design foundation. Reason: the page needs an interactive matrix, a chart/table toggle and a 756-case explorer that filters client-side from one JSON file; a single-page report pattern (DESIGN.md section on reports) fits that without a docs framework.
Original plan text: ~~`site/`: Astro + Starlight, re-themed with the kit tokens~~ Reason: the product is evidence for reviewers; a document-shaped site with one interactive matrix page fits better than an app. Data: `web/src/data/report.json`, produced by `pnpm demo:data` (`web/scripts/demo-data.mjs`) from `reports/latest/{matrix.json,run.json}`; the site builds offline from committed data. No live mode (nothing on-chain to read; the harness is local by design).

## 4. Tasks (in order)
1. Install the pinned toolchain via `scripts/zk-toolchain.sh` into `.toolchain/` (sha256 verified) and fetch OZ circuits (`.cache/`).
2. ZKD-005/014 witness source: extract the happy-path fixture tuple from each circuit's own `src/tests.nr` (`matches_fixture`, the OZ-pinned synthetic values such as `sk = 0xdead`) into `Prover.toml`; code in `sik-zkd-driver::witness` with unit tests. No hand-written cryptography: the values are OZ's published test vectors and `nargo execute` checks them against the circuit.
3. ZKD-007 `BbProofGenerator::prove` with a command-runner seam (unit tests with a fake runner) plus native `bb verify` oracle.
4. ZKD-004 VK reproduction for six circuits (oz profile; nethermind profile if download time allows).
5. ZKD-008/010/011 adapters: each verifier wrapped in a tiny Soroban probe contract built to `wasm32v1-none`, invoked from a `testutils` Env with budget metering; contract traps become adapter exit code 70 so the host classifies them as `crash` (SPEC 3.2).
6. ZKD-009 host hardening: timeout, stderr capture, exit-signal classification.
7. ZKD-012/016/020/022/023/025: `zkd run` end to end: positive, standard negative suite, cross cases, witness hiding, budget; `matrix.json`, `report.md`, `report.json`.
8. Report site + `scripts/demo-data.sh`.
9. DEMO.md, PITCH.md, DEPLOY.md, README status table, TASKS statuses.

## 5. Explicitly left out (and why)
- ZKD-024 per-field ZK-only mutations: needs the bb 0.87.0 ZK transcript layout derived and cross-checked; L-size spike, not needed for the core claim. The standard suite already flips words across the whole ZK proof.
- ZKD-019 seeded fuzz-lite beyond the standard suite: optional if time allows (deterministic mutations already cover each region).
- ZKD-002 online pin verification, ZKD-026 full JSON-Schema validation, ZKD-031/032/033 extensions, macOS hashes (no macOS here).
- ZKD-027/034 upstream drafts and review package: outreach is the user's (G-OUTREACH); drafts stay drafts.
- Hosting the site, publishing crates: later phase (DEPLOY.md).

## 6. Risks for this session
- Slow link: the toolchain download ran at about 1 MB/min on 2026-11-08 [P]. If `bb` cannot be downloaded, proofs cannot be generated: mark BLOCKED and ship the harness with what ran.
- Adapter release builds of three Soroban host stacks on a shared 4-core machine; built one at a time with `-j 2`.
- A verifier accepting an invalid input: stop and tell the user (AGENTS.md rule 3); the site would show the count, not the bytes.

## 7. Outcome
Filled 2026-11-08 (second session, after the first was interrupted).

Done and verified:
- Toolchain installed and SHA-256 checked; OZ circuits fetched; six witnesses from OZ's own `matches_fixture` vectors; 12/12 native proofs verify; 6/6 VKs reproduce.
- All three adapters built (nethermind_main, nethermind_pr38 19 min, perch_zk 50 min cold on a loaded machine) and run.
- Full `zkd run`: 756 cases, 2,268 cells, 0 violations, 0 crashes, 0 invalid inputs accepted among the 2,220 exercised negative cells (12 more are not applicable: the non-ZK control has no ZK entry point), 60 port-vs-bb differences (all trailing-bytes `extend_proof`, ports stricter), 36/36 valid proofs as claimed, 800 s (`run.json` `duration_seconds`). Output in `reports/latest/`.
- Report page `web/` rebuilt from that run; PITCH.md, DEMO.md, DEPLOY.md, README status table, TASKS statuses updated.

Not done (tickets in TASKS.md): ZKD-024 per-field ZK mutations, ZKD-002 online pin check, ZKD-013 golden test, ZKD-026 schema validation, ZKD-031..034, macOS hashes, hosting and publishing (DEPLOY.md).

Surprises: the first-session smoke data in `web/src/data/report.json` was a one-verifier, one-circuit run; it has been replaced by the full run. `cargo fmt` had drifted in `crates/zkd-driver/src/toolchain.rs` tests; fixed.
