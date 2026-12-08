# zk-diff-harness: TASKS

Rules: `docs/AGENT_GUIDE.md` ("How to take work"). Pick the lowest-numbered `TODO` whose dependencies are `DONE`; set `IN-PROGRESS (date)`; finish with `DONE (date) note`. Definition of done: `scripts/check.sh` passes, plus the ticket's own test command. Sizes are `[E]` (estimate by the scaffold author, not measured): S = about half a day, M = about one day, L = one to two days.

Statuses at scaffold time (2026-10-31): every ticket is `TODO`. Things the scaffold already provides are listed under **Scaffold gives** so nobody redoes them. Tickets ZKD-001..ZKD-009 can start immediately (their dependencies are scaffold artefacts); ZKD-001..ZKD-006 prove the architecture end to end for `register`.

Status at 2026-11-08 (MVP session): M0 to M3 core is DONE or PARTIAL (see each ticket); the full run is recorded in `reports/latest/`. Remaining TODO tickets are outside the MVP path: ZKD-002 (online pin check), 013 (report golden test), 024 (per-field ZK mutations), 026 (JSON Schema validation), 027 (drafts refresh, draft only), 028 (reproduction guide: DEMO.md covers it for now), 030 to 034 (spikes and extensions). No gate is blocking any ticket.

Blocked-by-gate notes: none of these tickets opens or relies on an open gate. Anything that needs contacting Nethermind, OZ or Perch is in ZKD-027 as draft text only (G-OUTREACH).

## Cross-project requests
None. (Programme-doc requests are listed in the scaffold report: `docs/THIRD_PARTY.md` rows for git dependencies and downloaded tools, and the nargo beta.9 vs beta.11 note in `docs/CONVENTIONS.md`.)

---

## M0: foundations (start now)

### ZKD-001 Evidence notice conformance
- Deps: none. Size S. Files: `crates/zkd-cli/src/main.rs`, `crates/zkd-report/src/lib.rs`, new `crates/zkd-cli/tests/notice.rs`.
- Scaffold gives: `EVIDENCE_NOTICE`, `G_ZK_STATUS`, banner on every invocation, report refusal without notice.
- Do: add an integration test that runs every `zkd` subcommand with `--help`-free minimal args and asserts both notice strings appear on stderr; assert `report.md` first 5 lines contain the notice; assert the JSON has `notice` and `gate_status`.
- Acceptance: `cargo test -p sik-zkd-cli notice` passes; removing the banner call makes it fail.
- Test: `cargo test --workspace`. Status: DONE (2026-11-08) `crates/zkd-cli/tests/notice.rs`: notice and gate line on stderr for 7 subcommands, in report.md head and report.json; a softened notice is refused.

### ZKD-002 Online pin verification and adapter builds
- Deps: none. Size M. Files: `crates/zkd-cli/src/pins_check.rs`, `scripts/build-adapters.sh`, `adapters/*/Cargo.lock` (new, committed), `PROVENANCE.md`.
- Scaffold gives: pins, offline `zkd pins check`, three adapters that type-check against their pinned commits (`cargo check` verified 2026-10-31: perch-zk 12m00s, nethermind-main 9m37s, nethermind-pr38 12m46s; lockfiles exist, uncommitted until this ticket).
- Do: (1) add `zkd pins verify --online`: for each active pin run `git ls-remote` and `gh api repos/..` (or the git protocol only) to confirm the commit exists, report licence and last push, fail if the commit is not reachable; (2) run `scripts/build-adapters.sh --check`, commit the three `Cargo.lock` files; (3) record wall time and any resolver problem in `PROVENANCE.md`.
- Acceptance: `zkd pins verify --online` exits 0; `scripts/build-adapters.sh --check` exits 0 for all three; lockfiles committed.
- Test: `scripts/build-adapters.sh --check && cargo run -q -p sik-zkd-cli -- pins verify --online`. Status: TODO.

