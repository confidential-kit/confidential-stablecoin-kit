// SPDX-License-Identifier: Apache-2.0
//! `zkd`: command-line entry point. Banner first, always: this tool produces evidence for
//! reviewers, not an audit and not a proof of zero-knowledge (gate G-ZK is closed).

mod pins_check;
#[cfg(test)]
mod run_matrix_writer_tests;
mod runcmd;
#[cfg(test)]
mod scratch_defaults_tests;

use clap::{Parser, Subcommand};
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS, pins};
use sik_zkd_driver::{circuits, toolchain::Toolchain};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "zkd",
    version,
    about = "Differential and negative tests for ZK-flavour UltraHonk verifiers on Soroban"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print the evidence notice and the G-ZK status.
    Banner,
    /// Inspect and check the pinned verifiers.
    Pins {
        #[command(subcommand)]
        cmd: PinsCmd,
    },
    /// Inspect OZ's six circuits and check a checkout's committed VKs.
    Circuits {
        #[command(subcommand)]
        cmd: CircuitsCmd,
    },
    /// Check that nargo and bb (from NARGO / BB) match the pinned profile.
    Toolchain,
    /// Render a result matrix JSON as Markdown and normalised JSON.
    Report {
        /// Path to a result-matrix JSON file.
        #[arg(long)]
        input: PathBuf,
        /// Output directory (created if missing).
        #[arg(long)]
        out_dir: PathBuf,
    },
    /// Prove OZ's fixtures with the pinned toolchain, run every adapter and the native oracle,
    /// write matrix.json, report.md, report.json and run.json (provenance). Exits 1 on violations
    /// unless --allow-violations.
    Run(runcmd::RunArgs),
}

#[derive(Subcommand)]
enum PinsCmd {
    /// List active verifiers as TSV: id, repo, rev, crate_path (consumed by scripts/zk-diff-harness/fetch-verifiers.sh).
    List,
    /// Check adapters/*/Cargo.toml revs and src/main.rs VERIFIER_REV against pins/zk-diff-harness/verifiers.json.
    Check {
        /// Project root (default: current directory).
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

#[derive(Subcommand)]
enum CircuitsCmd {
    /// List the six circuits with sizes and public-input counts.
    List,
    /// Verify the six committed `.vk.bin` files in a checkout against the pins.
    Check {
        /// Checkout root made by scripts/zk-diff-harness/fetch-circuits.sh.
        checkout: PathBuf,
    },
    /// Write each circuit's `Prover.toml` from OZ's `matches_fixture` happy path (ZKD-005).
    Witness {
        /// Checkout root made by scripts/zk-diff-harness/fetch-circuits.sh.
        #[arg(long, default_value = ".cache/oz-stellar-contracts")]
        checkout: PathBuf,
        /// Output directory: one `<circuit>.Prover.toml` per circuit.
        #[arg(long, default_value = ".cache/zk-diff-harness/witnesses")]
        out_dir: PathBuf,
    },
    /// Compile the six circuits and `bb write_vk --oracle_hash keccak`; compare with OZ's committed
    /// keys (ZKD-004). Needs NARGO/BB.
    ReproduceVks {
        /// Checkout root made by scripts/zk-diff-harness/fetch-circuits.sh.
        #[arg(long, default_value = ".cache/oz-stellar-contracts")]
        checkout: PathBuf,
        /// Scratch directory (a fresh one per profile is used).
        #[arg(long, default_value = ".cache/zk-diff-harness/reproduce-vks")]
        work: PathBuf,
    },
}

fn banner() {
    eprintln!("zkd: {EVIDENCE_NOTICE}\nzkd: {G_ZK_STATUS}\n");
}

fn main() -> ExitCode {
    banner();
    let cli = Cli::parse();
    match run(cli.cmd) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("zkd: error: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(cmd: Cmd) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cmd {
        Cmd::Banner => Ok(ExitCode::SUCCESS),
        Cmd::Pins { cmd: PinsCmd::List } => {
            for v in pins::verifiers()?.active {
                println!("{}\t{}\t{}\t{}", v.id, v.repo, v.rev, v.crate_path);
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Pins {
            cmd: PinsCmd::Check { root },
        } => {
            let problems = pins_check::check(&root)?;
            for p in &problems {
                eprintln!("pins: {p}");
            }
            if problems.is_empty() {
                println!("pins: adapters agree with pins/zk-diff-harness/verifiers.json");
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(1))
            }
        }
        Cmd::Circuits {
            cmd: CircuitsCmd::List,
        } => {
            println!("circuit\tpackage\tcircuit_type\tlog2_size\tuser_public_inputs");
            for c in CircuitId::ALL {
                let s = c.spec();
                println!(
                    "{}\t{}\t{}\t{}\t{}",
                    c.stem(),
                    s.nargo_package,
                    s.oz_circuit_type,
                    s.log_circuit_size,
                    s.user_public_inputs()
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Circuits {
            cmd: CircuitsCmd::Check { checkout },
        } => {
            let mut bad = false;
            for c in circuits::check_checkout(&checkout)? {
                println!(
                    "{}\tpresent={}\tlen={}\thash={}\theader={}",
                    c.circuit.stem(),
                    c.present,
                    c.length_ok,
                    c.hash_ok,
                    c.header_ok
                );
                bad |= !c.ok();
            }
            Ok(if bad {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Cmd::Toolchain => {
            let t = Toolchain::from_env()?;
            t.verify_versions()?;
            println!(
                "toolchain: profile {} ok ({}, {})",
                t.profile,
                t.nargo.display(),
                t.bb.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Report { input, out_dir } => {
            let m: ResultMatrix = serde_json::from_str(&std::fs::read_to_string(input)?)?;
            // SPEC 3.4: check every regression row against the embedded pins and render both
            // outputs in memory before the output directory is created or any file is written.
            sik_zkd_report::check_regressions(
                &m,
                &pins::forgeries()?,
                pins::PINNED_COMBINED_SHA256,
            )?;
            let md = sik_zkd_report::to_markdown(&m)?;
            let json = sik_zkd_report::to_json(&m)?;
            std::fs::create_dir_all(&out_dir)?;
            std::fs::write(out_dir.join("report.md"), md)?;
            std::fs::write(out_dir.join("report.json"), json)?;
            println!(
                "report: wrote {}/report.md and report.json",
                out_dir.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Run(args) => runcmd::run(args),
        Cmd::Circuits {
            cmd: CircuitsCmd::Witness { checkout, out_dir },
        } => {
            std::fs::create_dir_all(&out_dir)?;
            let dir = circuits::circuits_dir(&checkout);
            for c in CircuitId::ALL {
                let inputs = sik_zkd_driver::witness::fixture_inputs_from_dir(&dir, c)?;
                let path = out_dir.join(format!("{}.Prover.toml", c.stem()));
                std::fs::write(&path, sik_zkd_driver::witness::to_prover_toml(c, &inputs))?;
                println!(
                    "{}\t{} inputs ({} public)\t{}",
                    c.stem(),
                    inputs.len(),
                    inputs.iter().filter(|i| i.public).count(),
                    path.display()
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Circuits {
            cmd: CircuitsCmd::ReproduceVks { checkout, work },
        } => runcmd::reproduce_vks(&checkout, &work),
    }
}
