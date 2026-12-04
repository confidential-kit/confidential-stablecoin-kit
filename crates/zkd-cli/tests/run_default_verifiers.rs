// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC4, S3/S5 review round, items 2 and 3 (`work/CSK-003/REVIEW-S3-S5.md`).
//!
//! SPEC 2.3: `nethermind_pr38_vulnerable` "runs in the regression family (section 5a) and is left
//! out of the full-matrix plan unless named in `--verifiers`". Two lists can stand for "the
//! full matrix": `Plan::full().verifiers` (checked by the locked `vulnerable_control_plan.rs`)
//! and `VerifierId::ALL`, the list the default of `zkd run` was built from. If the control
//! were added to `ALL` and filtered only in `Plan::full()`, every locked test still passes but
//! `zkd run` without `--verifiers` would run the known-forgeable verifier in the full matrix.
//! This file pins the two lists together and keeps the control out of both, so whichever of
//! them the default of `zkd run` is built from, it is the full-matrix plan. It also checks,
//! through the binary, that the parser accepts the control when it is named.
//!
//! Ids are compared as strings (`VerifierId::key`) and reached with `VerifierId::from_key`, not
//! by variant name.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C7 / C18 scope: the known-vulnerable control joins the default `zkd run` matrix without
//!   anyone naming it, so published full-matrix verdicts include a verifier meant for the
//!   regression family only (SPEC 2.3, 5a).
//! - C9 (lists kept in step): two hand-kept "full matrix" lists (`VerifierId::ALL`,
//!   `Plan::full().verifiers`) drift apart, so different entry points run different matrices.
//! - C10 (input boundary): the `--verifiers` parser rejects the valid control id, or accepts a
//!   near miss of it.
//!
//! What this file cannot see: the default inside `zkd run` itself is in the binary crate and is
//! only used after the toolchain and checkout checks, which need nargo, bb and OZ's circuits.
//! If that default were built from a third list (for example `VerifierId::KNOWN`), nothing here
//! would notice; see the hand-off report for CSK-003.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sik_zkd_core::verifier::VerifierId;
use sik_zkd_harness::run::Plan;

const CONTROL: &str = "nethermind_pr38_vulnerable";
/// The full-matrix verifiers of SPEC 2.3: every row except the vulnerable control.
const FULL_MATRIX_IDS: [&str; 3] = ["nethermind_main", "nethermind_pr38", "perch_zk"];

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sorted_keys(ids: &[VerifierId]) -> Vec<&'static str> {
    let mut k: Vec<&'static str> = ids.iter().map(|v| v.key()).collect();
    k.sort_unstable();
    k
}

fn zkd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zkd"))
        .args(args)
        .current_dir(kit_root())
        // No toolchain: a run that gets past the id parser stops at the toolchain check.
        .env_remove("NARGO")
        .env_remove("BB")
        .output()
        .expect("run zkd")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// The last `zkd: error:` line, i.e. the error the run stopped on.
