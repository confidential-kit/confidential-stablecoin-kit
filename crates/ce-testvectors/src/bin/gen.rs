// SPDX-License-Identifier: Apache-2.0
//! Vector generator entry point. DEMO-ONLY stub.
//!
//! Non-cryptographic vectors are produced by `reference/confidential-engine/gen_noncrypto_vectors.py` on purpose, so
//! that the generator is independent of the Rust implementation under test. Cryptographic vector
//! generation (CE-027) is not implemented and must use throwaway secrets only (G-SECRETS).

fn main() {
    let kind = std::env::args().nth(1).unwrap_or_default();
    match kind.as_str() {
        "noncrypto" => {
            eprintln!("use: python3 -I reference/confidential-engine/gen_noncrypto_vectors.py (independent generator)");
        }
        _ => todo!("CE-027"),
    }
}
