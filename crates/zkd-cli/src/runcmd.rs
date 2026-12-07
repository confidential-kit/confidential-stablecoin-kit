// SPDX-License-Identifier: Apache-2.0
//! `zkd run` and `zkd circuits reproduce-vks`.

use clap::Args;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sik_zkd_core::adapter::AdapterInfo;
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::matrix::{MATRIX_SCHEMA_VERSION, ResultMatrix, VerifierRecord};
use sik_zkd_core::pins;
use sik_zkd_core::profile::ProverProfile;
use sik_zkd_core::verifier::VerifierId;
use sik_zkd_driver::proofgen::BbProofGenerator;
use sik_zkd_driver::toolchain::Toolchain;
use sik_zkd_harness::run::{self, Oracle, Plan, VkRow};
use sik_zkd_verifiers::{ProcessAdapter, VerifierUnderTest};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Arguments of `zkd run`.
#[derive(Args, Debug)]
pub struct RunArgs {
    /// Checkout root made by scripts/zk-diff-harness/fetch-circuits.sh.
    #[arg(long, default_value = ".cache/oz-stellar-contracts")]
    checkout: PathBuf,
    /// Directory with zkd-adapter-* and zkd-probe-*.wasm (scripts/zk-diff-harness/build-adapters.sh).
    #[arg(long, default_value = "target/adapters")]
    adapters: PathBuf,
    /// Scratch directory (git-ignored).
    #[arg(long, default_value = ".cache/zk-diff-harness/run")]
    work: PathBuf,
    /// Output directory for matrix.json, report.md, report.json, run.json.
    #[arg(long, default_value = "reports/zk-diff-harness/latest")]
    out: PathBuf,
    /// Comma-separated circuits (default: all six).
    #[arg(long, value_delimiter = ',')]
    circuits: Vec<String>,
    /// Comma-separated verifier ids (default: all three full-matrix verifiers; the known-vulnerable control runs only when named).
    #[arg(long, value_delimiter = ',')]
    verifiers: Vec<String>,
    /// Proofs of one witness per circuit and flavour for the witness-hiding check (0 disables).
    #[arg(long, default_value_t = 5)]
    repeats: usize,
    /// Seeded single-bit flips per base proof (0 disables fuzz-lite).
    #[arg(long, default_value_t = 32)]
    fuzz: usize,
    /// Fuzz seed.
    #[arg(long, default_value_t = 0x5eed_2026_1108)]
    seed: u64,
    /// Parallel verifier and oracle calls.
    #[arg(long, default_value_t = 2)]
    jobs: usize,
    /// Per-call adapter timeout in seconds.
    #[arg(long, default_value_t = 120)]
    timeout: u64,
    /// Skip the native `bb verify` oracle for every case.
    #[arg(long)]
    no_oracle: bool,
    /// Exit 0 even if the matrix has violations (the report is written either way).
    #[arg(long)]
    allow_violations: bool,
}

/// `YYYY-MM-DD` (UTC) from the system clock, without a date dependency.
pub fn today_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil_date(secs / 86_400)
}