fn stop_error(o: &Output) -> String {
    stderr(o)
        .lines()
        .rfind(|l| l.starts_with("zkd: error:"))
        .unwrap_or("")
        .to_string()
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("csk003-s3fix-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `zkd run --verifiers <ids>` with a checkout that does not exist and no toolchain.
fn run_with_verifiers(s: &Path, ids: &str) -> Output {
    zkd(&[
        "run",
        "--checkout",
        "/nonexistent",
        "--work",
        s.join("w").to_str().unwrap(),
        "--out",
        s.join("o").to_str().unwrap(),
        "--verifiers",
        ids,
    ])
}

/// Item 2. `VerifierId::ALL` is the full matrix of SPEC 2.3 and nothing else: the control is
/// not in it. Fails if the control is added to `ALL` (with or without a filter elsewhere).
#[test]
fn csk003_s3fix_verifier_all_is_the_full_matrix_without_the_control() {
    let all = sorted_keys(&VerifierId::ALL);
    assert!(
        !all.contains(&CONTROL),
        "VerifierId::ALL must not contain {CONTROL} (SPEC 2.3: left out of the full-matrix \
         plan unless named in --verifiers); got {all:?}"
    );
    assert_eq!(
        all, FULL_MATRIX_IDS,
        "VerifierId::ALL is the three full-matrix verifiers of SPEC 2.3"
    );
    // The control is still a known id; it is only kept out of the default list.
    let control = VerifierId::from_key(CONTROL)
        .unwrap_or_else(|| panic!("VerifierId::from_key({CONTROL:?}) must resolve (AC4)"));
    assert_eq!(control.key(), CONTROL);
}

/// Item 2. The two "full matrix" lists are the same list: `Plan::full().verifiers` equals
/// `VerifierId::ALL` as a set of ids, with no duplicates. Fails if one of them filters the
/// control (or anything else) and the other does not, so the default of `zkd run` cannot
/// differ from the full-matrix plan whichever of the two it is built from.
#[test]
fn csk003_s3fix_full_plan_and_verifier_all_are_the_same_list() {
    let plan = Plan::full();
    let plan_keys = sorted_keys(&plan.verifiers);
    let all_keys = sorted_keys(&VerifierId::ALL);
    assert_eq!(
        plan.verifiers.len(),
        VerifierId::ALL.len(),
        "Plan::full() and VerifierId::ALL differ in length: plan {plan_keys:?}, ALL {all_keys:?}"
    );
    assert_eq!(
        plan_keys, all_keys,
        "the default verifier list of `zkd run` (VerifierId::ALL) must equal the full-matrix \
         plan (Plan::full().verifiers)"
    );
    let mut dedup = plan_keys.clone();
    dedup.dedup();
    assert_eq!(dedup, plan_keys, "Plan::full() names a verifier twice");
    assert!(!plan_keys.contains(&CONTROL));
}

/// Item 3. Naming the control in `--verifiers` is accepted by the parser: the run gets past id
/// parsing and stops at the next stage (the toolchain check, since NARGO and BB are unset).
/// Also checks that near misses of the id stop at the parser and are named.
#[test]
fn csk003_s3fix_run_parser_accepts_the_named_control() {
    let s = scratch("parse");

    // Reference: a full-matrix id passes the parser; record where the run stops next.
    let reference = run_with_verifiers(&s, "nethermind_pr38");
    assert!(!reference.status.success());
    let next_stage = stop_error(&reference);
    assert!(
        next_stage.contains("toolchain"),
        "with NARGO/BB unset, a run with a valid id must stop at the toolchain check; got \
         {next_stage:?}\n{}",
        stderr(&reference)
    );

    for ids in [
        CONTROL.to_string(),
        format!("nethermind_pr38,{CONTROL}"),
        format!("{CONTROL},perch_zk"),
        FULL_MATRIX_IDS.join(",") + "," + CONTROL,
    ] {
        let out = run_with_verifiers(&s, &ids);
        let err = stop_error(&out);
        assert_eq!(
            err,
            next_stage,
            "`zkd run --verifiers {ids}` must pass the id parser and stop where a valid \
             full-matrix id stops:\n{}",
            stderr(&out)
        );
    }

    // Near misses stop at the parser, before the toolchain, and the error names them.
    for bad in [
        format!("{CONTROL}_x"),
        CONTROL[..CONTROL.len() - 1].to_string(),
        format!("x{CONTROL}"),
    ] {
        let out = run_with_verifiers(&s, &bad);
        let err = stop_error(&out);
        assert!(!out.status.success(), "{bad:?} accepted");
        assert_ne!(err, next_stage, "near miss {bad:?} passed the id parser");
        assert!(
            err.contains(&bad),
            "the parser error for {bad:?} must name it; got {err:?}"
        );
    }

    assert!(
        !s.join("o").exists(),
        "a run that stops before proving must not write reports"
    );
    let _ = std::fs::remove_dir_all(s);
}

/// Item 2, documentation side. If the `--verifiers` help states its default, the default it
/// states is the full-matrix plan: it does not name the control and any count it gives ("all
/// three") is the length of `Plan::full().verifiers`.
#[test]
fn csk003_s3fix_run_help_default_matches_the_full_plan() {
    let out = zkd(&["run", "--help"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = help
        .lines()
        .find(|l| l.trim_start().starts_with("--verifiers"))
        .unwrap_or_else(|| panic!("`zkd run --help` has no --verifiers line:\n{help}"));
    let Some(start) = line.find("(default:") else {
        return; // no stated default; nothing to compare
    };
    let stated = &line[start..];
    assert!(
        !stated.contains(CONTROL),
        "the stated default of --verifiers names {CONTROL}: {line}"
    );
    let words = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    let full = Plan::full().verifiers.len();
    for (n, w) in words.iter().enumerate() {
        let said = stated.contains(&format!("all {w}")) || stated.contains(&format!("all {n}"));
        if said {
            assert_eq!(
                n, full,
                "--verifiers help says the default is all {w}, the full-matrix plan has {full}: \
                 {line}"
            );
        }
    }
}