### ZKD-003 Toolchain script verification and bb help capture
- Deps: none. Size S. Files: `scripts/zk-toolchain.sh`, `fixtures/toolchain-help/*.txt` + `*.provenance.json`, `crates/zkd-driver/src/toolchain.rs`.
- Scaffold gives: the script (profiles `oz`, `nethermind`; hash verified before unpack; `--check`), exercised on linux-x86_64 on 2026-10-31 for both profiles (3.5 min on a 20 KiB/s link).
- Do: run it on macOS if available (else leave the two darwin hashes as `perch_script+github_api_digest` and say so); capture `bb --version`, `bb prove --help`, `bb verify --help`, `bb write_vk --help` into fixtures with provenance; add a test that parses the captured help and asserts the flags the builders use exist (`--zk`, `--oracle_hash`, `-k -p -i`, `-b -w -o`).
- Acceptance: `cargo test -p sik-zkd-driver help_flags` passes; fixtures have provenance files.
- Test: `cargo test -p sik-zkd-driver`. Status: DONE (2026-11-08) toolchain installed by the script into `.toolchain/` (SHA-256 verified, 11m38s for oz, beta.9 for nethermind); help text in `fixtures/toolchain-help/` with provenance; `help_flags_cover_every_flag_the_builders_emit`. macOS not run: darwin hashes stay as `perch_script+github_api_digest`.

### ZKD-004 VK reproduction regression (both profiles)
- Deps: ZKD-003. Size M. Files: new `crates/zkd-driver/src/vkrepro.rs`, `crates/zkd-cli` subcommand `circuits reproduce-vks`, `scripts/fetch-circuits.sh`.
- Scaffold gives: manual evidence (2026-10-31): under both `oz` and `nethermind` profiles `nargo compile --package circuit_<name>` + `bb write_vk -s ultra_honk --oracle_hash keccak` reproduces all six committed `.vk.bin` byte for byte (SHA-256 equal to `pins/circuits.json`).
- Do: automate it: for each profile, for each circuit, compile in a scratch copy of the checkout, write the VK, hash, compare; also run OZ's own packing path (no `--oracle_hash`, strip bytes 32..36) and assert it gives the same bytes; print a table.
- Acceptance: `zkd circuits reproduce-vks --profile oz` and `--profile nethermind` exit 0 and list 6/6 equal; deliberately corrupting a pin makes it exit 1.
- Test: `scripts/fetch-circuits.sh && eval "$(scripts/zk-toolchain.sh)" && cargo run -q -p sik-zkd-cli -- circuits reproduce-vks`. Status: DONE (2026-11-08) `zkd circuits reproduce-vks`: 6/6 byte-identical under both `oz` and `nethermind` profiles (`reports/vk-reproduction/*.tsv`); also the ignored test `native_all_vks_reproduce_the_committed_keys`. Not automated: OZ's own no-`--oracle_hash` packing path (strip bytes 32..36).

### ZKD-005 Spike: where do witnesses for the other five circuits come from?
- Deps: ZKD-003. Size L. Files: `docs/` note in this project (`docs/witness-source.md`), `fixtures/witnesses/` (synthetic only), `TASKS.md`.
- Question: how do we obtain valid witnesses (`Prover.toml`) for `withdraw`, `transfer`, `spender_transfer`, `set_spender`, `clawback` without hand-writing Grumpkin/Poseidon2 code and without real keys? Known: `register` is solvable from OZ's published fixtures (`scalar_mul.json`, `vk_from_sk.json`, `pvk_from_vk.json`; solved by `nargo execute` 2026-10-31).
- Options: (A) run `brozorec/stellar-confidential-token-sdk` witness builders (`src/witness/*.ts`, MIT, pinned commit `aad1706`) in a throwaway Node script that writes `Prover.toml` per circuit (dependency, not copied code; install cost: a pnpm git-install of it took over 4.5 minutes and did not finish on the scaffold author's 20 KiB/s link, so budget for it); (B) extract inputs from each circuit's `src/tests.nr` (`nargo test --show-output` printing values) into `Prover.toml`; (C) write a minimal Noir "witness exporter" test per circuit.
- Decision rule: choose (A) if it installs and its witnesses make `nargo execute` succeed for all five and `bb verify` accept the resulting proofs; else (B); (C) only if both fail. Prefer the option that adds no hand-written cryptography to this repo (G-CRYPTO). Record the decision, the evidence (commands, hashes) and the fallback in `docs/witness-source.md`.
- Acceptance: `docs/witness-source.md` exists with a decision; `fixtures/witnesses/<circuit>.toml` (+provenance) for every circuit the decision covers; `nargo execute` solves each.
- Test: `for c in withdraw transfer spender_transfer set_spender clawback; do nargo execute --package circuit_$c w0; done` inside the checkout. Status: DONE (2026-11-08) option (B), automated: `sik-zkd-driver::witness` reads OZ's `matches_fixture` tuple; decision and evidence in `docs/witness-source.md`. Prover.toml files are written to `work/` (not committed: OZ test vectors stay in OZ's repo).

