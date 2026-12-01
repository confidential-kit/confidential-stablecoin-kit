// SPDX-License-Identifier: Apache-2.0
//! Native toolchain tests (ZKD-004, ZKD-006, ZKD-015). Ignored by default because they need the
//! pinned `nargo`/`bb` and the OZ checkout:
//!
//! ```sh
//! eval "$(scripts/zk-diff-harness/zk-toolchain.sh)" && scripts/zk-diff-harness/fetch-circuits.sh
//! cargo test -p sik-zkd-driver --test native -- --ignored --test-threads 1
//! ```
//! Without `NARGO`/`BB` or the checkout these tests FAIL (they are `#[ignore]`d, so only an explicit
//! `--ignored` run reaches them; a silent green would be a false claim of 12/12).

use sha2::{Digest, Sha256};
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_driver::proofgen::{BbProofGenerator, ProofGenerator, WitnessSource};
use sik_zkd_driver::toolchain::Toolchain;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn generator(tag: &str) -> BbProofGenerator {
    let Ok(t) = Toolchain::from_env() else {
        panic!(
            "NARGO/BB not set: eval \"$(scripts/zk-diff-harness/zk-toolchain.sh)\" first (an --ignored run must not pass vacuously)"
        );
    };
    let checkout = root().join(".cache/oz-stellar-contracts");
    if !checkout
        .join(sik_zkd_driver::circuits::CIRCUITS_SUBDIR)
        .is_dir()
    {
        panic!(
            "no OZ checkout: run scripts/zk-diff-harness/fetch-circuits.sh first (an --ignored run must not pass vacuously)"
        );
    }
    t.verify_versions().expect("toolchain versions match pins");
    let mut g = BbProofGenerator::new(
        t,
        checkout,
        root().join(".cache/zk-diff-harness/native-test").join(tag),
    );
    g.crs_dir = Some(root().join(".cache/bb-crs"));
    g
}

#[test]
#[ignore = "needs NARGO/BB and the OZ checkout"]
fn native_all_vks_reproduce_the_committed_keys() {
    let g = generator("vk");
    for c in CircuitId::ALL {
        let vk = g.write_vk(c).expect("write_vk");
        assert_eq!(vk.len(), 1760, "{}", c.stem());
        assert_eq!(
            hex::encode(Sha256::digest(&vk)),
            c.spec().vk_sha256,
            "{}: VK differs from OZ's committed key",
            c.stem()
        );
    }
}

#[test]
#[ignore = "needs NARGO/BB and the OZ checkout"]
fn native_all_prove_and_verify_both_flavours() {
    let g = generator("prove");
    for c in CircuitId::ALL {
        for f in ProofFlavour::ALL {
            let a = g
                .prove(c, &WitnessSource::OzFixture, f, 0)
                .unwrap_or_else(|e| panic!("{} {f:?}: {e}", c.stem()));
            assert_eq!(a.proof.len(), f.proof_bytes());
            assert_eq!(a.public_inputs.len(), c.spec().public_inputs_bytes());
            let tag = format!("{}-{f:?}", c.stem());
            assert!(
                g.native_verify(f, &a.vk, &a.proof, &a.public_inputs, &tag)
                    .unwrap(),
                "{tag}: bb verify rejected its own proof"
            );
            assert!(
                !g.native_verify(f.other(), &a.vk, &a.proof, &a.public_inputs, &tag)
                    .unwrap(),
                "{tag}: bb verify accepted it under the other flavour"
            );
        }
    }
}
