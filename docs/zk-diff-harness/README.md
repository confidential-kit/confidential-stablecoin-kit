# zk-diff-harness

**Status: MVP (2026-11-08). The harness runs end to end and has one recorded full run. Evidence for reviewers, not an audit, not a proof of zero-knowledge. Gate G-ZK is closed and nothing here opens it.**

## Status table (2026-11-08)
| Part | State | Evidence |
|---|---|---|
| Pinned toolchain (nargo 1.0.0-beta.11, bb 0.87.0, SHA-256 checked) | works, linux-x86_64 only (macOS hashes pinned, not run) | `scripts/zk-toolchain.sh`, `reports/latest/run.json` |
| Witnesses and proofs for OZ's six circuits, both flavours | works: 12/12 proofs verify natively | `crates/zkd-driver/tests/native.rs` (ignored test, needs toolchain) |
| OZ verification keys rebuilt | works: 6/6 byte-identical (both nargo profiles) | `reports/vk-reproduction/` |
| Three adapters (Soroban probe contract + metered host) | works: nethermind_main, nethermind_pr38, perch_zk built and run | `scripts/build-adapters.sh`, `target/adapters/` |
| `zkd run` full matrix | works: 756 cases, 2,268 cells, 0 violations, 800 s | `reports/latest/` |
| Report page (`web/`) | builds from committed data | `web/`, `DEMO.md` |
| Per-field ZK-only mutations | not built (ZKD-024) | `TASKS.md` |
| Online pin verification, JSON Schema validation, second matrix, report diff | not built (ZKD-002, 026, 031, 032) | `TASKS.md` |
| Known limits of the page | single 705 kB JS chunk (report.json is embedded); JS dependency advisories (`pnpm audit`) not checked offline; adapter lockfiles not under `cargo audit` | `DEPLOY.md` |
| Hosting, publishing, upstream outreach | not done by design | `DEPLOY.md`, `drafts/` (not sent) |

What the run shows and does not show: `PITCH.md`, `reports/latest/report.md`. Demo steps: `DEMO.md`. Later-phase checklist: `DEPLOY.md`.

Differential and negative testing of third-party **ZK-flavour UltraHonk verifiers for Soroban** against OpenZeppelin's six `stellar-confidential` circuits (stellar-contracts `v0.8.0`). The output is a Markdown report plus a JSON result matrix meant for the people who decide what gets merged and adopted.