### ZKD-006 Register end to end, natively
- Deps: ZKD-003. Size M. Files: `fixtures/register/*`, `scripts/capture-register.sh`, `crates/zkd-driver/tests/native_register.rs` (ignored unless `NARGO`/`BB` set).
- Scaffold gives: manual evidence (2026-10-31): proofs 14,592 B (non-ZK) and 16,224 B (ZK); public inputs 192 B; two non-ZK proofs identical, two ZK proofs differ in 281 of 507 words; `bb verify` accepts matching flavour and rejects the other ("bad proof serde").
- Do: script it; store the proofs/VK/public inputs for one witness under `fixtures/register/` with a provenance file (tool versions, commit, command lines, SHA-256s, date); add the native test asserting sizes, determinism and cross-flavour rejection. Fixtures are synthetic (`sk = 0xdead`); say so in the provenance (G-SECRETS).
- Acceptance: test passes with the toolchain installed and is skipped (not failed) without it; provenance validates against `fixtures/PROVENANCE-FORMAT.md`.
- Test: `eval "$(scripts/zk-toolchain.sh)" && cargo test -p sik-zkd-driver -- --ignored native_register`. Status: DONE (2026-11-08) as the ignored native test `native_all_prove_and_verify_both_flavours` (covers register and the other five). Proof files are not committed as fixtures; every run records input SHA-256s instead.

### ZKD-007 `BbProofGenerator::prove`
- Deps: ZKD-006. Size M. Files: `crates/zkd-driver/src/proofgen.rs`, `crates/zkd-driver/src/commands.rs`.
- Do: implement `prove` with `std::process::Command` using the existing builders: `nargo execute`, `bb prove` (flag per flavour), read `proof`, `public_inputs`, write/read the VK with `--oracle_hash keccak`; scratch dirs under `work/`; return `ProofArtifact`. Add a `CommandRunner` seam so unit tests use a fake.
- Acceptance: with the toolchain, proving `register` in both flavours returns artifacts whose lengths equal `ProofFlavour::proof_bytes()` and VK equals the pinned VK (SHA-256); unit tests with the fake runner cover argument order and error mapping.
- Test: `cargo test -p sik-zkd-driver` and the ignored native test. Status: DONE (2026-11-08) `BbProofGenerator` with a `CommandRunner` seam; 3 fake-runner unit tests; paths made absolute; CRS dir `.cache/bb-crs`.

