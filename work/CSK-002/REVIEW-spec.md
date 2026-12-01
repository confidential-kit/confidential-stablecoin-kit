<!-- SPDX-License-Identifier: Apache-2.0 -->
# Review: CSK-002 (spec + gates, combined, Tier B)
Reviewer: spec-reviewer, fresh context, read and diff only. 2026-11-26. Saved by the Lead.

**Result: no blocking findings.**

## Findings
| # | Severity | Where | Finding | Lead disposition |
|---|---|---|---|---|
| F1 | non-blocking | `.gitignore`; `crates/zkd-cli/src/runcmd.rs:31`, `crates/zkd-cli/src/main.rs:85,95`, `crates/zkd-driver/tests/native.rs:39` | The harness writes scratch output to repo-root `work/run`, `work/witnesses`, `work/reproduce-vks`, `work/native-test`. The source ignored `/work/` and `/artifacts/`; the kit ignores only `work/*/logs/`, and `work/` holds tracked ticket folders. A matrix run would leave thousands of untracked, un-ignored proof files next to the tickets. | Open. Not reachable until the matrix runs (needs nargo/bb + checkout). Carry into M3 (first ticket to run the matrix): either move the defaults under `.cache/zk-diff-harness/` or add the four paths to `.gitignore`. User to decide. |
| F2 | non-blocking | `MILESTONES.md:95` | M2 status set to `in progress`; MILESTONES not in files-in-scope. | Kept: Lead bookkeeping per ENGINEERING section 4 step 1 (set IN-PROGRESS). Not `done`. |
| F3 | non-blocking | `scripts/check.sh:7` | `scripts/*.sh scripts/*/*.sh` covers two levels, contract said `scripts/**`. All scripts are at depth 1-2 today; fails closed. | Accepted as is. |
| F4 | non-blocking | `adapters/*/Cargo.toml:8`, `adapters/*/src/main.rs:12`, `adapters/*/probe/Cargo.toml:3`, `adapters/shared/host.rs:8` | Comments still name old paths (`pins/verifiers.json`, `scripts/build-adapters.sh`). Adapters kept byte-identical on purpose. | Deferred to M6 doc/link pass. |

## Checked, no findings
1. Every `.rs` hunk vs source is a path string, doc comment or hint string; `crates/zkd-core/src/lib.rs` (EVIDENCE_NOTICE, G_ZK_STATUS) byte-identical.
2. All `include_str!`, `CARGO_MANIFEST_DIR` joins, script roots and script read/write paths resolve from new locations; shared root locations (`.cache/*`, `.toolchain`, `target/adapters`, `third_party`) unchanged; no stale old-path references in code or scripts outside F4 comments.
3. pins, schemas, fixtures, reports, drafts, adapters (excl. `target/`), docs byte-identical; `docs/screenshots/` not copied.
4. Crate manifests: edition 2024, `todo = deny`, `unsafe_code = forbid`, `missing_docs = warn`; root `Cargo.lock` byte-identical to source; no new dependency. Root comment on adapter soroban-sdk versions corrected (main 28.0.0, pr38 26.1.1, perch 27.0.6) matches the adapter lockfiles.
5. Both check scripts `set -euo pipefail`, fail closed.
6. G-ZK unchanged; G-SECRETS clean; `web/` untouched; pins equal source.

Not checked by the reviewer: test suite run (Verifier's job).
