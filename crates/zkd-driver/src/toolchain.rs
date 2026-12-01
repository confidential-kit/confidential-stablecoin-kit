// SPDX-License-Identifier: Apache-2.0
//! Locate `nargo` and `bb` and check their versions against `pins/zk-diff-harness/toolchain.json`.

use sik_zkd_core::error::{Result, ZkdError};
use sik_zkd_core::pins;
use std::path::PathBuf;
use std::process::Command;

/// Resolved tool paths, normally from `eval "$(scripts/zk-diff-harness/zk-toolchain.sh)"`.
#[derive(Debug, Clone)]
pub struct Toolchain {
    /// Path to `nargo`.
    pub nargo: PathBuf,
    /// Path to `bb`.
    pub bb: PathBuf,
    /// Profile name (`oz` or `nethermind`), from `ZKD_TOOLCHAIN_PROFILE` (default `oz`).
    pub profile: String,
}

/// Extract the version from `nargo --version` output (`nargo version = 1.0.0-beta.11` on the first line).
pub fn parse_nargo_version(output: &str) -> Option<String> {
    output
        .lines()
        .find_map(|l| l.trim().strip_prefix("nargo version = "))
        .map(|v| v.trim().to_string())
}

/// Extract the version from `bb --version` output (a bare `v0.87.0` or `0.87.0`, possibly with
/// extra lines); bb 0.87.0 prints a bare `0.87.0` [P: run 2026-10-31].
pub fn parse_bb_version(output: &str) -> Option<String> {
    output
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.trim_start_matches('v').to_string())
        .filter(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
}

impl Toolchain {
    /// Read `NARGO`, `BB` and `ZKD_TOOLCHAIN_PROFILE` from the environment.
    pub fn from_env() -> Result<Self> {
        let get = |k: &str| {
            std::env::var_os(k).map(PathBuf::from).ok_or_else(|| {
                ZkdError::Toolchain(format!(
                    "{k} is not set; run: eval \"$(scripts/zk-diff-harness/zk-toolchain.sh)\""
                ))
            })
        };
        Ok(Self {
            nargo: get("NARGO")?,
            bb: get("BB")?,
            profile: std::env::var("ZKD_TOOLCHAIN_PROFILE").unwrap_or_else(|_| "oz".into()),
        })
    }

    /// Run both tools with `--version` and compare to the pinned profile.
    pub fn verify_versions(&self) -> Result<()> {
        let pins = pins::toolchain()?;
        let want = pins
            .profiles
            .get(&self.profile)
            .ok_or_else(|| ZkdError::Toolchain(format!("unknown profile {}", self.profile)))?;
        let nargo = run_version(&self.nargo)?;
        let bb = run_version(&self.bb)?;
        let got_nargo = parse_nargo_version(&nargo);
        let got_bb = parse_bb_version(&bb);
        if got_nargo.as_deref() != Some(want.nargo.as_str()) {
            return Err(ZkdError::Toolchain(format!(
                "nargo is {got_nargo:?}, profile {} wants {}",
                self.profile, want.nargo
            )));
        }
        if got_bb.as_deref() != Some(want.bb.as_str()) {
            return Err(ZkdError::Toolchain(format!(
                "bb is {got_bb:?}, profile {} wants {}",
                self.profile, want.bb
            )));
        }
        Ok(())
    }
}

fn run_version(bin: &PathBuf) -> Result<String> {
    let out = Command::new(bin).arg("--version").output()?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nargo_version_line() {
        let out = "nargo version = 1.0.0-beta.11\nnoirc version = 1.0.0-beta.11+abc\n";
        assert_eq!(parse_nargo_version(out).as_deref(), Some("1.0.0-beta.11"));
        assert_eq!(parse_nargo_version("garbage"), None);
    }

    #[test]
    fn parses_bb_version_with_or_without_v() {
        assert_eq!(parse_bb_version("v0.87.0\n").as_deref(), Some("0.87.0"));
        assert_eq!(parse_bb_version("0.87.0").as_deref(), Some("0.87.0"));
        assert_eq!(parse_bb_version("error: nope"), None);
        assert_eq!(parse_bb_version(""), None);
    }
}
