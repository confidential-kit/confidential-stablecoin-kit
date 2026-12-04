// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC4, code part (step S3), black-box through the `zkd` binary:
//! - `zkd pins list` lists `nethermind_pr38_vulnerable` at `de1dfa75` (D5);
//! - `zkd pins check` covers the new verifier like every other one: it passes when every pinned
//!   verifier has an adapter that agrees, and fails when the vulnerable control's adapter is missing
//!   or pinned elsewhere;
//! - `zkd run --verifiers nethermind_pr38_vulnerable` is accepted by the id parser (SPEC 2.3: the
//!   control is "left out of the full-matrix plan unless named in `--verifiers`").
//!
//! The `pins check` tests run against a fabricated adapter tree in a scratch directory (one
//! `Cargo.toml` git line and one `VERIFIER_REV` line per adapter, values copied from the pins file
//! itself), never against the repository's adapters: the real `adapters/nethermind-pr38-vulnerable/`
//! is step S5. Nothing here builds or runs an adapter, and no assumption is made about the other
//! three verifiers' revs (S6 re-pins one of them).
//!
//! Bug classes guarded (ENGINEERING section 6; harness pins rule 7):
//! - C9 / pins drift: a pinned verifier that `pins check` silently skips, so its adapter can link a
//!   different commit than the pins say.
//! - C7 and D5: the vulnerable control's adapter built at a commit other than `de1dfa75` (for
//!   example the `feat/zk-fragile` head), which would make the regression "not real".
//! - C10: the `--verifiers` parser rejecting a valid id or accepting a near miss.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NEW_ID: &str = "nethermind_pr38_vulnerable";
const NEW_ADAPTER_DIR: &str = "nethermind-pr38-vulnerable";
const VULNERABLE_REV: &str = "de1dfa75cd6f86409eabb633ea741d0795e7b487";
/// UPSTREAM-FACTS: `feat/zk-fragile` head, 35 commits ahead of `de1dfa75`; not the control (D5).
const ZK_FRAGILE_HEAD: &str = "2b6a8eb9fb4b1ac2f90927b355f55263d2f5f334";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn zkd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zkd"))
        .args(args)
        .current_dir(kit_root())
        .env_remove("NARGO")
        .env_remove("BB")
        .output()
        .expect("run zkd")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Active pins as (id, repo, rev), read from the pins file (not from code).
