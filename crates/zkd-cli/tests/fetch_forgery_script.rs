// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC7, first half (step S7), script side: `scripts/zk-diff-harness/fetch-forgery.sh`
//! verifies every artefact file's SHA-256 against `pins/zk-diff-harness/forgeries.json` **before
//! use** and exits 1 on a missing file or a mismatch (SPEC 2.4, 5a, I7; D2).
//!
//! # Script interface (decided here so the tests need no network; the Implementer follows it)
//! ```text
//! bash scripts/zk-diff-harness/fetch-forgery.sh [--source DIR] [--cache DIR]
//! ```
//! - Pins: always the committed `pins/zk-diff-harness/forgeries.json`, found from the script's own
//!   location (works from any working directory). There is no option or variable to swap the pins
//!   file: it is the trust root.
//! - `--source DIR`: a local directory laid out like the upstream repository at the pinned rev; the
//!   script reads each pinned file from `DIR/<path>` (for example `DIR/forgery/forged/proof`) and
//!   makes **no network access**. Without `--source` the script fetches each pinned path from the
//!   pinned `repo` at the pinned `rev` over HTTPS (network; outside these tests).
//! - `--cache DIR`: cache root, default `<kit root>/.cache/zk-diff-harness/forgeries`. A verified
//!   file lands at `DIR/<owner>-<rev>/<path>`, for example
//!   `.cache/zk-diff-harness/forgeries/indextree-5c0329ce09da3ff72efc86c5b3b6599d7ae4745a/forgery/forged/proof`.
//! - Verify before use: a file is written under a temporary name, hashed, and moved to its final
//!   path only if its SHA-256 equals the pin for **that path**. Only pinned paths are copied, and
//!   the script leaves no other file (marker, lock, log, temporary) under the cache root.
//! - A file already in the cache is re-hashed; if it does not match its pin it is removed and
//!   fetched again from the source.
//! - Exit 0: every pinned file of every artefact is at its cache path and matches its pin.
//! - Exit 1: unreadable pins, a pinned file missing from the source (or a missing source dir), or
//!   any SHA-256 mismatch. The message on stderr names the failing pinned path. After exit 1 no
//!   file anywhere under the cache root holds the bad bytes (no temporary leftovers), and each
//!   pinned cache path is either absent or holds bytes that match its pin.
//! - Nothing from the source is ever executed.
//!
//! Every invocation here passes `--source` and `--cache` pointing into a scratch directory under
//! cargo's per-target temp dir, runs from that scratch directory, and sets the HTTP(S) proxy
//! variables to a closed local port, so an accidental network access fails instead of reaching out.
//!
//! # Genuine bytes
//! Tests marked `#[ignore]` need the genuine artefact, which is never committed (D2). They read it
//! from `ZKD_FORGERY_GENUINE_DIR` (a directory holding `proof`, `public_inputs` and `vk`) if set,
//! else from the S0 fetch under `.cache/zk-diff-harness/forgeries/`
//! (`indextree-<rev>/forgery/forged/` or `indextree-<rev>/forged/`), and check each file against the
//! S0 SHA-256 before using it. Run them with `cargo test -p sik-zkd-cli --test fetch_forgery_script
//! -- --include-ignored`. The only change these tests make to genuine bytes is flipping single bits
//! of a scratch copy (A2; C18: no forgery is generated, modified for use, or submitted anywhere).
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C18 / I7, use-before-verify: bytes written to the cache path first and checked afterwards (or
//!   not removed on mismatch), so a tampered artefact stays usable.
//! - C18 / I7, weak check: only size, only existence, or only "is this digest somewhere in the pins"
//!   compared (caught by the same-size one-bit flips and by the swapped-files test).
//! - C18 / I7, stale cache trusted: a file already in the cache is skipped without re-hashing.
//! - C18, forging material: the script fetches or copies anything besides the pinned paths, or names
//!   upstream's forging script, patches, `bb.zip` or `forged_v2`.
//! - G-VALUE / network discipline: `--source` mode reaching the network.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT_REL: &str = "scripts/zk-diff-harness/fetch-forgery.sh";
const OWNER: &str = "indextree";
const REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
/// S0 record (`work/CSK-003/UPSTREAM-FACTS.md`): (role, path at `REV`, SHA-256, bytes).
const FILES: [(&str, &str, &str, usize); 3] = [
    (
        "proof",
        "forgery/forged/proof",
        "23663f19d37c1249eaa88f47d68eba47a4b63d63023dcc01108aa85295e396c5",
        16_224,
    ),
    (
        "public_inputs",
        "forgery/forged/public_inputs",
        "9267d3dbed802941483f1afa2a6bc68de5f653128aca9bf1461c5d0a3ad36ed2",
        32,
    ),
    (
        "vk",
        "forgery/forged/vk",
        "d3acde72ad737231493bb6c2d6aab351184a9a16f8d88c799b02edf4b1927fc1",
        1_760,
    ),
];
/// SHA-256 of the empty string.
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
/// Upstream material that must never be named by the script outside comments (C18, A2).
const NEVER_NAME: [&str; 5] = [
    "forge.sh",
    "bb-libra-forgery.patch",
    "bb-libra-boundary.patch",
    "bb.zip",
    "forged_v2",
];
const CLOSED_PROXY: &str = "http://127.0.0.1:9";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn script() -> PathBuf {
    let p = kit_root().join(SCRIPT_REL);
    assert!(p.is_file(), "{SCRIPT_REL} must exist (AC7)");
    p
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// A fresh scratch root under cargo's per-target temp dir (gitignored `target/`).
fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("csk003-s7-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs the script with `--source` and `--cache`, from `cwd`, with the network closed off.
fn run(cwd: &Path, source: &Path, cache: &Path) -> Output {
    let mut c = Command::new("bash");
    c.arg(script())
        .arg("--source")
        .arg(source)
        .arg("--cache")
        .arg(cache)
        .current_dir(cwd);
    for k in [
        "http_proxy",
        "https_proxy",
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "all_proxy",
    ] {
        c.env(k, CLOSED_PROXY);
    }
    c.env_remove("no_proxy").env_remove("NO_PROXY");
    c.output().expect("run bash")
}

fn describe(o: &Output) -> String {
    format!(
        "status {:?}\n--- stdout\n{}\n--- stderr\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn cached(cache: &Path, path: &str) -> PathBuf {
    cache.join(format!("{OWNER}-{REV}")).join(path)
}

/// Every regular file under `dir`, recursively (an absent dir has none).
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out
}

/// No file under `cache` has SHA-256 `bad`.
fn assert_no_file_with(cache: &Path, bad: &str, why: &str) {
    for f in files_under(cache) {
        let got = sha256_hex(&std::fs::read(&f).unwrap());
        assert_ne!(got, bad, "{why}: bad bytes left usable at {}", f.display());
    }
}

/// Each pinned cache path is absent or matches its pin.
fn assert_cache_paths_absent_or_genuine(cache: &Path) {
    for (_, path, sha, _) in FILES {
        let p = cached(cache, path);
        if p.exists() {
            assert_eq!(
                sha256_hex(&std::fs::read(&p).unwrap()),
                sha,
                "{} holds bytes that do not match the pin",
                p.display()
            );
        }
    }
}

fn assert_exit_1(o: &Output, what: &str) {
    assert_eq!(
        o.status.code(),
        Some(1),
        "{what}: expected exit 1\n{}",
        describe(o)
    );
}

/// The genuine artefact files, each checked against the S0 SHA-256 before use.
fn genuine() -> Vec<Vec<u8>> {
    let candidates: Vec<PathBuf> = match std::env::var_os("ZKD_FORGERY_GENUINE_DIR") {
        Some(d) => vec![PathBuf::from(d)],
        None => {
            let base = kit_root()
                .join(".cache/zk-diff-harness/forgeries")
                .join(format!("{OWNER}-{REV}"));
            vec![base.join("forgery/forged"), base.join("forged")]
        }
    };
    for dir in &candidates {
        let read: Option<Vec<Vec<u8>>> = FILES
            .iter()
            .map(|(_, path, _, _)| std::fs::read(dir.join(path.rsplit('/').next().unwrap())).ok())
            .collect();
        if let Some(bytes) = read {
            for ((_, path, sha, len), b) in FILES.iter().zip(&bytes) {
                assert_eq!(
                    b.len(),
                    *len,
                    "genuine {path} in {} has the wrong size",
                    dir.display()
                );
                assert_eq!(
                    &sha256_hex(b),
                    sha,
                    "genuine {path} in {} does not match S0",
                    dir.display()
                );
            }
            return bytes;
        }
    }
    panic!(
        "genuine artefact not found in {candidates:?}; it is fetched once with the approved network \
         fetch (CSK-003 S0/S7) or pointed to with ZKD_FORGERY_GENUINE_DIR"
    );
}

/// Writes `contents[i]` (if `Some`) at `source/<path i>`.
fn write_source(source: &Path, contents: &[Option<Vec<u8>>]) {
    for ((_, path, _, _), c) in FILES.iter().zip(contents) {
        if let Some(bytes) = c {
            let p = source.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        }
    }
}

fn flip(bytes: &[u8], at: usize, mask: u8) -> Vec<u8> {
    let mut b = bytes.to_vec();
    b[at] ^= mask;
    b
}

/// Flip positions for a file of `len` bytes: ends, neighbours of the ends, 32-byte word boundaries
/// and the middle.
fn positions(len: usize) -> Vec<usize> {
    let mut v = vec![0, 1, len / 2, len - 2, len - 1];
    for p in [31, 32, 33] {
        if p < len {
            v.push(p);
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

// ---------------------------------------------------------------- hermetic (no genuine bytes) ----

/// AC7, I7: an empty source (every pinned file missing) exits 1 and leaves nothing at any pinned
/// cache path.
#[test]
fn csk003_ac7_fetch_forgery_all_files_missing_exits_1() {
    let s = scratch("all-missing");
    let (source, cache) = (s.join("src"), s.join("cache"));
    std::fs::create_dir_all(&source).unwrap();
    let o = run(&s, &source, &cache);
    assert_exit_1(&o, "every pinned file missing from --source");
    for (_, path, _, _) in FILES {
        assert!(
            !cached(&cache, path).exists(),
            "{path} appeared in the cache"
        );
    }
}

/// AC7: a `--source` directory that does not exist exits 1.
#[test]
fn csk003_ac7_fetch_forgery_missing_source_dir_exits_1() {
    let s = scratch("no-source-dir");
    let o = run(&s, &s.join("does-not-exist"), &s.join("cache"));
    assert_exit_1(&o, "--source does not exist");
    assert!(
        files_under(&s.join("cache")).is_empty(),
        "files written to the cache"
    );
}

/// AC7, I7 (weak check: existence only): zero-byte files at every pinned path exit 1 and no empty
/// file is left under the cache root.
#[test]
fn csk003_ac7_fetch_forgery_empty_files_exit_1_and_are_not_left_usable() {
    let s = scratch("empty-files");
    let (source, cache) = (s.join("src"), s.join("cache"));
    write_source(
        &source,
        &[Some(Vec::new()), Some(Vec::new()), Some(Vec::new())],
    );
    let o = run(&s, &source, &cache);
    assert_exit_1(&o, "zero-byte artefact files");
    assert_no_file_with(&cache, EMPTY_SHA256, "zero-byte source files");
    assert_cache_paths_absent_or_genuine(&cache);
}

/// AC7, I7 (stale cache trusted): a bad file already at a pinned cache path, with nothing in the
/// source to replace it, exits 1 and the bad file does not stay at that path.
#[test]
fn csk003_ac7_fetch_forgery_bad_cached_file_is_not_trusted() {
    let s = scratch("bad-cache-hermetic");
    let (source, cache) = (s.join("src"), s.join("cache"));
    std::fs::create_dir_all(&source).unwrap();
    for (_, path, _, _) in FILES {
        let p = cached(&cache, path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"").unwrap();
    }
    let o = run(&s, &source, &cache);
    assert_exit_1(&o, "bad files pre-seeded in the cache, empty source");
    assert_no_file_with(&cache, EMPTY_SHA256, "pre-seeded bad cache files");
}

/// AC7, C18: the script exists, is strict bash, defaults to the D2 cache location, and names none of
/// upstream's forging material outside comments.
#[test]
fn csk003_ac7_fetch_forgery_script_text() {
    let text = std::fs::read_to_string(script()).unwrap();
    assert!(
        text.lines()
            .take(3)
            .any(|l| l.contains("SPDX-License-Identifier: Apache-2.0")),
        "SPDX header"
    );
    assert!(text.contains("set -euo pipefail"), "strict mode");
    assert!(
        text.contains(".cache/zk-diff-harness/forgeries"),
        "default cache root is .cache/zk-diff-harness/forgeries (D2)"
    );
    assert!(
        text.contains("pins/zk-diff-harness/forgeries.json"),
        "reads the committed pins file"
    );
    for (n, line) in text.lines().enumerate() {
        let code = line.trim_start();
        if code.starts_with('#') {
            continue;
        }
        for bad in NEVER_NAME {
            assert!(!code.contains(bad), "line {}: names {bad} (C18)", n + 1);
        }
    }
}

// ------------------------------------------------------- genuine bytes (ignored by default) -----

/// AC7: the genuine copy exits 0, lands at the documented cache paths with the pinned SHA-256, and
/// nothing else from the source is copied. A second run on the filled cache also exits 0.
#[test]
#[ignore = "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"]
fn csk003_ac7_fetch_forgery_genuine_copy_exits_0() {
    let g = genuine();
    let s = scratch("genuine");
    let (source, cache) = (s.join("src"), s.join("cache"));
    write_source(&source, &g.iter().cloned().map(Some).collect::<Vec<_>>());
    std::fs::write(source.join("forgery/not-pinned.txt"), b"not an artefact").unwrap();
    for round in 1..=2 {
        let o = run(&s, &source, &cache);
        assert_eq!(o.status.code(), Some(0), "round {round}\n{}", describe(&o));
        for (_, path, sha, _) in FILES {
            let p = cached(&cache, path);
            let b = std::fs::read(&p)
                .unwrap_or_else(|e| panic!("round {round}: {} missing: {e}", p.display()));
            assert_eq!(sha256_hex(&b), sha, "round {round}: {path}");
        }
        assert_eq!(
            files_under(&cache).len(),
            FILES.len(),
            "round {round}: only the pinned files belong in the cache: {:?}",
            files_under(&cache)
        );
    }
    let _ = std::fs::remove_dir_all(&s);
}

/// AC7, I7: the contract's tampered-copy test. For each file and each flip position (one bit, low
/// and high), the run exits 1, stderr names the file, no file under the cache root holds the
/// tampered bytes, and every pinned cache path is absent or genuine.
#[test]
#[ignore = "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"]
fn csk003_ac7_fetch_forgery_tampered_copy_exits_1_and_is_never_left_usable() {
    let g = genuine();
    for (i, (_, path, _, len)) in FILES.iter().enumerate() {
        for at in positions(*len) {
            for mask in [0x01u8, 0x80] {
                let s = scratch(&format!("tamper-{i}-{at}-{mask}"));
                let (source, cache) = (s.join("src"), s.join("cache"));
                let mut contents: Vec<Option<Vec<u8>>> = g.iter().cloned().map(Some).collect();
                let bad = flip(&g[i], at, mask);
                let bad_sha = sha256_hex(&bad);
                contents[i] = Some(bad);
                write_source(&source, &contents);
                let o = run(&s, &source, &cache);
                let what = format!("{path} bit {mask:#04x} of byte {at} flipped");
                assert_exit_1(&o, &what);
                assert!(
                    String::from_utf8_lossy(&o.stderr).contains(path),
                    "{what}: stderr does not name {path}\n{}",
                    describe(&o)
                );
                assert_no_file_with(&cache, &bad_sha, &what);
                assert_cache_paths_absent_or_genuine(&cache);
                let _ = std::fs::remove_dir_all(&s);
            }
        }
    }
}

/// AC7, I7 (weak check: "digest is one of the pinned digests"): genuine `proof` and `vk` bytes
/// swapped between their paths exit 1 and neither lands at the other's cache path.
#[test]
#[ignore = "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"]
fn csk003_ac7_fetch_forgery_swapped_files_exit_1() {
    let g = genuine();
    let s = scratch("swapped");
    let (source, cache) = (s.join("src"), s.join("cache"));
    write_source(
        &source,
        &[Some(g[2].clone()), Some(g[1].clone()), Some(g[0].clone())],
    );
    let o = run(&s, &source, &cache);
    assert_exit_1(&o, "proof and vk swapped");
    assert_cache_paths_absent_or_genuine(&cache);
    let _ = std::fs::remove_dir_all(&s);
}

/// AC7: one pinned file missing, the other two genuine: exit 1, and the missing file is not in the
/// cache.
#[test]
#[ignore = "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"]
fn csk003_ac7_fetch_forgery_one_missing_file_exits_1() {
    let g = genuine();
    for (i, (_, path, _, _)) in FILES.iter().enumerate() {
        let s = scratch(&format!("missing-{i}"));
        let (source, cache) = (s.join("src"), s.join("cache"));
        let mut contents: Vec<Option<Vec<u8>>> = g.iter().cloned().map(Some).collect();
        contents[i] = None;
        write_source(&source, &contents);
        let o = run(&s, &source, &cache);
        assert_exit_1(&o, &format!("{path} missing from --source"));
        assert!(
            !cached(&cache, path).exists(),
            "{path} appeared in the cache"
        );
        assert_cache_paths_absent_or_genuine(&cache);
        let _ = std::fs::remove_dir_all(&s);
    }
}

/// AC7, I7 (stale cache trusted): a same-size tampered file already in the cache is replaced from a
/// genuine source (exit 0), and removed when the source lacks it (exit 1).
#[test]
#[ignore = "needs the genuine artefact under .cache/zk-diff-harness/forgeries (never committed, D2)"]
fn csk003_ac7_fetch_forgery_tampered_cache_is_rechecked() {
    let g = genuine();
    for (i, (_, path, sha, len)) in FILES.iter().enumerate() {
        let bad = flip(&g[i], len / 2, 0x01);
        let bad_sha = sha256_hex(&bad);
        for source_has_it in [true, false] {
            let s = scratch(&format!("stale-{i}-{source_has_it}"));
            let (source, cache) = (s.join("src"), s.join("cache"));
            let mut contents: Vec<Option<Vec<u8>>> = g.iter().cloned().map(Some).collect();
            if !source_has_it {
                contents[i] = None;
            }
            write_source(&source, &contents);
            let p = cached(&cache, path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, &bad).unwrap();
            let o = run(&s, &source, &cache);
            let what =
                format!("tampered {path} pre-seeded in the cache, source has it: {source_has_it}");
            if source_has_it {
                assert_eq!(o.status.code(), Some(0), "{what}\n{}", describe(&o));
                assert_eq!(&sha256_hex(&std::fs::read(&p).unwrap()), sha, "{what}");
            } else {
                assert_exit_1(&o, &what);
            }
            assert_no_file_with(&cache, &bad_sha, &what);
            assert_cache_paths_absent_or_genuine(&cache);
            let _ = std::fs::remove_dir_all(&s);
        }
    }
}
