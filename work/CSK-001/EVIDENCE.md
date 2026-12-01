<!-- SPDX-License-Identifier: Apache-2.0 -->
# Evidence: CSK-001 (M1, backup part)
Recorded by the Lead, 2026-11-26. The scaffold itself is commit `e9be053` (2026-11-24). This file covers only the backup tarball, which the scaffold commit did not include.

| # | Command | Exit | Start | Result |
|---|---|---|---|---|
| 1 | `tar --exclude=target --exclude=node_modules --exclude=.cache --exclude=.tools --exclude=.toolchain --exclude=work --exclude=dist -czf backups/csk-sources-2026-11-26.tar.gz -C projects zk-diff-harness confidential-engine confidential-viewer` (run from `stellar-institutional-kit/`) | 0 | 2026-11-26 13:47 +01:00 | 19,282,521 B |
| 2 | `sha256sum backups/csk-sources-2026-11-26.tar.gz` | 0 | 13:48 | `a46dc7f3b8647c6cd1c3a0d5e1d173dfd7496591aff76c1d6cb12e5b7f34bfbe` |
| 3 | `tar -tzf ... \| wc -l` | 0 | 13:48 | 585 entries: 205 zk-diff-harness, 193 confidential-engine, 187 confidential-viewer |
| 4 | `tar -tzf ... \| grep -cE '/(target\|node_modules\|\.cache\|\.tools\|\.toolchain\|work)/'` | 1 (no match) | 13:48 | 0 excluded paths present |
| 5 | `tar -tzf ... \| grep -iE '\.env\|\.key$\|secret\|demo-keys\|\.pem'` | 1 (no match) | 13:48 | no key or env files (G-SECRETS) |

Location: `stellar-institutional-kit/backups/csk-sources-2026-11-26.tar.gz`, outside this repository and outside git.

## Not run, and why
- No restore test (untar into a scratch directory and build). Cheap to add if wanted.
- `--exclude=dist` was added beyond the milestone list (built output, MIGRATION "never copied").

## What this does not establish
- Only the three source projects as they were on 2026-11-26 13:47. It is not off-machine; a disk failure loses it with the sources.
