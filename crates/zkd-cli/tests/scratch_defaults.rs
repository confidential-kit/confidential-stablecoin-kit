// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC1 (F1; D1; SPEC section 9 scratch-defaults table; invariant I5), black-box half:
//! the defaults a user sees in `zkd <command> --help` are under `.cache/zk-diff-harness/`.
//! The unit half (parse with no flags) is `src/scratch_defaults_tests.rs`; the last test here
//! keeps that module wired into the binary crate so it cannot silently stop running.
//!
//! Bug class guarded (not a section 6 crypto class): scratch output written into the tracked
//! `work/` tree and committed by accident (SPEC I5).

use std::process::Command;

fn help(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_zkd"))
        .args(args)
        .arg("--help")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("run zkd");
    assert!(
        out.status.success(),
        "{args:?} --help exited {:?}",
        out.status
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn assert_help_default(args: &[&str], spec: &str) {
    let text = help(args);
    let shown = format!("[default: {spec}]");
    let old = format!("[default: {}", concat!("wo", "rk/"));
    assert!(
        !text.contains(&old),
        "zkd {args:?} --help still shows a default under the tracked work/ tree; SPEC section 9 \
         says {spec}:\n{text}"
    );
    assert!(
        text.contains(&shown),
        "zkd {args:?} --help does not show {shown} (SPEC section 9):\n{text}"
    );
}

#[test]
fn csk003_ac1_help_shows_run_work_default_under_cache() {
    assert_help_default(&["run"], ".cache/zk-diff-harness/run");
}

#[test]
fn csk003_ac1_help_shows_witness_out_default_under_cache() {
    assert_help_default(&["circuits", "witness"], ".cache/zk-diff-harness/witnesses");
}

#[test]
fn csk003_ac1_help_shows_reproduce_vks_work_default_under_cache() {
    assert_help_default(
        &["circuits", "reproduce-vks"],
        ".cache/zk-diff-harness/reproduce-vks",
    );
}

/// Guards against the unit tests being dropped by removing their module declaration.
#[test]
fn csk003_ac1_unit_tests_stay_wired_into_the_binary_crate() {
    let main_rs = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs"))
        .expect("read src/main.rs");
    let lines: Vec<&str> = main_rs.lines().map(str::trim).collect();
    let wired = lines
        .windows(2)
        .any(|w| w[0] == "#[cfg(test)]" && w[1] == "mod scratch_defaults_tests;");
    assert!(
        wired,
        "src/main.rs must declare `#[cfg(test)] mod scratch_defaults_tests;` (CSK-003 AC1 unit tests)"
    );
}
