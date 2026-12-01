> **DRAFT, NOT SENT.** Do not send with [FILL] markers. Target: a comment on NethermindEth/rs-soroban-ultrahonk PR #38 or a new issue, at the user's choice (G-OUTREACH).

Hi, I have been testing UltraHonk verifiers for Soroban against OpenZeppelin's six confidential-token circuits (stellar-contracts v0.8.0, nargo 1.0.0-beta.11 / bb 0.87.0 with Keccak). The head of this PR (`de1dfa7`) is one of the verifiers in the matrix, next to `main` at `9aae958` as the non-ZK control.

What the harness does: it proves each circuit with and without `--zk`, checks the native `bb verify` result, then asks each verifier to accept or reject the same bytes, plus a set of tampered, truncated, wrong-public-input, wrong-circuit and wrong-flavour variants (verification-rejection tests only). It also records CPU and memory in the Soroban test host.

What it showed so far: [FILL: for each circuit, accept/reject agreement with bb; any case where this branch crashed instead of rejecting; CPU/memory figures and the base they were measured on].

What it does not show: that the port is sound or zero-knowledge, or anything about bb's `--zk` mode itself. It is evidence for review, not an audit.

If this is useful I can open the harness for you (repo link [FILL]) or send the matrix as a PR comment. If a rebased branch would be easier to review against these results, tell me what you would prefer. Thanks for the verifier; the OZ token depends on it.
