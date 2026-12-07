<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003 S8b-1 reviews (spec and security)

Saved by the Lead, 2026-12-07, condensed from two fresh-context read-only reviews of the uncommitted S8b-1 diff on HEAD f91116a (after the scope widening for `circuit.rs` and `flavour.rs`). Spec: no correctness finding. Security: no finding in S8b-1 scope; every hostile input tried is refused, no panic or unbounded work in the new readers, the B5 refusal path writes nothing. Both reviewers report that `cargo test --offline` on the touched crates passed in their own sessions. Those runs are not evidence: not a full run, logs not kept. The S8b-1 evidence run is the "Step S8b-1" section of `EVIDENCE.md`. Neither ran `zkd run`, a verifier or the network. No fix round needed.

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| D1 | spec I1 | Info | `circuit.rs` and `flavour.rs` each gain one doc sentence describing the swap; the scope widening says "No other change to those files" | User at sign-off |
| D2 | sec I1 | Info (older) | `Cell` accepts a missing `required_flavour`, `oracle_verdict`, `reject_kind`, `cpu_instructions`, `memory_bytes`; schema requires them; `RegressionRow` already refuses this | ZKD-026 (full validation, SPEC 3.4); out of M3 |
| D3 | sec I2 | Info (older) | Cell `oracle_verdict` accepts `crash`/`unsupported`; schema allows `accept`/`reject`/null | ZKD-026 |
| D4 | sec I3 | Info (older) | Unchecked schema patterns: cell `input_sha256`, verifier `rev`, `circuits_rev`, `generated_on`, `witness_hiding` ranges | ZKD-026 |
| D5 | sec I4 | Info | Adapter protocol objects accept unknown keys; string-only rule makes the adapter path stricter, refuses no legitimate response | Out of SPEC 3.4 rule; noted, no owner in M3 |
| D6 | sec I5 | Info (older) | Success path `std::fs::write` is not atomic and follows a symlink at `<out>/matrix.json` | S9 (run path), consider temp file + rename |
| D7 | sec I6 | Info | `lower_hex` error repeats the hostile string; memory proportional to input, no panic | Accepted |
| D8 | sec I7 | Info | Locked test uses `"zero_knowledge"` as a fake unknown key; a G-ZK grep may flag it | Claims auditor to confirm it is not a claim |

## Sign-off
- 2026-12-07, user (approval question in the session): S8b-1 signed off, including D1 (one doc sentence each in `circuit.rs` and `flavour.rs`), the extra test refusing an empty negative-case name (matches the schema), and the E2 rewording of the `/2` rendering clause in SPEC 3.4 and CONTRACT. Commit and push approved.