/// Days since 1970-01-01 to `YYYY-MM-DD` (Howard Hinnant's civil_from_days).
pub fn civil_date(days: u64) -> String {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn sha256_file(p: &Path) -> String {
    std::fs::read(p)
        .map(|b| hex::encode(Sha256::digest(b)))
        .unwrap_or_else(|_| "unreadable".into())
}

fn sh(cmd: &str, args: &[&str]) -> String {
    std::process::Command::new(cmd)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[derive(Serialize)]
struct ToolRecord {
    path: String,
    version: String,
    sha256: String,
}

#[derive(Serialize)]
struct RunRecord {
    schema: &'static str,
    notice: &'static str,
    gate_status: &'static str,
    generated_on: String,
    started_unix: u64,
    duration_seconds: u64,
    machine: String,
    cpus: usize,
    rustc: String,
    toolchain_profile: String,
    nargo: ToolRecord,
    bb: ToolRecord,
    circuits_repo: String,
    circuits_rev: String,
    witness_source: &'static str,
    metering: &'static str,
    adapters: Vec<AdapterInfo>,
    plan: PlanRecord,
    cases: usize,
    cells: usize,
    violations: usize,
    vks: Vec<VkRow>,
}

#[derive(Serialize)]
struct PlanRecord {
    circuits: Vec<CircuitId>,
    verifiers: Vec<VerifierId>,
    flavours: Vec<ProofFlavour>,
    repeats: usize,
    fuzz_per_proof: usize,
    fuzz_seed: u64,
    jobs: usize,
    oracle: bool,
    adapter_timeout_seconds: u64,
}

const WITNESS_SOURCE: &str = "OZ's matches_fixture happy-path tuple from <circuit>/src/tests.nr at the pinned commit (synthetic test vectors, e.g. sk = 0xdead), parsed by sik-zkd-driver::witness and checked by nargo execute";
const METERING: &str = "Soroban test host (soroban-sdk testutils of each adapter's SDK major), verifier compiled to wasm32v1-none as a probe contract and invoked once per case with the budget reset to unlimited; CPU instructions and memory bytes charged to that invocation (VM instantiation, VK parsing, verification). A cost-model measurement on this machine, not a network measurement.";

fn parse_list<T>(
    raw: &[String],
    all: &[T],
    parse: impl Fn(&str) -> Option<T>,
    what: &str,
) -> Result<Vec<T>, String>
where
    T: Copy,
{
    if raw.is_empty() {
        return Ok(all.to_vec());
    }
    raw.iter()
        .map(|s| parse(s.trim()).ok_or_else(|| format!("unknown {what} `{s}`")))
        .collect()
}

/// `zkd run`.
pub fn run(a: RunArgs) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let t0 = Instant::now();
    let circuits = parse_list(
        &a.circuits,
        &CircuitId::ALL,
        CircuitId::from_stem,
        "circuit",
    )?;
    // Default: the full-matrix plan (SPEC 2.3), which leaves out the known-vulnerable control.
    let verifier_ids = parse_list(
        &a.verifiers,
        &Plan::full().verifiers,
        VerifierId::from_key,
        "verifier",
    )?;

    let toolchain = Toolchain::from_env()?;
    // C15: the matrix header names the profile whose pinned nargo/bb versions were just checked.
    // A toolchain profile that is not a stock prover profile stops the run instead of being
    // labelled as one.
    let prover_profile = ProverProfile::from_key(&toolchain.profile).ok_or_else(|| {
        format!(
            "toolchain profile `{}` (ZKD_TOOLCHAIN_PROFILE) is not a stock prover profile (oz | nethermind)",
            toolchain.profile
        )
    })?;
    toolchain.verify_versions()?;
    let checks = sik_zkd_driver::circuits::check_checkout(&a.checkout)?;
    if let Some(bad) = checks.iter().find(|c| !c.ok()) {
        return Err(format!(
            "checkout {}: committed VK for {} does not match the pins (run scripts/zk-diff-harness/fetch-circuits.sh)",
            a.checkout.display(),
            bad.circuit.stem()
        )
        .into());
    }

    let mut adapters = Vec::new();
    let mut infos = Vec::new();
    for v in &verifier_ids {
        let ad =
            ProcessAdapter::locate(*v, &a.adapters)?.with_timeout(Duration::from_secs(a.timeout));
        let info = ad.info()?;
        let pin = pins::verifiers()?
            .active
            .into_iter()
            .find(|p| p.id == v.key())
            .ok_or("verifier missing from pins")?;
        if info.verifier_rev != pin.rev {
            return Err(format!(
                "adapter {} was built from {} but pins say {}; rebuild (scripts/zk-diff-harness/build-adapters.sh)",
                v.key(),
                info.verifier_rev,
                pin.rev
            )
            .into());
        }
        if info.probe_wasm_sha256.is_none() {
            return Err(
                format!("adapter {}: probe wasm missing next to the binary", v.key()).into(),
            );
        }
        infos.push(info);
        adapters.push(ad);
    }

    let mut generator =
        BbProofGenerator::new(toolchain.clone(), a.checkout.clone(), a.work.clone());
    std::fs::create_dir_all(".cache/bb-crs")?;
    generator.crs_dir = Some(sik_zkd_driver::proofgen::absolute(PathBuf::from(
        ".cache/bb-crs",
    )));
    let plan = Plan {
        circuits,
        verifiers: verifier_ids.clone(),
        flavours: ProofFlavour::ALL.to_vec(),
        repeats: a.repeats,
        fuzz_per_proof: a.fuzz,
        fuzz_seed: a.seed,
        jobs: a.jobs,
    };
    let vs: Vec<&(dyn VerifierUnderTest + Sync)> = adapters
        .iter()
        .map(|x| x as &(dyn VerifierUnderTest + Sync))
        .collect();
    let oracle: Option<&dyn Oracle> = if a.no_oracle { None } else { Some(&generator) };
    let out = run::run(&plan, &generator, oracle, &vs, &|line| {
        eprintln!("zkd run: [{:>5}s] {line}", t0.elapsed().as_secs());
    })?;

    let circuit_pins = pins::circuits()?;
    let tool_line = {
        let p = pins::toolchain()?;
        let prof = p
            .profiles
            .get(&toolchain.profile)
            .ok_or("unknown toolchain profile")?;
        format!(
            "nargo {}, bb {} (profile {})",
            prof.nargo, prof.bb, toolchain.profile
        )
    };
    let mut m =
        ResultMatrix::for_profile(&today_utc(), &tool_line, &circuit_pins.rev, prover_profile);
    for v in pins::verifiers()?.active {
        if let Some(id) = VerifierId::from_key(&v.id)
            && verifier_ids.contains(&id)
        {
            m.verifiers.push(VerifierRecord {
                verifier: id,
                repo: v.repo,
                rev: v.rev,
                licence: v.licence,
                audit_status: v.audit,
            });
        }
    }
    let m = run::into_matrix(m, &out);
    let violations = m.violations().count();

    // Creates `a.out` only after the matrix passes the `/3` check.
    write_matrix_json(&a.out, &m)?;
    std::fs::write(a.out.join("report.md"), sik_zkd_report::to_markdown(&m)?)?;
    std::fs::write(a.out.join("report.json"), sik_zkd_report::to_json(&m)?)?;
    let tool = |p: &Path, version: String| ToolRecord {
        path: redact_path(p),
        version,
        sha256: sha256_file(p),
    };
    let record = RunRecord {
        schema: "zkd-run/1",
        notice: sik_zkd_core::EVIDENCE_NOTICE,
        gate_status: sik_zkd_core::G_ZK_STATUS,
        generated_on: m.generated_on.clone(),
        started_unix: started,
        duration_seconds: t0.elapsed().as_secs(),
        machine: sh("uname", &["-srm"]),
        cpus: std::thread::available_parallelism().map_or(0, |n| n.get()),
        rustc: sh("rustc", &["--version"]),
        toolchain_profile: toolchain.profile.clone(),
        nargo: tool(
            &toolchain.nargo,
            sh(&toolchain.nargo.to_string_lossy(), &["--version"])
                .lines()
                .next()
                .unwrap_or("")
                .to_string(),
        ),
        bb: tool(
            &toolchain.bb,
            sh(&toolchain.bb.to_string_lossy(), &["--version"]),
        ),
        circuits_repo: circuit_pins.repo.clone(),
        circuits_rev: circuit_pins.rev.clone(),
        witness_source: WITNESS_SOURCE,
        metering: METERING,
        adapters: infos,
        plan: PlanRecord {
            circuits: plan.circuits.clone(),
            verifiers: plan.verifiers.clone(),
            flavours: plan.flavours.clone(),
            repeats: plan.repeats,
            fuzz_per_proof: plan.fuzz_per_proof,
            fuzz_seed: plan.fuzz_seed,
            jobs: plan.jobs,
            oracle: !a.no_oracle,
            adapter_timeout_seconds: a.timeout,
        },
        cases: out.cases,
        cells: m.cells.len(),
        violations,
        vks: out.vks.clone(),
    };
    std::fs::write(
        a.out.join("run.json"),
        serde_json::to_string_pretty(&record)? + "\n",
    )?;
    println!(
        "zkd run: {} cases, {} cells, {} violations, {}s; wrote {}/{{matrix.json,report.md,report.json,run.json}}",
        out.cases,
        m.cells.len(),
        violations,
        t0.elapsed().as_secs(),
        a.out.display()
    );
    Ok(if violations > 0 && !a.allow_violations {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// Write `<out>/matrix.json` for `zkd run`. Refuses, before creating or touching anything, a
/// document that is not `/3` with `prover_profile` and `regressions` present (C15; CSK-003 B5,
/// decision "restrict"), such as one built by [`ResultMatrix::new`].
pub(crate) fn write_matrix_json(
    out: &Path,
    m: &ResultMatrix,
) -> Result<(), Box<dyn std::error::Error>> {
    if m.schema != MATRIX_SCHEMA_VERSION || m.prover_profile.is_none() || m.regressions.is_none() {
        return Err(format!(
            "refusing to write matrix.json: not a complete {MATRIX_SCHEMA_VERSION} document (schema {:?}, prover_profile and regressions required)",
            m.schema
        )
        .into());
    }
    let text = sik_zkd_report::to_json(m)?;
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("matrix.json"), text)?;
    Ok(())
}

/// `zkd circuits reproduce-vks` (ZKD-004).
pub fn reproduce_vks(checkout: &Path, work: &Path) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let t = Toolchain::from_env()?;
    t.verify_versions()?;
    let g = BbProofGenerator::new(t.clone(), checkout.to_path_buf(), work.join(&t.profile));
    println!("circuit\tprofile\tbytes\tsha256\tequal_to_committed");
    let mut bad = false;
    for c in CircuitId::ALL {
        let vk = g.write_vk(c)?;
        let sha = hex::encode(Sha256::digest(&vk));
        let ok = sha == c.spec().vk_sha256 && vk.len() == sik_zkd_core::flavour::VK_BYTES;
        bad |= !ok;
        println!("{}\t{}\t{}\t{sha}\t{ok}", c.stem(), t.profile, vk.len());
    }
    Ok(if bad {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_date_known_values() {
        assert_eq!(civil_date(0), "1970-01-01");
        assert_eq!(civil_date(20_400), "2025-11-08");
        assert_eq!(civil_date(20_765), "2026-11-08");
        assert_eq!(civil_date(11_016), "2000-02-29");
    }

    #[test]
    fn list_parsing_defaults_to_all_and_refuses_unknown() {
        let all = parse_list(&[], &CircuitId::ALL, CircuitId::from_stem, "circuit").unwrap();
        assert_eq!(all.len(), 6);
        let one = parse_list(
            &["register".into()],
            &CircuitId::ALL,
            CircuitId::from_stem,
            "circuit",
        )
        .unwrap();
        assert_eq!(one, [CircuitId::Register]);
        assert!(
            parse_list(
                &["nope".into()],
                &CircuitId::ALL,
                CircuitId::from_stem,
                "circuit"
            )
            .is_err()
        );
    }
}

/// Recorded tool paths must not carry the operator's home directory or user name into committed
/// run files (and from there into a hosted page): show them relative to the working directory
/// (the project root), else with `~` for the home directory, else as given.
fn redact_path(p: &Path) -> String {
    if let Ok(cwd) = std::env::current_dir()
        && let Ok(rel) = p.strip_prefix(&cwd)
    {
        return rel.display().to_string();
    }
    if let Some(home) = std::env::var_os("HOME")
        && let Ok(rel) = p.strip_prefix(Path::new(&home))
    {
        return format!("~/{}", rel.display());
    }
    p.display().to_string()
}

#[cfg(test)]
mod redact_tests {
    use super::redact_path;
    use std::path::Path;

    #[test]
    fn relative_to_cwd_and_never_the_absolute_home() {
        let cwd = std::env::current_dir().unwrap();
        let p = cwd.join(".toolchain/bb-0.87.0/bb");
        assert_eq!(redact_path(&p), ".toolchain/bb-0.87.0/bb");
        assert_eq!(redact_path(Path::new("/usr/bin/bb")), "/usr/bin/bb");
    }
}
