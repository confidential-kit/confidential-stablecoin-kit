<!-- SPDX-License-Identifier: Apache-2.0 -->
# Review: CSK-003 step S2 (scratch defaults, AC1)
Two fresh-context reviewers, read-only, 2026-12-02: spec-reviewer and security-reviewer. Summarised and saved by the Lead. Neither ran builds or tests.

**Result: no blocking findings from either.** `sha256sum -c work/CSK-003/tests.lock` OK at review time (3 files). Diff: 12 lines added, 6 removed, only files in scope.

## Spec review
| # | Severity | Finding | Lead disposition |
|---|---|---|---|
| S-F1 | non-blocking | SPEC section 9 and AC1 name `zkd circuits witness --out`; the real flag is `--out-dir` (`crates/zkd-cli/src/main.rs:87`). The locked test accepts either id. | Flag is not renamed. AC1 wording corrected in CONTRACT. **SPEC section 9 row to be corrected by the Spec owner at the next spec pass (open).** |
| S-F2 | non-blocking | `crates/zkd-driver/tests/scratch_paths.rs` checks `native.rs` by reading string literals; a dead literal plus a different real path would pass. `native.rs` tests are `#[ignore]` (need nargo, bb). | Accepted. Added to CONTRACT "What these checks cannot catch". S11 `git status` is the real check. |
| S-N1 | note | Step S2 said "four doc lines"; scope allows two. | CONTRACT corrected to "two". `docs/zk-diff-harness/TASKS.md` entries are historic, out of scope. |
| S-N2 | note | The last part of AC1 (`git status` after the runs) cannot be checked at S2. | Belongs to S11 evidence. |

## Security and gate review
| # | Severity | Finding | Lead disposition |
|---|---|---|---|
| X-F1 | low | `docs/zk-diff-harness/TASKS.md` lines 52, 63 still say scratch output goes to `work/`; lines 99, 120, 142 show `--out work/m1` etc., which would write into the tracked tree. | Out of S2 scope. Open: user decides whether to widen scope; recorded here. |
| X-F2 | low | `witness-source.md:20` names only `witnesses/`; `zkd run` also writes Prover.toml files under `.cache/zk-diff-harness/run/circuits/<stem>/`. Both ignored. | Open, wording only; next doc pass (S10). |
| X-F3 | info | New scratch directories are created with default permissions (755 under umask 0022). Fine for public synthetic witnesses; **not fine for `.cache/zk-diff-harness/private/` (D7/AC8).** | **Carried into step S8c: the private directory is created mode 0700, with a test.** |
| X-F4 | info | A symlinked `.cache` defeats the ignore rule. Needs local misconfiguration; old defaults had the same issue. | Accepted. |
| X-F5 | low | The crates-wide `"work/` scan only catches a quote directly before `work/`; `walk()` follows symlinks. | Accepted; clap-default tests cover the real defaults. |

Checked clean: `.cache/` ignored at any depth for all four new defaults; no tracked files under `.cache/`; no leftover old scratch directories; path handling (no traversal: profile is validated first); G-SECRETS; G-ZK wording; no new dependency or crypto; no guard weakened (the `DEPLOY.md` line change corrects a false statement).
