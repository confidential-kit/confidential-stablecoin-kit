// SPDX-License-Identifier: Apache-2.0
//! Adapter for `nethermind_main` (adapter protocol zkd-adapter/1; see crates/zkd-core/src/adapter.rs and
//! adapters/shared/host.rs). Reads one JSON request line from stdin, writes one JSON response line to
//! stdout; a verifier trap exits with status 70 so the harness host records a crash.

#[path = "../../shared/host.rs"]
mod host;

use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::verifier::VerifierId;

/// Must equal the rev in Cargo.toml and pins/verifiers.json (checked by `zkd pins check`).
const VERIFIER_REV: &str = "9aae9581eab7bc4c69209c0322e54e119ed3180e";

// Compile-time check that the pin has the non-ZK layout (456 words).
const _: () = assert!(ultrahonk_soroban_verifier::PROOF_BYTES == 14_592);

fn main() {
    host::Adapter {
        verifier: VerifierId::NethermindMain,
        verifier_rev: VERIFIER_REV,
        soroban_sdk_major: 28,
        flavours: &[ProofFlavour::UltraKeccak],
    }
    .main();
}
