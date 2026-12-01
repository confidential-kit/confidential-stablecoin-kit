// SPDX-License-Identifier: Apache-2.0
//! ZKD-001: every `zkd` invocation prints the evidence notice and the G-ZK status on stderr, and
//! every rendered report carries both (AGENTS.md rule 2).

use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use std::process::Command;

fn zkd(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_zkd"))
        .args(args)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("run zkd")
}

#[test]
fn notice_on_every_subcommand() {
    for args in [
        vec!["banner"],
        vec!["pins", "list"],
        vec!["pins", "check"],
        vec!["circuits", "list"],
        vec!["circuits", "check", "/nonexistent"],
        vec!["toolchain"],
        vec!["run", "--checkout", "/nonexistent"],
    ] {
        let out = zkd(&args);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(EVIDENCE_NOTICE), "{args:?}: notice missing");
        assert!(err.contains(G_ZK_STATUS), "{args:?}: gate status missing");
    }
}

#[test]
fn notice_in_rendered_reports() {
    let dir = std::env::temp_dir().join(format!("zkd-notice-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let m = ResultMatrix::new("2026-11-08", "t", "ddc327e");
    let input = dir.join("m.json");
    std::fs::write(&input, serde_json::to_string(&m).unwrap()).unwrap();
    let out = zkd(&[
        "report",
        "--input",
        input.to_str().unwrap(),
        "--out-dir",
        dir.to_str().unwrap(),
    ]);
    assert!(out.status.success());
    let md = std::fs::read_to_string(dir.join("report.md")).unwrap();
    let head: String = md.lines().take(5).collect::<Vec<_>>().join("\n");
    assert!(
        head.contains(EVIDENCE_NOTICE) && head.contains(G_ZK_STATUS),
        "{head}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(json["notice"], EVIDENCE_NOTICE);
    assert_eq!(json["gate_status"], G_ZK_STATUS);
    // A matrix without the notice is refused.
    let mut bad = m.clone();
    bad.notice = "something softer".into();
    std::fs::write(&input, serde_json::to_string(&bad).unwrap()).unwrap();
    let out = zkd(&[
        "report",
        "--input",
        input.to_str().unwrap(),
        "--out-dir",
        dir.to_str().unwrap(),
    ]);
    assert!(!out.status.success());
    let _ = std::fs::remove_dir_all(dir);
}
