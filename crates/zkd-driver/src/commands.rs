// SPDX-License-Identifier: Apache-2.0
//! Pure builders for the `nargo` and `bb` argument lists. Flags follow OZ's
//! `circuits/vks/README.md` and `scripts/build_vk_bins.sh` at v0.8.0 [P]. Flags marked [U] are
//! confirmed against `bb <cmd> --help` of bb 0.87.0 on 2026-10-31 (ZKD-003 captures the help text as a fixture).

use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::ProofFlavour;
use std::path::Path;

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// `nargo compile --package circuit_<name>` (run inside `packages/confidential/circuits`).
pub fn nargo_compile(circuit: CircuitId) -> Vec<String> {
    vec![
        "compile".into(),
        "--package".into(),
        circuit.spec().nargo_package.into(),
    ]
}

/// `nargo execute --package circuit_<name> <witness_name>`.
pub fn nargo_execute(circuit: CircuitId, witness_name: &str) -> Vec<String> {
    vec![
        "execute".into(),
        "--package".into(),
        circuit.spec().nargo_package.into(),
        witness_name.into(),
    ]
}

/// `bb write_vk -s ultra_honk [--oracle_hash keccak] -b <bytecode> -o <out_dir>`.
///
/// Measured with nargo 1.0.0-beta.11 + bb 0.87.0 on 2026-10-31 for all six OZ circuits [P, run by
/// the scaffold author, not yet a test]: with `--oracle_hash keccak` the output file `vk` is
/// 1,760 bytes and byte-identical to OZ's committed `vks/<name>.vk.bin`; without it (what OZ's
/// `build_vk_bins.sh` runs) the file is 1,764 bytes and (checked for `register`) equals the committed key after stripping
/// the 4-byte user-public-input count at offset 32. `write_vk` has no `--zk` flag in 0.87.0.
pub fn bb_write_vk(bytecode: &Path, out_dir: &Path, oracle_keccak: bool) -> Vec<String> {
    let mut a: Vec<String> = vec!["write_vk".into(), "-s".into(), "ultra_honk".into()];
    if oracle_keccak {
        a.extend(["--oracle_hash".into(), "keccak".into()]);
    }
    a.extend(["-b".into(), s(bytecode), "-o".into(), s(out_dir)]);
    a
}

/// `bb prove -s ultra_honk --oracle_hash keccak [--zk] -b <bytecode> -w <witness.gz> -o <out_dir>`.
///
/// Keccak is always set: the verifiers reproduce the Fiat-Shamir transcript with Keccak and a
/// Poseidon2 proof "verifies locally then fails on-chain" [P: OZ `sdk/proving.md`]. `--zk` is
/// present if and only if the flavour is [`ProofFlavour::UltraKeccakZk`].
pub fn bb_prove(
    flavour: ProofFlavour,
    bytecode: &Path,
    witness_gz: &Path,
    out_dir: &Path,
) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "prove".into(),
        "-s".into(),
        "ultra_honk".into(),
        "--oracle_hash".into(),
        "keccak".into(),
    ];
    if flavour.uses_zk_flag() {
        a.push("--zk".into());
    }
    a.extend([
        "-b".into(),
        s(bytecode),
        "-w".into(),
        s(witness_gz),
        "-o".into(),
        s(out_dir),
    ]);
    a
}

/// `bb verify -s ultra_honk --oracle_hash keccak [--zk] -k <vk> -p <proof> -i <public_inputs>`
/// (native reference verifier used as the oracle for accept/reject agreement). Measured on
/// 2026-10-31 for `register` [P]: `--zk` is required at verify time for ZK proofs and must be
/// absent for non-ZK proofs (bb answers "bad proof serde" otherwise).
pub fn bb_verify(
    flavour: ProofFlavour,
    vk: &Path,
    proof: &Path,
    public_inputs: &Path,
) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "verify".into(),
        "-s".into(),
        "ultra_honk".into(),
        "--oracle_hash".into(),
        "keccak".into(),
    ];
    if flavour.uses_zk_flag() {
        a.push("--zk".into());
    }
    a.extend([
        "-k".into(),
        s(vk),
        "-p".into(),
        s(proof),
        "-i".into(),
        s(public_inputs),
    ]);
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn p(x: &str) -> PathBuf {
        PathBuf::from(x)
    }

    #[test]
    fn non_zk_prove_has_keccak_and_no_zk_flag() {
        let a = bb_prove(
            ProofFlavour::UltraKeccak,
            &p("b.json"),
            &p("w.gz"),
            &p("out"),
        );
        assert!(a.windows(2).any(|w| w == ["--oracle_hash", "keccak"]));
        assert!(!a.iter().any(|x| x == "--zk"));
    }

    #[test]
    fn zk_prove_adds_exactly_one_zk_flag_and_keeps_keccak() {
        let a = bb_prove(
            ProofFlavour::UltraKeccakZk,
            &p("b.json"),
            &p("w.gz"),
            &p("out"),
        );
        assert_eq!(a.iter().filter(|x| *x == "--zk").count(), 1);
        assert!(a.windows(2).any(|w| w == ["--oracle_hash", "keccak"]));
    }

    #[test]
    fn write_vk_matches_oz_script_by_default() {
        let a = bb_write_vk(&p("target/circuit_register.json"), &p("stage"), false);
        assert_eq!(
            a,
            [
                "write_vk",
                "-s",
                "ultra_honk",
                "-b",
                "target/circuit_register.json",
                "-o",
                "stage"
            ]
        );
    }

    /// ZKD-003: every flag the builders emit is documented in the captured help text of the pinned
    /// tools (`fixtures/zk-diff-harness/toolchain-help/`, scripts/zk-diff-harness/capture-toolchain-help.sh).
    #[test]
    fn help_flags_cover_every_flag_the_builders_emit() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/zk-diff-harness/toolchain-help");
        let help = |f: &str| std::fs::read_to_string(dir.join(f)).expect(f);
        let documented = |text: &str, flag: &str| {
            text.split(|c: char| c.is_whitespace() || c == ',')
                .any(|tok| tok == flag)
        };
        let cases: [(&str, Vec<String>); 4] = [
            (
                "bb-prove-help.txt",
                bb_prove(ProofFlavour::UltraKeccakZk, &p("b"), &p("w"), &p("o")),
            ),
            (
                "bb-verify-help.txt",
                bb_verify(ProofFlavour::UltraKeccakZk, &p("k"), &p("p"), &p("i")),
            ),
            ("bb-write_vk-help.txt", bb_write_vk(&p("b"), &p("o"), true)),
            (
                "nargo-execute-help.txt",
                nargo_execute(CircuitId::Register, "w"),
            ),
        ];
        for (file, args) in cases {
            let text = help(file);
            for flag in args.iter().filter(|a| a.starts_with('-')) {
                assert!(documented(&text, flag), "{flag} not in {file}");
            }
        }
        assert!(help("bb-version.txt").trim() == "0.87.0");
        assert!(help("nargo-version.txt").contains("nargo version = 1.0.0-beta.11"));
        // write_vk has no --zk at 0.87.0 (SPEC 2.2): one key serves both flavours.
        assert!(!documented(&help("bb-write_vk-help.txt"), "--zk"));
    }

    #[test]
    fn nargo_args_use_the_oz_package_names() {
        assert_eq!(
            nargo_compile(CircuitId::SpenderTransfer),
            ["compile", "--package", "circuit_spender_transfer"]
        );
        assert_eq!(nargo_execute(CircuitId::Register, "w0")[3], "w0");
    }
}
