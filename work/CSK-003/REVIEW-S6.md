<!-- SPDX-License-Identifier: Apache-2.0 -->
# Review: CSK-003 step S6 (re-pin nethermind_pr38)
2026-12-04. Two fresh-context reviewers (spec, security). Summarised and saved by the Lead.

**No code defects.** All pinned copies agree; probe error mapping keeps every reject a reject; no new advisories or non-permissive licences.

| # | From | Finding | Disposition |
|---|---|---|---|
| F1 | spec | Upstream API change found in S6, not in S0; AC2 asks for user re-approval. | UPSTREAM-FACTS addendum written. User asked 2026-12-04 (see CONTRACT). |
| F2 | spec | `PROVENANCE.md` still names the old pr38 pin and three SDK majors. | S10. Also `ARCHITECTURE.md` line 38 ("three verifiers"): outside contract scope, M6. |
| F3, L1 | both | Lockfile diff and `cargo audit` not yet in EVIDENCE. | Verifier at S11 (logs `lockdiff-S6.log`, `audit-S6.log`). |
| L2 | security | `build-adapters.sh --check` lacks `--locked` (pre-existing). | Follow-up, M6. `check.sh` runs `--locked`. |
| I3 | security | README says "fix" without "upstream, not reviewed by us". | S10. |
| note | spec | pr38 cost figures now on soroban-env-host 28; not comparable with the 2026-11-08 pr38 costs. | S10 report wording; M13. |
| note | spec | `pins check` does not compare `soroban_sdk_major`. | Recorded, not in scope. |
