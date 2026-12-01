// SPDX-License-Identifier: Apache-2.0
//! Proof generation (ZKD-007): `nargo compile`, `nargo execute`, `bb write_vk`, `bb prove` and the
//! native oracle `bb verify`, all through a [`CommandRunner`] seam so argument order and error
//! mapping are unit-tested without the binaries.
//!
//! Layout of the scratch directory (`work_dir`, git-ignored):
//! ```text
//! work_dir/circuits/            copy of the pinned checkout's packages/confidential/circuits
//! work_dir/circuits/<stem>/Prover.toml      witness inputs (from the OZ fixture, see witness.rs)
//! work_dir/circuits/target/circuit_<stem>.json, w_<stem>.gz
//! work_dir/vk/<stem>/vk                     bb write_vk --oracle_hash keccak
//! work_dir/proofs/<stem>-<flavour>-<n>/{proof,public_inputs}
//! ```
//! The checkout itself is never written to.

use crate::commands;
use crate::toolchain::Toolchain;
use crate::witness;
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::error::{Result, ZkdError};
use sik_zkd_core::flavour::ProofFlavour;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where a witness comes from (ZKD-005 decision: [`WitnessSource::OzFixture`]).
#[derive(Debug, Clone)]
pub enum WitnessSource {
    /// OZ's own happy-path fixture tuple from `<circuit>/src/tests.nr` (`matches_fixture`).
    OzFixture,
    /// A `Prover.toml`-style file.
    ProverToml(PathBuf),
}

/// One generated proof and everything needed to replay a verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofArtifact {
    /// Circuit proved.
    pub circuit: CircuitId,
    /// Flavour proved.
    pub flavour: ProofFlavour,
    /// Proof bytes as written by `bb prove` (public inputs excluded) [P: 14,592 / 16,224 bytes for `register`, 2026-10-31].
    pub proof: Vec<u8>,
    /// Public inputs, concatenated big-endian 32-byte field elements, pairing points excluded.
    pub public_inputs: Vec<u8>,
    /// Verification key bytes in the packed 1,760-byte layout the verifiers parse.
    pub vk: Vec<u8>,
}

/// Anything that can produce proofs. Implemented by [`BbProofGenerator`]; tests use fakes.
pub trait ProofGenerator {
    /// Prove `circuit` with the witness, in the requested flavour. `nonce` distinguishes repeated
    /// proofs of the same witness (witness-hiding statistic); it only selects the output directory.
    fn prove(
        &self,
        circuit: CircuitId,
        witness: &WitnessSource,
        flavour: ProofFlavour,
        nonce: usize,
    ) -> Result<ProofArtifact>;
}

/// Result of one external command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdOutput {
    /// Exit status was success.
    pub success: bool,
    /// Status text (`exit status: 1`).
    pub status: String,
    /// Captured stdout.
    pub stdout: String,
    /// Captured stderr.
    pub stderr: String,
}

/// Runs external programs. [`SystemRunner`] is the real one.
pub trait CommandRunner {
    /// Run `program args` in `cwd`.
    fn run(&self, program: &Path, args: &[String], cwd: &Path) -> Result<CmdOutput>;
}

/// `std::process::Command`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn run(&self, program: &Path, args: &[String], cwd: &Path) -> Result<CmdOutput> {
        let out = Command::new(program).args(args).current_dir(cwd).output()?;
        Ok(CmdOutput {
            success: out.status.success(),
            status: out.status.to_string(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}

fn tail(s: &str, n: usize) -> String {
    let start = s.len().saturating_sub(n);
    let start = (start..s.len())
        .find(|i| s.is_char_boundary(*i))
        .unwrap_or(s.len());
    s[start..].trim().to_string()
}

/// Shells out to the pinned `nargo` and `bb`.
#[derive(Debug, Clone)]
pub struct BbProofGenerator<R: CommandRunner = SystemRunner> {
    /// Tool paths.
    pub toolchain: Toolchain,
    /// Read-only checkout of OZ's circuits (`scripts/zk-diff-harness/fetch-circuits.sh`).
    pub checkout: PathBuf,
    /// Scratch directory (git-ignored).
    pub work_dir: PathBuf,
    /// Directory for bb's CRS (`-c`); missing files are downloaded by bb once.
    pub crs_dir: Option<PathBuf>,
    /// Command runner.
    pub runner: R,
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let dst = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            if e.file_name() == "target" {
                continue;
            }
            copy_dir(&e.path(), &dst)?;
        } else {
            std::fs::copy(e.path(), dst)?;
        }
    }
    Ok(())
}

