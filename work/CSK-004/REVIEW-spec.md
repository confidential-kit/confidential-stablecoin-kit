<!-- SPDX-License-Identifier: Apache-2.0 -->
# Review: CSK-004 part 1 (spec + gates, combined, Tier B)
Reviewer: spec-reviewer, fresh context, read and diff only (no builds or tests). 2026-12-01. Summarised and saved by the Lead.

**Result: no blocking code findings.** F1 had to be recorded before sign-off; recorded here.

| # | Severity | Where | Finding | Lead disposition |
|---|---|---|---|---|
| F1 | must record | `Cargo.lock` (crypto-common, generic-array) | Harness versions moved: crypto-common 0.1.7 → 0.1.6, generic-array 0.14.7 → 0.14.9. Unavoidable: crypto-common 0.1.7 requires `generic-array =0.14.7`, one 0.14.x per lockfile, and the engine's pair is in the contract's build graph. All 219 engine entries match; all other harness entries match. | Recorded. Accepted: engine versions kept. Harness tests re-run by the Verifier. The `Cargo.toml` comment saying the harness lockfile already meets the requirements is true for sha2 and hex only. |
| F2 | non-blocking | `Cargo.toml` serde, sha2 | `default-features = false` not carried over. Contract Wasm build tree identical; only a standalone `-p sik-ce-client` build gains std features. | Accepted. |
| F3 | non-blocking | `scripts/check.sh` | Does not run `cost_model.py`; `scripts/confidential-engine/test.sh` does. Contract did not ask. | Verifier runs `test.sh` and `lint.sh` too. CI wiring is M6. |
| F4 | non-blocking | check scripts | Some checks would pass if a scanned folder were renamed or unreadable. Same behaviour as the source. | Open; carry into M6. |
| F5 | process | `../confidential-engine/crates/sik-ce-contract/test_snapshots/` | The Lead's baseline `cargo test` in the source rewrote five snapshot files (contract said source is read-only). Snapshots change on every run (random keys) and are git-ignored in the kit. | Told to the user. The source was not otherwise changed by this finding. |
| F6 | note | Wasm | Hash may differ because crate folder and profile names changed. | Verifier checks reproducibility from an untouched scratch copy. |

Checked with no findings: crate names, editions and lint levels; workspace versions and profiles; byte-identical fixtures, vectors, schemas, ADRs and docs; `.rs`/`.py`/`.sh` diffs are paths only; claims word and qualifier lists unchanged; G-ZK, G-CRYPTO, G-SECRETS, G-LICENCE; MIGRATION.md rows.
