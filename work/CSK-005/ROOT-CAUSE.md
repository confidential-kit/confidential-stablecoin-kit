<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-005: adapter timeout does not stop grandchildren (Lead, 2026-12-07)

Observed: GitHub Actions `check` (ubuntu-24.04) fails on main since the first push of 2026-12-07 (runs 47827220153 at 176067c and 47834995454 at f91116a): `sik-zkd-verifiers` `tests::hang_is_killed_and_reported_as_timeout` panics at `crates/zkd-verifiers/src/lib.rs:281` (`t.elapsed() < 3 s`); the test binary finished in 30.00 s. Local `scripts/check.sh` passes (Fedora).

Cause (read from code and host facts; not yet reproduced by a test):
- `ProcessAdapter::exchange` on timeout calls `child.kill()` (lib.rs:139), which signals only the direct child, then joins the stdout/stderr drain threads (lib.rs:146-147), which return only at EOF.
- The test runs `/bin/sh -c "sleep 30"`. Locally `/bin/sh` is bash (`readlink -f /bin/sh` = `/usr/bin/bash`), which execs a lone simple command [I], so the kill hits `sleep`. On Ubuntu `/bin/sh` is dash, which forks `sleep` as a grandchild; the kill stops dash, `sleep` keeps the pipe write ends open, and the joins wait 30 s [I].
- Effect beyond CI: any adapter that starts its own child (wrapper script, toolchain call) can keep the harness past its timeout, which breaks the ZKD-009 guarantee.

Constraints seen: `crates/zkd-verifiers` has `unsafe_code = "forbid"`; `libc` 0.2.191 is in the root `Cargo.lock` transitively but calling it needs `unsafe`; no `rustix`/`nix` in the lockfile.

Status 2026-12-07 (after AC1): the mechanism is now reproduced by a test on Fedora. With `/bin/sh -c "sleep 30; true"` (bash forks `sleep`), `verify` returned after 30.01 s against a 3 s bound [P 2026-12-07: logs/red.log AC2]; AC5-AC7 failed the same way [P 2026-12-07: logs/red.log]. The dash-specific part of the cause (dash forks a lone simple command, so `sleep 30` alone leaves a grandchild on ubuntu-24.04) is still [I], not reproduced on dash; CI (AC9) is the check. The text above is the diagnosis as written before AC1 and is unchanged. The CI facts in the first paragraph are [P 2026-12-07, Lead: GitHub Actions runs 47827220153 and 47834995454].