/// `std::path::absolute`, falling back to the input.
pub fn absolute(p: PathBuf) -> PathBuf {
    std::path::absolute(&p).unwrap_or(p)
}

impl BbProofGenerator<SystemRunner> {
    /// With the real process runner.
    /// Paths are made absolute: the tools run with the scratch directory as working directory.
    pub fn new(toolchain: Toolchain, checkout: PathBuf, work_dir: PathBuf) -> Self {
        Self {
            toolchain,
            checkout: absolute(checkout),
            work_dir: absolute(work_dir),
            crs_dir: None,
            runner: SystemRunner,
        }
    }
}

impl<R: CommandRunner> BbProofGenerator<R> {
    /// Scratch copy of the Nargo workspace.
    pub fn circuits_dir(&self) -> PathBuf {
        self.work_dir.join("circuits")
    }

    fn exec(&self, program: &Path, args: Vec<String>, cwd: &Path) -> Result<CmdOutput> {
        let out = self.runner.run(program, &args, cwd)?;
        if out.success {
            Ok(out)
        } else {
            Err(ZkdError::Command {
                cmd: format!("{} {}", program.display(), args.join(" ")),
                status: out.status,
                stderr: tail(&format!("{}\n{}", out.stdout, out.stderr), 2000),
            })
        }
    }

    fn with_crs(&self, mut args: Vec<String>) -> Vec<String> {
        if let Some(c) = &self.crs_dir {
            args.extend(["-c".to_string(), c.to_string_lossy().into_owned()]);
        }
        args
    }

    /// Copy the circuits workspace into the scratch dir (idempotent).
    pub fn prepare(&self) -> Result<()> {
        let dst = self.circuits_dir();
        if !dst.join("Nargo.toml").is_file() {
            copy_dir(&crate::circuits::circuits_dir(&self.checkout), &dst)?;
        }
        Ok(())
    }

    /// `nargo compile`; returns the ACIR path.
    pub fn compile(&self, circuit: CircuitId) -> Result<PathBuf> {
        self.prepare()?;
        let acir = self
            .circuits_dir()
            .join("target")
            .join(format!("{}.json", circuit.spec().nargo_package));
        if !acir.is_file() {
            self.exec(
                &self.toolchain.nargo,
                commands::nargo_compile(circuit),
                &self.circuits_dir(),
            )?;
        }
        Ok(acir)
    }

    /// Write the witness inputs and run `nargo execute`; returns the witness `.gz` path.
    pub fn execute(&self, circuit: CircuitId, source: &WitnessSource) -> Result<PathBuf> {
        self.prepare()?;
        let toml = match source {
            WitnessSource::OzFixture => {
                let inputs = witness::fixture_inputs_from_dir(&self.circuits_dir(), circuit)?;
                witness::to_prover_toml(circuit, &inputs)
            }
            WitnessSource::ProverToml(p) => std::fs::read_to_string(p)?,
        };
        std::fs::write(
            self.circuits_dir().join(circuit.stem()).join("Prover.toml"),
            toml,
        )?;
        let name = format!("w_{}", circuit.stem());
        self.exec(
            &self.toolchain.nargo,
            commands::nargo_execute(circuit, &name),
            &self.circuits_dir(),
        )?;
        Ok(self
            .circuits_dir()
            .join("target")
            .join(format!("{name}.gz")))
    }

    /// `bb write_vk -s ultra_honk --oracle_hash keccak`; returns the key bytes.
    pub fn write_vk(&self, circuit: CircuitId) -> Result<Vec<u8>> {
        let acir = self.compile(circuit)?;
        let dir = self.work_dir.join("vk").join(circuit.stem());
        std::fs::create_dir_all(&dir)?;
        self.exec(
            &self.toolchain.bb,
            self.with_crs(commands::bb_write_vk(&acir, &dir, true)),
            &self.work_dir,
        )?;
        Ok(std::fs::read(dir.join("vk"))?)
    }