Why it exists: OZ's confidential token verifies proofs with Nethermind's `rs-soroban-ultrahonk`, which implements only the non-ZK flavour, so on-chain proofs leak (audit finding CR-03). The ZK port (PR #38) had no review for 113+ days and at least four other unaudited ZK ports exist (Perch, Zicket, ghxst, a Boundless branch) [S] as of 2026-10-31, from our own search, see `PRIOR-ART.md`. We found none of them with an independent differential/fuzz harness over OZ's real circuits. That is this project (discovery notes `zk_verifier_deep_dive.md` and `nethermind_zk_stance.md`, see `SOURCES.md`).

**What this does not do.** It does not prove any verifier sound or zero-knowledge; the witness-hiding statistic ("ZK proofs of one witness differ, non-ZK proofs are deterministic") is a sanity check and says nothing about leakage. **Adoption needs Nethermind and OpenZeppelin**: OZ depends on Nethermind's published crate, so a merged, released and audited crate is the only route. Text for them lives in `drafts/` and is **draft only, never posted** (G-OUTREACH): the user sends anything.

## Verifiers under test (pinned by full commit SHA; nothing vendored)
| id | repo @ commit | role |
|---|---|---|
| `nethermind_main` | `NethermindEth/rs-soroban-ultrahonk` @ `9aae958` | non-ZK control |
| `nethermind_pr38` | `indextree/rs-soroban-ultrahonk` @ `5c0329c` (PR #38 head when closed 2026-12-01; contains fix `d9de33c`) | ZK port, PR closed upstream |
| `nethermind_pr38_vulnerable` | `indextree/rs-soroban-ultrahonk` @ `de1dfa7` (PR #38 head 2026-07-11, measured by the 2026-11-08 run) | known-vulnerable control; forgery regression family only |
| `perch_zk` | `stellar-registry/perch` @ `2258433`, `vendor/ultrahonk-soroban-verifier` (`zk.rs`) | ZK delta, unaudited |

Details, licences, last pushes and candidates not in the matrix: `pins/verifiers.json`, `SPEC.md` 2.3, `PRIOR-ART.md`.

## Layout
```
Cargo.toml  rust-toolchain.toml (1.97.1)         own workspace, ADR-0002
crates/zkd-{core,driver,verifiers,harness,report,cli}   sik-zkd-* crates (ARCHITECTURE.md)
adapters/{nethermind-main,nethermind-pr38,nethermind-pr38-vulnerable,perch-zk}  one binary + one lockfile per verifier, NOT workspace members (decision D2)
pins/{toolchain,circuits,verifiers}.json                every pinned fact, embedded and tested
schemas/result-matrix.schema.json                       JSON Schema 2020-12 of the output
scripts/{zk-toolchain,fetch-circuits,fetch-verifiers,build-adapters,check}.sh
web/                                                    report page (Vite + React + Tailwind v4), static build
reports/latest/                                         recorded full run: matrix.json, report.md, report.json, run.json
drafts/                                                 upstream text, DRAFT NOT SENT
fixtures/  docs/                                        capture format; spike notes land here
README SPEC ARCHITECTURE BUILD-PLAN TASKS TESTING RISKS PRIOR-ART SOURCES AGENTS PROVENANCE
```

## Commands
```bash
scripts/check.sh                                    # fmt, clippy -D warnings, tests, pins check (about 10 s warm)
cargo test --workspace                              # unit tests, hermetic
eval "$(scripts/zk-toolchain.sh)"                   # nargo 1.0.0-beta.11 + bb 0.87.0, SHA-256 pinned, into .toolchain/
eval "$(scripts/zk-toolchain.sh --profile nethermind)"   # nargo 1.0.0-beta.9 instead
scripts/fetch-circuits.sh && cargo run -q -p sik-zkd-cli -- circuits check .cache/oz-stellar-contracts
scripts/build-adapters.sh --check                   # cargo check the 4 adapters (network, 10-13 min each cold)
cargo run -q -p sik-zkd-cli -- report --input matrix.json --out-dir out/    # render a result matrix
cargo run --release -p sik-zkd-cli -- run --out reports/latest   # the full matrix (needs toolchain, circuits, adapters)
```

## Measured at scaffold time (historical) (2026-10-31, hand-run with the pinned tools; ZKD-004/006 automate them)
- All six OZ circuits compile under **both** nargo 1.0.0-beta.9 and beta.11, and `bb write_vk -s ultra_honk --oracle_hash keccak` (bb 0.87.0) reproduces OZ's committed `vks/*.vk.bin` **byte for byte (6/6, both profiles)**. The brief pinned beta.9, OZ's CI pins beta.11; both are supported (`--profile`).
- `register`: non-ZK proof 14,592 B, ZK proof 16,224 B, public inputs 192 B; two non-ZK proofs byte-identical; two ZK proofs differ in 281 of 507 words; `bb verify` accepts a proof only with the matching `--zk` setting; `write_vk` has no `--zk` flag, one key verifies both flavours.

## Verification history
The 2026-10-31 scaffold-time verification (57 tests) is superseded by the status table above: 80 tests pass in `scripts/check.sh`, plus 2 native tests that need the toolchain (`eval "$(scripts/zk-toolchain.sh)"` first; they now fail loudly instead of passing when it is missing). Not run: macOS.

Recorded `reports/latest/run.json` tool paths were redacted to repo-relative form after the run (same form `zkd run` now writes).

## Where to start
`DEMO.md` to see it, `AGENTS.md` then `TASKS.md` to work on it.
