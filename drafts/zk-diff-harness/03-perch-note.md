> **DRAFT, NOT SENT.** Target: the Perch maintainers (issue or other channel of the user's choice). G-OUTREACH.

Hi, I am testing ZK-flavour UltraHonk verifiers for Soroban on OpenZeppelin's six confidential circuits. Perch's `zk.rs` (repo `2258433`) is in the matrix, built as a pinned git dependency (nothing copied). [FILL: results: agreement with bb per circuit, mutation results, CPU/memory on OZ's circuits versus the 131.0M figure in `docs/zk/measurements.md`, labelled as a different circuit].

Two things that might help you: the harness has a hash-pinned toolchain installer in the same spirit as your `scripts/zk-toolchain.sh`, and a list of ZK-only proof fields mutated one by one. If you plan a delta audit, the matrix may be useful input. It is evidence for reviewers, not an audit, and I have not looked at whether you intend to upstream the delta to Nethermind. Tell me if you would rather I did not test or cite Perch.
