// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC1 (F1; D1; SPEC section 9 scratch-defaults table; invariant I5):
//! - the scratch directory used by `tests/native.rs` is `.cache/zk-diff-harness/native-test`;
//! - no source under `crates/` names a path in the tracked `work/` tree (the contract's
//!   AC1 grep under `crates/` for a double quote followed by `work/`, as a test).
//!
//! `tests/native.rs` needs nargo and bb and is `#[ignore]`d in a normal run, so its scratch path
//! is checked from the source text: string literals only, comments skipped.
//!
//! Bug class guarded (not a section 6 crypto class): scratch output written into the tracked
//! `work/` tree and committed by accident (SPEC I5).

use std::path::{Path, PathBuf};

const NATIVE_TEST_SCRATCH: &str = ".cache/zk-diff-harness/native-test";

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The contents of every ordinary `"..."` string literal in `src`, outside `//` comments.
/// Escapes are kept as written; this is enough for path literals.
fn string_literals(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in src.lines() {
        let mut chars = line.chars().peekable();
        let mut in_str = false;
        let mut cur = String::new();
        while let Some(c) = chars.next() {
            if in_str {
                match c {
                    '\\' => {
                        cur.push(c);
                        if let Some(n) = chars.next() {
                            cur.push(n);
                        }
                    }
                    '"' => {
                        out.push(std::mem::take(&mut cur));
                        in_str = false;
                    }
                    _ => cur.push(c),
                }
            } else if c == '/' && chars.peek() == Some(&'/') {
                break;
            } else if c == '\'' {
                // Skip a char literal such as '"' so its quote does not open a string.
                let rest: String = chars.clone().take(3).collect();
                if rest.starts_with("\"'") || rest.starts_with("\\\"'") {
                    let skip = if rest.starts_with("\"'") { 2 } else { 3 };
                    for _ in 0..skip {
                        chars.next();
                    }
                }
            } else if c == '"' {
                in_str = true;
            }
        }
    }
    out
}

fn names_work_tree(lit: &str) -> bool {
    let lit = lit.trim_start_matches("./");
    lit.split('/').any(|seg| seg == "work")
}

#[test]
fn csk003_ac1_native_test_scratch_dir_is_under_cache() {
    let path = manifest_dir().join("tests/native.rs");
    let src = std::fs::read_to_string(&path).expect("read tests/native.rs");
    let lits = string_literals(&src);
    let in_work: Vec<&String> = lits.iter().filter(|l| names_work_tree(l)).collect();
    assert!(
        in_work.is_empty(),
        "tests/native.rs still uses a scratch path in the tracked work/ tree: {in_work:?}; \
         SPEC section 9 says {NATIVE_TEST_SCRATCH}"
    );
    assert!(
        lits.iter().any(|l| l.contains(NATIVE_TEST_SCRATCH)),
        "tests/native.rs has no string literal naming {NATIVE_TEST_SCRATCH} (SPEC section 9)"
    );
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {dir:?}: {e}"))
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            walk(&p, files);
        } else {
            files.push(p);
        }
    }
}

/// The contract's AC1 grep (a double quote followed by `work/`, anywhere under `crates/`) must
/// print nothing. The needle is built at run time so this file does not match itself.
#[test]
fn csk003_ac1_no_work_tree_path_literal_under_crates() {
    let crates = manifest_dir().join("..");
    let needle: Vec<u8> = format!("{}{}", '"', concat!("wo", "rk/")).into_bytes();
    let mut files = Vec::new();
    walk(&crates, &mut files);
    assert!(!files.is_empty(), "no files found under {crates:?}");
    let mut hits = Vec::new();
    for f in &files {
        let bytes = std::fs::read(f).unwrap_or_else(|e| panic!("read {f:?}: {e}"));
        for (n, line) in bytes.split(|b| *b == b'\n').enumerate() {
            if line.windows(needle.len()).any(|w| w == needle.as_slice()) {
                let rel = f.strip_prefix(&crates).unwrap_or(f);
                hits.push(format!(
                    "crates/{}:{}: {}",
                    rel.display(),
                    n + 1,
                    String::from_utf8_lossy(line).trim()
                ));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "paths in the tracked work/ tree are still named under crates/ (SPEC I5, section 9):\n{}",
        hits.join("\n")
    );
}

#[test]
fn string_literal_scanner_self_check() {
    let src = concat!(
        "let a = \"x/y\"; // \"commented\"\n",
        "let b = '\"'; let c = \"z\";\n",
        "let d = \"esc\\\"aped\";\n",
    );
    assert_eq!(
        string_literals(src),
        vec![
            "x/y".to_string(),
            "z".to_string(),
            "esc\\\"aped".to_string()
        ]
    );
    assert!(names_work_tree(concat!("wo", "rk/native")));
    assert!(names_work_tree(concat!("./wo", "rk")));
    assert!(!names_work_tree(NATIVE_TEST_SCRATCH));
    assert!(!names_work_tree("network/x"));
}
