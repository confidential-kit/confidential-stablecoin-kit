> **DRAFT, NOT SENT.** Target: an issue or question on OpenZeppelin/stellar-contracts, only after reading their CONTRIBUTING (issue and discussion first, no PR without an issue). The user decides (G-OUTREACH).

Question about the ZK switch for `stellar-confidential` (v0.8.0): the README says adopting the ZK-flavour verifier changes "the proving recipe and the verifier dependency, not the circuits or the verification keys".

While testing candidate ZK-flavour verifiers I measured that the six committed `.vk.bin` files are reproduced byte for byte by `bb write_vk -s ultra_honk --oracle_hash keccak` under nargo beta.9 and beta.11 (bb 0.87.0), and that `bb write_vk` has no `--zk` flag at this version. [FILL: confirm on all six, cite report hash].

Two questions, not claims: (1) once the verifier crate accepts both flavours (PR #38 infers the flavour from the proof length), is it intended that the registry keeps accepting non-ZK proofs, or should `verify_proof` require the ZK flavour? In my runs [FILL: result of ZKD-023] a non-ZK proof was [FILL: accepted/rejected] by [FILL: verifier]. (2) Is there a plan for where flavour enforcement lives (verifier crate, registry, or token)?

Everything above is from a test harness (evidence for reviewers, not an audit). Happy to share the reproduction steps.
