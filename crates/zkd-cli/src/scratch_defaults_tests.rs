// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC1 (review finding F1 of CSK-002; decision D1): the scratch defaults of `zkd` resolve
//! under `.cache/zk-diff-harness/` (SPEC section 9, scratch-defaults table; invariant I5).
//!
//! Bug class guarded (not a section 6 crypto class): scratch output written into the tracked
//! `work/` tree, where proofs, witnesses and build output can be committed by accident (SPEC I5;
//! G-SECRETS hygiene). Each test parses one command with no flags, exactly as a user would type
//! it, and reads the value clap fills in from the default.

use super::Cli;
use clap::parser::ValueSource;
use clap::{ArgMatches, CommandFactory, Parser};
use std::path::{Component, Path, PathBuf};

/// SPEC section 9: every scratch default lives below this directory (gitignored as `.cache/`).
const SCRATCH_ROOT: &str = ".cache/zk-diff-harness";

/// Parse `argv` with no optional flags, walk down `subcommands`, and return the path that clap
/// filled in from its default for the one argument among `ids` that the command defines.
/// More than one id is accepted only so the test does not depend on the Rust field name.
fn parsed_default(argv: &[&str], subcommands: &[&str], ids: &[&str]) -> PathBuf {
    // The typed parser must accept the command with no flags at all.
    if let Err(e) = Cli::try_parse_from(argv) {
        panic!("{argv:?} with no flags must parse: {e}");
    }
    let matches = Cli::command()
        .try_get_matches_from(argv)
        .unwrap_or_else(|e| panic!("{argv:?} with no flags must parse: {e}"));
    let mut m: &ArgMatches = &matches;
    for name in subcommands {
        m = m
            .subcommand_matches(name)
            .unwrap_or_else(|| panic!("{argv:?}: subcommand {name:?} not matched"));
    }
    let found: Vec<(&str, PathBuf)> = ids
        .iter()
        .filter_map(|id| match m.try_get_one::<PathBuf>(id) {
            Ok(Some(p)) => Some((*id, p.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{argv:?}: expected exactly one scratch path argument among {ids:?}, found {found:?}"
    );
    let (id, path) = found.into_iter().next().expect("one element");
    assert_eq!(
        m.value_source(id),
        Some(ValueSource::DefaultValue),
        "{argv:?}: {id} was not filled from its default"
    );
    path
}

/// The default must be relative, must not sit in the tracked `work/` tree, must sit below
/// `SCRATCH_ROOT`, and must equal the SPEC section 9 table entry.
fn assert_scratch_default(what: &str, got: &Path, spec: &str) {
    assert!(
        got.is_relative(),
        "{what}: default {got:?} must be relative to the kit root, SPEC section 9 says {spec}"
    );
    assert!(
        !got.components()
            .any(|c| c == Component::Normal("work".as_ref())),
        "{what}: default {got:?} is still under the tracked work/ tree; SPEC section 9 and I5 \
         say {spec}"
    );
    assert!(
        got.starts_with(SCRATCH_ROOT),
        "{what}: default {got:?} is not under {SCRATCH_ROOT}/; SPEC section 9 says {spec}"
    );
    assert_eq!(
        got,
        Path::new(spec),
        "{what}: default differs from the SPEC section 9 table"
    );
}

fn run_work_default() -> PathBuf {
    parsed_default(&["zkd", "run"], &["run"], &["work"])
}

fn witness_out_default() -> PathBuf {
    // The flag is `--out-dir` in the code and `--out` in SPEC section 9; AC1 is about the default
    // only, so either field name is accepted here.
    parsed_default(
        &["zkd", "circuits", "witness"],
        &["circuits", "witness"],
        &["out_dir", "out"],
    )
}

fn reproduce_vks_work_default() -> PathBuf {
    parsed_default(
        &["zkd", "circuits", "reproduce-vks"],
        &["circuits", "reproduce-vks"],
        &["work"],
    )
}

#[test]
fn csk003_ac1_run_work_default_is_under_cache() {
    assert_scratch_default(
        "zkd run --work",
        &run_work_default(),
        ".cache/zk-diff-harness/run",
    );
}

#[test]
fn csk003_ac1_circuits_witness_out_default_is_under_cache() {
    assert_scratch_default(
        "zkd circuits witness --out",
        &witness_out_default(),
        ".cache/zk-diff-harness/witnesses",
    );
}

#[test]
fn csk003_ac1_circuits_reproduce_vks_work_default_is_under_cache() {
    assert_scratch_default(
        "zkd circuits reproduce-vks --work",
        &reproduce_vks_work_default(),
        ".cache/zk-diff-harness/reproduce-vks",
    );
}

/// SPEC section 9 gives each command its own scratch directory. Two commands sharing one (or one
/// nested inside another) would let one run clobber or pick up another's files.
#[test]
fn csk003_ac1_scratch_defaults_are_disjoint_and_under_cache() {
    let all = [
        ("zkd run --work", run_work_default()),
        ("zkd circuits witness --out", witness_out_default()),
        (
            "zkd circuits reproduce-vks --work",
            reproduce_vks_work_default(),
        ),
    ];
    for (what, p) in &all {
        assert!(
            p.starts_with(SCRATCH_ROOT) && p != Path::new(SCRATCH_ROOT),
            "{what}: default {p:?} must be a subdirectory of {SCRATCH_ROOT}/"
        );
    }
    for (i, (a_what, a)) in all.iter().enumerate() {
        for (b_what, b) in all.iter().skip(i + 1) {
            assert!(
                !a.starts_with(b) && !b.starts_with(a),
                "{a_what} ({a:?}) and {b_what} ({b:?}) must not share or nest scratch dirs"
            );
        }
    }
}