    /// Native oracle: `bb verify` with the flavour's flags. `Ok(true)` = accepted.
    pub fn native_verify(
        &self,
        flavour: ProofFlavour,
        vk: &[u8],
        proof: &[u8],
        public_inputs: &[u8],
        tag: &str,
    ) -> Result<bool> {
        let dir = self.work_dir.join("oracle").join(tag);
        std::fs::create_dir_all(&dir)?;
        let (k, p, i) = (dir.join("vk"), dir.join("proof"), dir.join("public_inputs"));
        std::fs::write(&k, vk)?;
        std::fs::write(&p, proof)?;
        std::fs::write(&i, public_inputs)?;
        let args = self.with_crs(commands::bb_verify(flavour, &k, &p, &i));
        let out = self.runner.run(&self.toolchain.bb, &args, &self.work_dir)?;
        Ok(out.success)
    }
}

impl<R: CommandRunner> ProofGenerator for BbProofGenerator<R> {
    fn prove(
        &self,
        circuit: CircuitId,
        witness: &WitnessSource,
        flavour: ProofFlavour,
        nonce: usize,
    ) -> Result<ProofArtifact> {
        let acir = self.compile(circuit)?;
        let wit = self
            .circuits_dir()
            .join("target")
            .join(format!("w_{}.gz", circuit.stem()));
        let wit = if wit.is_file() {
            wit
        } else {
            self.execute(circuit, witness)?
        };
        let vk_file = self.work_dir.join("vk").join(circuit.stem()).join("vk");
        let vk = if vk_file.is_file() {
            std::fs::read(&vk_file)?
        } else {
            self.write_vk(circuit)?
        };
        let out = self.work_dir.join("proofs").join(format!(
            "{}-{}-{nonce}",
            circuit.stem(),
            if flavour.uses_zk_flag() {
                "zk"
            } else {
                "nonzk"
            }
        ));
        std::fs::create_dir_all(&out)?;
        self.exec(
            &self.toolchain.bb,
            self.with_crs(commands::bb_prove(flavour, &acir, &wit, &out)),
            &self.work_dir,
        )?;
        let proof = std::fs::read(out.join("proof"))?;
        let public_inputs = std::fs::read(out.join("public_inputs"))?;
        if proof.len() != flavour.proof_bytes() {
            return Err(ZkdError::InvalidInput(format!(
                "{} {flavour:?}: bb wrote a {}-byte proof, expected {}",
                circuit.stem(),
                proof.len(),
                flavour.proof_bytes()
            )));
        }
        if public_inputs.len() != circuit.spec().public_inputs_bytes() {
            return Err(ZkdError::InvalidInput(format!(
                "{}: {} bytes of public inputs, expected {}",
                circuit.stem(),
                public_inputs.len(),
                circuit.spec().public_inputs_bytes()
            )));
        }
        Ok(ProofArtifact {
            circuit,
            flavour,
            proof,
            public_inputs,
            vk,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Records calls and fakes the files bb would write.
    struct FakeRunner {
        calls: RefCell<Vec<(String, Vec<String>)>>,
        fail_on: Option<&'static str>,
        proof_len: usize,
    }

    impl CommandRunner for FakeRunner {
        fn run(&self, program: &Path, args: &[String], _cwd: &Path) -> Result<CmdOutput> {
            let prog = program.file_name().unwrap().to_string_lossy().into_owned();
            self.calls.borrow_mut().push((prog.clone(), args.to_vec()));
            let fail = self
                .fail_on
                .is_some_and(|f| args.first().is_some_and(|a| a == f));
            let out_dir = args
                .windows(2)
                .find(|w| w[0] == "-o")
                .map(|w| PathBuf::from(&w[1]));
            if !fail && let Some(d) = out_dir {
                match args[0].as_str() {
                    "write_vk" => std::fs::write(d.join("vk"), vec![1u8; 1760])?,
                    "prove" => {
                        std::fs::write(d.join("proof"), vec![2u8; self.proof_len])?;
                        std::fs::write(d.join("public_inputs"), vec![3u8; 6 * 32])?;
                    }
                    _ => {}
                }
            }
            if !fail && args.first().is_some_and(|a| a == "compile") {
                let t = _cwd.join("target");
                std::fs::create_dir_all(&t)?;
                std::fs::write(t.join("circuit_register.json"), "{}")?;
            }
            if !fail && args.first().is_some_and(|a| a == "execute") {
                std::fs::write(_cwd.join("target").join(format!("{}.gz", args[3])), "w")?;
            }
            Ok(CmdOutput {
                success: !fail,
                status: if fail {
                    "exit status: 1".into()
                } else {
                    "exit status: 0".into()
                },
                stdout: String::new(),
                stderr: if fail { "boom".into() } else { String::new() },
            })
        }
    }

    fn setup(
        fail_on: Option<&'static str>,
        proof_len: usize,
    ) -> (BbProofGenerator<FakeRunner>, PathBuf) {
        let base = std::env::temp_dir().join(format!(
            "zkd-proofgen-{}-{}",
            std::process::id(),
            fail_on.unwrap_or("ok").len() * 100_000 + proof_len
        ));
        let _ = std::fs::remove_dir_all(&base);
        let circ = base.join("checkout").join(crate::circuits::CIRCUITS_SUBDIR);
        std::fs::create_dir_all(circ.join("register/src")).unwrap();
        std::fs::write(circ.join("Nargo.toml"), "[workspace]").unwrap();
        std::fs::write(
            circ.join("register/src/main.nr"),
            "fn main(sk: Field, y: pub Field) {}",
        )
        .unwrap();
        std::fs::write(
            circ.join("register/src/tests.nr"),
            "global SK: Field = 0xdead;\nglobal Y: Field = 7;\nfn matches_fixture() { main(SK, Y); }",
        )
        .unwrap();
        let g = BbProofGenerator {
            toolchain: Toolchain {
                nargo: PathBuf::from("/x/nargo"),
                bb: PathBuf::from("/x/bb"),
                profile: "oz".into(),
            },
            checkout: base.join("checkout"),
            work_dir: base.join("work"),
            crs_dir: Some(base.join("crs")),
            runner: FakeRunner {
                calls: RefCell::new(Vec::new()),
                fail_on,
                proof_len,
            },
        };
        (g, base)
    }

    #[test]
    fn prove_runs_compile_execute_write_vk_prove_in_order() {
        let (g, base) = setup(None, 16_224);
        let a = g
            .prove(
                CircuitId::Register,
                &WitnessSource::OzFixture,
                ProofFlavour::UltraKeccakZk,
                0,
            )
            .unwrap();
        assert_eq!(a.proof.len(), 16_224);
        assert_eq!(a.vk.len(), 1760);
        let calls = g.runner.calls.borrow();
        let seq: Vec<(&str, &str)> = calls
            .iter()
            .map(|(p, a)| (p.as_str(), a[0].as_str()))
            .collect();
        assert_eq!(
            seq,
            [
                ("nargo", "compile"),
                ("nargo", "execute"),
                ("bb", "write_vk"),
                ("bb", "prove")
            ]
        );
        let prove = &calls[3].1;
        assert!(prove.iter().any(|x| x == "--zk"));
        assert!(prove.windows(2).any(|w| w == ["--oracle_hash", "keccak"]));
        assert!(prove.windows(2).any(|w| w[0] == "-c"));
        let toml = std::fs::read_to_string(g.circuits_dir().join("register/Prover.toml")).unwrap();
        assert!(toml.contains("sk = \"0xdead\""));
        // second proof reuses compile/witness/vk
        drop(calls);
        g.prove(
            CircuitId::Register,
            &WitnessSource::OzFixture,
            ProofFlavour::UltraKeccakZk,
            1,
        )
        .unwrap();
        assert_eq!(g.runner.calls.borrow().len(), 5);
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn failing_tool_maps_to_command_error_with_stderr() {
        let (g, base) = setup(Some("execute"), 14_592);
        let e = g
            .prove(
                CircuitId::Register,
                &WitnessSource::OzFixture,
                ProofFlavour::UltraKeccak,
                0,
            )
            .unwrap_err();
        let s = e.to_string();
        assert!(s.contains("execute") && s.contains("boom"), "{s}");
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn wrong_proof_length_is_refused() {
        let (g, base) = setup(None, 100);
        let e = g
            .prove(
                CircuitId::Register,
                &WitnessSource::OzFixture,
                ProofFlavour::UltraKeccak,
                0,
            )
            .unwrap_err();
        assert!(e.to_string().contains("100-byte proof"), "{e}");
        let _ = std::fs::remove_dir_all(base);
    }
}