### ZKD-008 Adapter `nethermind_main`: verify + metering spike
- Deps: ZKD-006. Size L. Files: `adapters/nethermind-main/{Cargo.toml,src/main.rs}`, `docs/metering.md`.
- Spike question: which `soroban-sdk` 28 test API gives CPU instructions and memory charged to one call (for example `env.cost_estimate().budget()` after `reset_unlimited`, `Env::default()` with `testutils`)? Decision rule: use the budget API that attributes cost to the `verify` call only; if only whole-`Env` totals exist, measure VK-load and verify separately and subtract. Record which API and the SDK version in `docs/metering.md`.
- Do: add `soroban-sdk = { version = "=28.0.0", features = ["testutils"] }`; implement `verify`: hex-decode, `Env::default()`, `Bytes`, `UltraHonkVerifier::new` then `.verify`, map `VkLoadError`/`VerifyError` to `RejectKind` (`InvalidInput`, `SumcheckFailed`, `ShplonkFailed`; `VkLoad`), fill CPU/memory. Handle `require_flavour = zk` as `Unsupported`.
- Acceptance: the `register` non-ZK artifact from ZKD-006 returns `accept` with CPU in the tens of millions (published figure for non-ZK: about 80M on Nethermind's optimised build [S: Nethermind blog 2026-08-04]; record what you measure); the ZK artifact returns `reject`.
- Test: `scripts/build-adapters.sh && echo '{...}' | target/adapters/zkd-adapter-nethermind-main` (JSON built by `fixtures/register/request-*.json`). Status: DONE (2026-11-08) probe contract + host adapter on soroban-sdk 28; non-ZK register 79.6M CPU / 3.7 MB in the test host [P: reports/latest]; metering API in `docs/metering.md`.

### ZKD-009 Host hardening
- Deps: none. Size M. Files: `crates/zkd-verifiers/src/lib.rs`.
- Scaffold gives: crash classification for non-zero exit, unparseable output, missing binary.
- Do: wall-clock timeout (default 120 s, configurable) that kills the child and reports `crash` with "timeout"; capture the first 4 KiB of stderr into `detail` for crashes; Linux `ulimit -v` style address-space cap via `pre_exec`-free means (`prlimit` command wrapper or a documented env var honoured by adapters) so a runaway verifier cannot exhaust the machine; tests with `sh` fakes for hang, abort (`kill -SEGV $$`), huge output.
- Acceptance: new tests for timeout, signal exit, 10 MB stdout; no test sleeps longer than 3 s.
- Test: `cargo test -p sik-zkd-verifiers`. Status: DONE (2026-11-08) timeout + kill, bounded stdout (1 MiB) and stderr (4 KiB, in crash detail), signal named, self-reported crash refused; tests for hang, SIGSEGV, 10 MB stdout; reopened 2026-12-07 (CSK-005).

- Reopened 2026-12-07 as CSK-005: the timeout killed only the direct child, so a grandchild holding the output pipes kept `verify` waiting (reproduced on Fedora, `work/CSK-005/logs/red.log` AC2 [P 2026-12-07]; the ubuntu-24.04 CI failure is attributed to dash as `/bin/sh` forking `sleep` [I] until CSK-005 AC9). See `work/CSK-005/`.
- CSK-005 claims follow-ups (Info, 2026-12-07): F9, the locked test header and the CSK-005 title say "stops the whole process group"; SPEC now says the group is sent `SIGKILL` with exceptions (needs a user-run locked-test edit). F10, I9 lists a traced process as an exception to "has been sent `SIGKILL`"; it is sent the signal but may not die, so the clause belongs in the slow-death caveat (frozen SPEC: Spec owner and user approval). K5, the drop-guard comments in all three CSK-005 locked test files ("nothing a test starts outlives it") overstate: the guard tries for 2 s and finds only processes still in the scratch directory (user-run locked-test edit, fold with F9). Same user-run script (added 2026-12-08, CSK-003 S8b-2a claims audit F10 in `work/CSK-003/REVIEW-claims.md`): the comment at `crates/zkd-cli/tests/report_regression_checks.rs:9-10` (locked in `work/CSK-003/tests.lock`), "(today `zkd report` renders every row and exits 0)", is stale since S8b-2a.
- Follow-up (CSK-005 D2, TODO): a descendant that closes its pipes and outlives an adapter's NORMAL exit is not stopped; decide whether to signal the group after every request (pid-reuse risk to weigh).
- Follow-up (CSK-005 R7, TODO): host threads, fds and request memory stay held while a descendant keeps an adapter pipe open, and can accumulate across one run's requests (SPEC 3.2 "Not guaranteed").
- Follow-up (CSK-005 R9, TODO): an `info()` timeout reports "bad info reply" without saying "timeout".
- Follow-up (CSK-005 R10, TODO, existed before): the timeout detail uses whole seconds, so sub-second timeouts read "timeout after 0s".
- Follow-up (CSK-005 R11, TODO, existed before): raw stderr bytes (NUL, control, escape sequences) are copied unescaped into `detail`; `info()` accepts an Info reply whatever the exit status.
- Follow-up (L1, TODO, added 2026-12-08 from CSK-003 S8b-2a; id given here, not a CSK-005 review id): `process_group_timeout` (CSK-005, locked) failed 3 of 6 tests (ac4, ac5, ac7) in one full workspace run under 1-minute load ~17 on 4 CPUs (`work/CSK-003/EVIDENCE.md`, Step S8b-2a, row 2); passed in two later full runs (rows 5 and 6) and in three runs alone by the Lead (load 11.7-13.1; `work/CSK-003/logs/lead-s8b2a-pgt-rerun.log`, which records no command, pipefail, HEAD or exit status, so information, not evidence; claims audit F3). The 300 ms adapter timeout and 3 s return bound can fail under heavy load [I]. Look at it after M3; any change to the locked test is user-run.

## M1: three verifiers, one circuit, first report

### ZKD-010 Adapter `perch_zk`: verify
- Deps: ZKD-008. Size M. Files: `adapters/perch-zk/*`.
- Do: as ZKD-008 with soroban-sdk 27.0.6 and both verifier types: non-ZK proofs through `UltraHonkVerifier`, ZK through `UltraHonkZkVerifier`; if `require_flavour` is `None`, choose by proof length (456 vs 507 words) and say so in `detail`.
- Acceptance: `register` non-ZK and ZK artifacts accept; CPU recorded (Perch self-reports 131.0M / 5.3 MB for its ZK adapter on its own circuit [S: perch docs/zk/measurements.md, unreproduced]; ours is a different circuit, do not compare as equal).
- Test: as ZKD-008. Status: DONE (2026-11-08) perch_zk adapter (soroban-sdk 27.0.6) accepts both flavours on all six circuits; ZK 112.3M to 116.3M CPU in the test host (different circuit from Perch's self-report; not compared as equal).

### ZKD-011 Adapter `nethermind_pr38`: verify
- Deps: ZKD-008. Size M. Files: `adapters/nethermind-pr38/*`.
- Do: soroban-sdk 26.0.1; `UltraHonkVerifier::verify(&env, proof, pis)` (infers flavour) and `verify_with_flavor` when `require_flavour` is set; map `VerifyError`.
- Acceptance: `register` both flavours accept; with `require_flavour` set to the other flavour the result is `reject` (`invalid_input`).
- Test: as ZKD-008. Status: DONE (2026-11-08) nethermind_pr38 adapter (soroban-sdk 26.1.1) accepts both flavours on all six circuits; `require_flavour` mismatch rejects (flavour-enforcement family).

### ZKD-012 Positive runner and exit codes
- Deps: ZKD-007, ZKD-008, ZKD-010, ZKD-011. Size M. Files: `crates/zkd-harness/src/run.rs`, `crates/zkd-cli/src/main.rs`.
- Do: implement the positive part of `run` for `--circuits register`: prove both flavours, run all adapters, native oracle verdict, `Cell` with `expected_for_valid_proof`; `zkd run` exits 1 on violations unless `--allow-violations`; write `matrix.json`.
- Acceptance: matrix has 3 verifiers x 2 flavours = 6 cells for `register`; `nethermind_main` + ZK proof = `reject` (expected), others accept; schema `required` test still passes.
- Test: `cargo run -q -p sik-zkd-cli -- run --circuits register --out work/m1`. Status: DONE (2026-11-08) positive runner inside `zkd run`; exits 1 on violations unless `--allow-violations`.

### ZKD-013 First real report
- Deps: ZKD-012. Size S. Files: `crates/zkd-report`, `reports/` (new), `fixtures/report-golden/`.
- Do: golden-file test for the Markdown of a synthetic matrix; generate and review the first real `register` report; fix wording so no sentence implies zero-knowledge assurance; commit under `reports/2026-MM-DD-register/`.
- Acceptance: golden test passes; `grep -ni "zero-knowledge" report.md` shows only the notice, the disclaimer and the gate line.
- Test: `cargo test -p sik-zkd-report`. Status: TODO.

## M2: all six circuits

### ZKD-014 Witnesses for the five remaining circuits
- Deps: ZKD-005. Size L. Files: `fixtures/witnesses/*`, `scripts/capture-witnesses.sh` (per the ZKD-005 decision).
- Acceptance: `nargo execute` solves all six; provenance lists generator, commit, seed. Test: `scripts/capture-witnesses.sh --check`. Status: DONE (2026-11-08) via ZKD-005; `zkd circuits witness` writes the six Prover.toml files. `nargo execute` solves all six (native test).

### ZKD-015 Proofs for all six circuits and both flavours, native oracle
- Deps: ZKD-007, ZKD-014. Size M. Files: `crates/zkd-driver`, `fixtures/proofs/` (git-ignored if large; manifest committed).
- Do: for each circuit and flavour: prove, `bb verify`, assert length (14,592 / 16,224 B), assert public-input byte length equals `CircuitSpec::public_inputs_bytes()` (6, 16, 25, 25, 26, 11 words), assert VK equals the pinned SHA.
- Acceptance: 12/12 native verifications pass; the manifest of SHA-256s is committed. Test: `cargo test -p sik-zkd-driver -- --ignored native_all`. Status: DONE (2026-11-08) 12/12 native proofs verify with `bb verify` and fail under the other flavour (93.6 s). The SHA-256 manifest is the `input_sha256` column of each run's matrix.json.

### ZKD-016 Full positive matrix with metering
- Deps: ZKD-012, ZKD-015. Size M. Files: `crates/zkd-harness/src/run.rs`.
- Acceptance: 6 circuits x 3 verifiers x 2 flavours = 36 cells with `cpu_instructions` set for every `accept`; `budget::summarise` shows each verifier against 400M / 40 MiB; the 2^13 circuits (register, clawback) cost less than the 2^14 ones for each verifier or the report says otherwise. Test: `zkd run --out work/m2`. Status: DONE (2026-11-08) 36 positive cells, CPU and memory for every accept (all below 400M / 40 MiB); 2^13 circuits (register, clawback) are cheaper than the 2^14 ones for every verifier [P: reports/latest/report.md].

### ZKD-017 Oracle agreement analysis
- Deps: ZKD-016. Size S. Files: `crates/zkd-harness/src/differential.rs`, report section.
- Do: add `Agreement` per case against the native verdict; report "agrees with bb" per verifier and list every disagreement (with the case bytes' SHA-256 for reproduction).
- Acceptance: the report has an agreement column; unit tests for disagreement detection. Test: `cargo test -p sik-zkd-harness`. Status: DONE (2026-11-08) agreement table in report.md and the page; 60 disagreements, all `extend_proof` (bb accepts trailing bytes, ports reject), listed with input SHA-256.

### ZKD-018 Public-input handling matrix
- Deps: ZKD-016. Size M. Files: `crates/zkd-harness/src/negative.rs`, report.
- Do: run the public-input mutations (count, order via `SwapPublicInputs` for each pair of adjacent same-typed words per circuit, canonicality, alignment) on all verifiers and tabulate reject classes; add the per-circuit input tables from OZ `docs/protocol/operations/*.md` as comments only (no copied text beyond names).
- Acceptance: a table "public-input handling" in the report; any `accept` of a permuted vector is an immediate finding routed to the user. Test: `zkd run --suite public-inputs`. Status: DONE (2026-11-08) public-input mutations (value, order, count, alignment) in every run: 360 cells, 360 rejected, 0 accepted. Reported as one case family, not as a per-reject-class table (not built).

## M3: negative tests, VK equality, witness hiding

### ZKD-019 Seeded fuzz-lite
- Deps: ZKD-016. Size S. Files: `crates/zkd-harness/src/negative.rs`.
- Do: deterministic xorshift (no new dependency) single-bit flips at N random positions per proof (default 64, `--fuzz-seed`); property: never `accept`, never `crash`; seed in the report.
- Acceptance: reproducible with the seed; a unit test with a fake verifier that accepts one flipped position is reported. Test: `cargo test -p sik-zkd-harness fuzz`. Status: DONE (2026-11-08) seeded single-bit flips, 32 per base proof, seed 0x5eed20261108 recorded in the report; 1,152 cells, 0 accepted, 0 crashed.

### ZKD-020 Orchestration (`harness::run::run` and `zkd run`)
- Deps: ZKD-016. Size M. Files: `crates/zkd-harness/src/run.rs`, CLI.
- Do: replace the `todo!` with the full plan: prove, positive, negative suites (ZKD-022..024), VK equality (ZKD-021), witness hiding (ZKD-025), budget; progress on stderr; `--circuits/--verifiers/--repeats/--out/--allow-violations`.
- Acceptance: one command produces `matrix.json`, `report.md`, `report.json`. Test: `zkd run --out work/full && zkd report ...`. Status: DONE (2026-11-08) `zkd run` end to end: prove, positive, negative, cross, witness hiding, budget; 756 cases / 2,268 cells / 0 violations in 800 s -> `reports/latest/`.

### ZKD-021 VK equality across flavours (automated)
- Deps: ZKD-004, ZKD-016. Size S. Files: `crates/zkd-harness/src/differential.rs`.
- Do: for each circuit assert VK(non-ZK recipe) == VK(ZK recipe) == committed key; assert each flavour-claiming verifier accepts both flavours with that one key; report as the "OZ claim check".
- Acceptance: 6/6 equal or the exact differing offsets are reported. Test: unit tests plus `zkd run`. Status: PARTIAL (2026-11-08) the run rebuilds all six VKs with `bb write_vk` and compares to OZ's committed keys (6/6 equal); every ZK port accepts both flavours with that one key. Not built: a separate non-ZK recipe vs ZK recipe diff (bb 0.87.0 `write_vk` has no `--zk` flag).

### ZKD-022 Standard mutation suite across the matrix
- Deps: ZKD-016. Size M. Files: `crates/zkd-harness/src/run.rs`, `negative.rs`.
- Acceptance: every mutation in `standard_suite` x 6 circuits x 2 flavours x 3 verifiers is run; zero `accept`; every `crash` is listed as a violation with the mutation name. Test: `zkd run --suite negative`. Status: DONE (2026-11-08) standard mutation suite across 6 circuits x 2 flavours x 3 verifiers: 0 accepted, 0 crashed.

### ZKD-023 Cross cases
- Deps: ZKD-016. Size M. Files: `negative.rs`, `run.rs`.
- Do: build `ProofFromOtherCircuit` and `VkFromOtherCircuit` for adjacent circuit pairs with equal log-size and with different log-size; `NonZkProofToZkVerifier` via `require_flavour`; `ZkProofToNonZkVerifier` to every verifier (control must reject).
- Acceptance: the report states, for each verifier, whether a non-ZK proof is accepted where ZK was required (the property OZ's registry would need to enforce). Test: `zkd run --suite cross`. Status: DONE (2026-11-08) cross-circuit (72 cells, 72 rejected) and flavour-enforcement (72 cells: 60 rejected, 12 no entry point on the non-ZK control) families.

### ZKD-024 Spike: per-field ZK-only mutations
- Deps: ZKD-016. Size L. Files: `docs/zk-proof-layout.md`, `negative.rs`.
- Question: at which 32-byte word offsets do the ZK-only proof elements sit (Libra commitments and sum and evaluation, Gemini masking commitment and evaluation, small-subgroup IPA evaluations, ninth univariate evaluations), for bb 0.87.0 `UltraKeccakZKFlavor`? Decision rule: derive offsets from `bb`'s `ultra_keccak_zk_flavor.hpp` transcript deserialisation and cross-check each offset empirically: flipping that word must make native `bb verify` fail; two verifiers' parsers must agree with the layout. Where they disagree, that is a finding.
- Do: add `ZkField` mutations for each element; run them.
- Acceptance: `docs/zk-proof-layout.md` with the table; all ZK-only mutations rejected by native `bb` and every verifier claiming ZK. Test: `zkd run --suite zk-fields`. Status: TODO.

### ZKD-025 Witness-hiding statistic run
- Deps: ZKD-015. Size S. Files: `run.rs`, report.
- Acceptance: N=5 proofs per circuit and flavour; non-ZK rows `distinct == 1`; ZK rows `distinct == 5`; report prints the disclaimer; `matches_expectation` false triggers a violation line. Test: `zkd run --suite witness-hiding`. Status: DONE (2026-11-08) 5 proofs per circuit and flavour: non-ZK distinct 1, ZK distinct 5, disclaimer printed.

## M4: report and review package

### ZKD-026 JSON Schema validation
- Deps: ZKD-013. Size S. Files: `crates/zkd-report/Cargo.toml` (add `jsonschema` as dev-dependency), tests.
- Acceptance: the sample and a real matrix validate against `schemas/result-matrix.schema.json`; a matrix with an unknown verifier id fails. Test: `cargo test -p sik-zkd-report`. Status: TODO.

### ZKD-027 Upstream drafts (draft only)
- Deps: ZKD-020. Size S. Files: `drafts/*.md`.
- Scaffold gives: three drafts with the banner "DRAFT, NOT SENT".
- Do: update the drafts with the real numbers; keep them short, specific and non-exploit; mark the sections the user must decide. Never post (G-OUTREACH). The user sends them.
- Acceptance: every draft starts with the banner and cites report hashes; no claim of zero-knowledge. Test: `grep -L "DRAFT, NOT SENT" drafts/*.md` prints nothing. Status: TODO.

### ZKD-028 Reproduction guide and CI recipe
- Deps: ZKD-020. Size S. Files: `docs/REPRODUCE.md`, `docs/ci-example.yml` (not enabled).
- Acceptance: a stranger can follow it from a clean machine; cache keys for `.toolchain/`, CRS, cargo; wall time recorded. Test: dry-run the steps in a clean container if available, else say not verified. Status: TODO.

### ZKD-029 Budget table and comparison with self-reported numbers
- Deps: ZKD-016. Size S. Files: report.
- Acceptance: per verifier x circuit CPU/memory table; side notes comparing with PR #38's stated 135.1M CPU / 7.17 MB [P: PR body] and Perch's 131.0M / 5.3 MB [S: unreproduced], labelled "different circuit / different base", never "confirmed". Test: report golden. Status: PARTIAL (2026-11-08) per verifier x circuit CPU/memory table and self-reported side notes in the report; no golden-file test.

### ZKD-030 Spike: flavour enforcement in the OZ verifier wiring
- Deps: none. Size M. Files: `docs/flavour-enforcement.md`.
- Question: does OZ's `ConfidentialVerifier::verify_proof` (and the example verifier contract) enforce a flavour, or would a registry that depends on a "both flavours" crate silently keep accepting non-ZK proofs after the ZK switch? [I: `zk_verifier_deep_dive.md` section 4 says unspecified]. Read `packages/confidential/src/verifier/{mod.rs,storage.rs}` at the pinned commit; combine with ZKD-023 results.
- Decision rule: if nothing enforces the flavour, write it up as a review item (not a bug claim) with the exact code path and the harness evidence.
- Acceptance: the note cites file and line at the pinned commit. Test: none (document); reviewed by the user. Status: TODO.

### ZKD-031 Second matrix: other candidates
- Deps: ZKD-020. Size L. Files: `pins/verifiers.json`, new adapters, `docs/second-matrix.md`.
- Do: decide per candidate. `boundless_bb4` needs nargo 1.0.0-beta.21 + bb 4.2.1 and fresh VKs (1,888 bytes): a separate profile and matrix, never mixed with OZ's committed VKs. `zicket_ultrazk`: crate-level MIT, one fixture circuit. `ghxst_verifier`: excluded (no licence) unless the user obtains permission.
- Acceptance: a written decision per candidate; for any adopted one, a pin, an adapter and a matrix. Status: TODO.

### ZKD-032 Re-run on moved pins and report diff
- Deps: ZKD-020. Size M. Files: `crates/zkd-report`, CLI `zkd report-diff`.
- Do: compare two `report.json` files; list changed verdicts, new violations, CPU deltas over 5%; and `zkd pins bump <id> <sha>` helper that edits the three places consistently.
- Acceptance: diff of two synthetic matrices in a golden test. Test: `cargo test -p sik-zkd-report diff`. Status: TODO.

### ZKD-033 Spike: bb version drift
- Deps: none. Size M. Files: `docs/bb-drift.md`.
- Question: if Nethermind or OZ move off bb 0.87.0 (Aztec is at v6.0.0 as of 2026-10-22 [P: nethermind_zk_stance.md]; Boundless branch uses 4.2.1), what changes for this harness (proof length, VK length, flags)? Decision rule: read-only comparison of release notes and, if a newer bb asset is hash-pinnable, run `write_vk`/`prove` once for `register` and record sizes. Do not change the main matrix pin.
- Acceptance: the note lists measured sizes for at least one newer bb or states it could not be measured. Status: TODO.

### ZKD-034 Upstream-review package
- Deps: ZKD-020, ZKD-027. Size S. Files: `reports/`, `docs/REVIEW-PACKAGE.md`.
- Do: a single folder a reviewer can open: report.md, report.json, pins, exact commands, caveats; list "what we did not check" (soundness proof, full transcript review, audit, bb ZK mode itself, mainnet).
- Acceptance: the folder renders without the repo; every number in it is traceable to `matrix.json`. Status: TODO.

## Fix pass 2026-11-08 (post-audit)
- DONE: headline now `0 of 2,220 exercised negative cells` (12 not-applicable cells reported separately) in web, PITCH.md, MVP-PLAN.md; run duration documented as 800 s everywhere; tool paths redacted in `zkd run` output, `reports/latest/run.json` and `web/src/data/report.json`; `native.rs` ignored tests now panic without NARGO/BB/checkout; README claims tagged [S] and dated; stale 2026-10-31 verification section removed; favicon and noscript added.
- OPEN (before hosting): lazy-load `report.json` to cut the 705 kB chunk; run `pnpm audit` online and `cargo audit` on each adapter lockfile.
- VERIFIED (second fix pass, 2026-11-08): `scripts/check.sh` green (80 tests); native `--ignored` tests pass with the toolchain (12/12 proofs, 6/6 VKs, 50 s) and panic without it; `pnpm demo:data` byte-identical to committed `report.json`; `pnpm test` 5/5; `pnpm build` ok; no home path in `reports/latest`, `web/src` or `web/dist`; headline renders `0 of 2,220 run`. `docs/screenshots/` full-page and top shots regenerated from the current build (cost/explorer crops predate the headline change but do not show it).
- FIXED: `web/scripts/screenshot.mjs` used fixed ports and could silently capture another process's server on a shared machine; ports now come from `PREVIEW_PORT`/`CDP_PORT` and the script aborts unless the page title is this report's.
- STILL OPEN (not fixed, low): `web/dist` is one 705 kB chunk (report.json embedded); `pnpm audit` and per-adapter `cargo audit` not run (network/time).