fn active_pins() -> Vec<(String, String, String)> {
    let text = std::fs::read_to_string(kit_root().join("pins/zk-diff-harness/verifiers.json"))
        .expect("read pins");
    let v: serde_json::Value = serde_json::from_str(&text).expect("pins json");
    v["active"]
        .as_array()
        .expect("active[]")
        .iter()
        .map(|p| {
            (
                p["id"].as_str().unwrap().to_string(),
                p["repo"].as_str().unwrap().to_string(),
                p["rev"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn pin_of(id: &str) -> (String, String) {
    let (_, repo, rev) = active_pins()
        .into_iter()
        .find(|(i, _, _)| i == id)
        .unwrap_or_else(|| {
            panic!("pins/zk-diff-harness/verifiers.json has no active entry {id} (AC4)")
        });
    (repo, rev)
}

/// A fresh scratch root under cargo's per-target temp dir.
fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("csk003-s3-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// One fabricated adapter: just the two lines `pins check` reads.
fn write_adapter(root: &Path, dir: &str, repo: &str, cargo_rev: &str, const_rev: &str) {
    let a = root.join("adapters").join(dir);
    std::fs::create_dir_all(a.join("src")).unwrap();
    std::fs::write(
        a.join("Cargo.toml"),
        format!("ultrahonk_soroban_verifier = {{ git = \"{repo}\", rev = \"{cargo_rev}\" }}\n"),
    )
    .unwrap();
    std::fs::write(
        a.join("src/main.rs"),
        format!("const VERIFIER_REV: &str = \"{const_rev}\";\n"),
    )
    .unwrap();
}

/// Adapters for every active pin except the vulnerable control, each agreeing with the pins.
fn write_other_adapters(root: &Path) {
    for (id, repo, rev) in active_pins() {
        if id != NEW_ID {
            write_adapter(root, &id.replace('_', "-"), &repo, &rev, &rev);
        }
    }
}

fn pins_check(root: &Path) -> Output {
    zkd(&["pins", "check", "--root", root.to_str().unwrap()])
}

#[test]
fn csk003_ac4_pins_list_shows_the_vulnerable_control_at_de1dfa75() {
    let out = zkd(&["pins", "list"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let row = stdout
        .lines()
        .find(|l| l.split('\t').next() == Some(NEW_ID))
        .unwrap_or_else(|| panic!("`zkd pins list` has no row for {NEW_ID}:\n{stdout}"));
    let cols: Vec<&str> = row.split('\t').collect();
    assert_eq!(
        cols,
        [
            NEW_ID,
            "https://github.com/indextree/rs-soroban-ultrahonk",
            VULNERABLE_REV,
            "crates/ultrahonk-soroban-verifier"
        ]
    );
    assert_eq!(stdout.lines().count(), 4, "four active verifiers (AC4)");
}

#[test]
fn csk003_ac4_pins_check_passes_when_every_pinned_verifier_has_an_agreeing_adapter() {
    let (repo, rev) = pin_of(NEW_ID);
    assert_eq!(rev, VULNERABLE_REV, "D5");
    let root = scratch("all-agree");
    write_other_adapters(&root);
    write_adapter(&root, NEW_ADAPTER_DIR, &repo, &rev, &rev);
    let out = pins_check(&root);
    assert!(
        out.status.success(),
        "pins check must accept a tree where every pinned adapter agrees:\n{}",
        stderr(&out)
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn csk003_ac4_pins_check_fails_when_the_vulnerable_adapter_is_missing() {
    let root = scratch("missing");
    write_other_adapters(&root);
    let out = pins_check(&root);
    let err = stderr(&out);
    assert!(
        !out.status.success(),
        "pins check passed although adapters/{NEW_ADAPTER_DIR}/ is missing; {NEW_ID} must be \
         checked like every pinned verifier:\n{err}"
    );
    assert!(
        err.contains(NEW_ID),
        "the problem must name {NEW_ID}:\n{err}"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn csk003_ac4_pins_check_fails_when_the_vulnerable_adapter_links_another_commit() {
    let (repo, rev) = pin_of(NEW_ID);
    // Cargo.toml at the wrong commit; VERIFIER_REV at the wrong commit; each alone must fail.
    for (case, cargo_rev, const_rev) in [
        ("cargo-rev", ZK_FRAGILE_HEAD, rev.as_str()),
        ("const-rev", rev.as_str(), ZK_FRAGILE_HEAD),
    ] {
        let root = scratch(case);
        write_other_adapters(&root);
        write_adapter(&root, NEW_ADAPTER_DIR, &repo, cargo_rev, const_rev);
        let out = pins_check(&root);
        let err = stderr(&out);
        assert!(
            !out.status.success(),
            "{case}: pins check passed with adapters/{NEW_ADAPTER_DIR} at {ZK_FRAGILE_HEAD}:\n{err}"
        );
        assert!(
            err.contains(NEW_ID),
            "{case}: the problem must name {NEW_ID}:\n{err}"
        );
        let _ = std::fs::remove_dir_all(root);
    }
}

/// SPEC 2.3: the control runs in the full matrix only when named in `--verifiers`, so the id parser
/// must accept it. The run then stops later (no NARGO/BB, no checkout); only the id error matters.
#[test]
fn csk003_ac4_run_accepts_the_vulnerable_id_in_verifiers() {
    let s = scratch("run");
    let base = |ids: &str| {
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
    };
    // Learn the parser's wording from a near miss, then require that the real id does not get it.
    let near_miss = format!("{NEW_ID}_typo");
    let bad = base(&near_miss);
    let bad_err = stderr(&bad);
    assert!(!bad.status.success());
    let id_error = bad_err
        .lines()
        .find(|l| l.contains(&near_miss))
        .unwrap_or_else(|| panic!("near miss {near_miss:?} must be named as an error:\n{bad_err}"))
        .replace(&near_miss, NEW_ID);
    for ids in [NEW_ID.to_string(), format!("nethermind_pr38,{NEW_ID}")] {
        let out = base(&ids);
        let err = stderr(&out);
        assert!(
            !err.contains(&id_error),
            "`zkd run --verifiers {ids}` rejected the id: {id_error}"
        );
    }
    assert!(
        !s.join("o").exists(),
        "a run that stops before proving must not write reports"
    );
    let _ = std::fs::remove_dir_all(s);
}
