// SPDX-License-Identifier: Apache-2.0
//! Adapter for `nethermind_pr38` (adapter protocol zkd-adapter/1; see crates/zkd-core/src/adapter.rs and
//! adapters/shared/host.rs). Reads one JSON request line from stdin, writes one JSON response line to
//! stdout; a verifier trap exits with status 70 so the harness host records a crash.

#[path = "../../shared/host.rs"]
mod host;

use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::verifier::VerifierId;

/// Must equal the rev in Cargo.toml and pins/verifiers.json (checked by `zkd pins check`).
const VERIFIER_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";

// Compile-time checks that the pin has both layouts (456 and 507 words). The Libra boundary fix
// (d9de33cf) keeps the ZK proof at 507 words; only its content changes.
const _: () = assert!(ultrahonk_soroban_verifier::PROOF_BYTES == 14_592);
const _: () = assert!(ultrahonk_soroban_verifier::ZK_PROOF_BYTES == 16_224);

fn main() {
    host::Adapter {
        verifier: VerifierId::NethermindPr38,
        verifier_rev: VERIFIER_REV,
        soroban_sdk_major: 28,
        flavours: &[ProofFlavour::UltraKeccak, ProofFlavour::UltraKeccakZk],
    }
    .main();
}
