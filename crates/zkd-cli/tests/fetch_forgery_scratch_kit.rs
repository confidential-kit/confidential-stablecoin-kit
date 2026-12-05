// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC7, first half (step S7 fix round): `scripts/zk-diff-harness/fetch-forgery.sh` run
//! against a **scratch kit root** with **made-up pins and made-up bytes**, so every test runs by
//! default (no `#[ignore]`), with no genuine artefact and no network. Review findings R1-R5 in
//! `work/CSK-003/REVIEW-S7.md`; SPEC 2.4 (including "Cache symlinks"), 5a and I7.
//!
//! # Technique
//! Each test makes `<scratch>/` under cargo's per-target temp dir, copies the committed script to
//! `<scratch>/scripts/zk-diff-harness/fetch-forgery.sh` and writes
//! `<scratch>/pins/zk-diff-harness/forgeries.json`. The script finds its pins from its own location
//! (interface in the header of `fetch_forgery_script.rs`), so the copy reads the scratch pins. The
//! pinned bytes are short deterministic byte patterns made up here; they are not, and do not
//! resemble, any proof, verifying key or forgery (C18: these are rejection tests only). Every run
//! passes `--source` (no network access) and sets the HTTP(S) proxy variables to a closed local
//! port.
//!
//! # Bug classes guarded (ENGINEERING section 6)
//! - R1, C18 / I7 use-before-verify and weak check: wrong bytes of the right size, swapped files,
//!   or a tampered cached file accepted. With the SHA-256 comparison removed from the script these
//!   tests fail (checked by the Test author against a mutated scratch copy, `red-S7fix.log`).
//! - R2, I5 scratch location: the default cache root is not `<kit root>/.cache/zk-diff-harness/
//!   forgeries/` (checked by behaviour, not by a text search a comment satisfies).
//! - R3, C10 strict parsing at a boundary: path traversal (`..`, absolute, empty or `.`
//!   components), unknown keys, duplicate keys (parser-differential ambiguity), non-canonical
//!   SHA-256 text, duplicated or missing roles. Each must exit 1 and write nothing.
//! - R4, link following on write: a symlinked directory below the cache root sends files outside
//!   the cache root.
//! - R5, link following on read (stale cache trusted): a symlink at a pinned cache path is accepted
//!   as cached, or its target is written or deleted.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT_REL: &str = "scripts/zk-diff-harness/fetch-forgery.sh";
const PINS_REL: &str = "pins/zk-diff-harness/forgeries.json";
const REPO: &str = "https://github.com/example/madeup";
const OWNER: &str = "example";
const REV: &str = "0123456789abcdef0123456789abcdef01234567";
const DEMONSTRATED: &str = "fedcba9876543210fedcba9876543210fedcba98";
/// (role, path, length) of the made-up files. `public_inputs` and `vk` have the same length so a
/// swap between them is a same-size swap.
const FILES: [(&str, &str, usize); 3] = [
    ("proof", "made-up/nested/proof.bin", 96),
    ("public_inputs", "made-up/public_inputs.bin", 32),
    ("vk", "made-up/nested/vk.bin", 32),
];
const CLOSED_PROXY: &str = "http://127.0.0.1:9";

fn kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Made-up bytes for file `i`: a short arithmetic pattern, distinct per file.
fn made_up(i: usize) -> Vec<u8> {
    let seed = [0x66u8, 0x22, 0x91][i];
    (0..FILES[i].2)
        .map(|j| (j as u8).wrapping_mul(37).wrapping_add(seed))
        .collect()
}

fn all_made_up() -> Vec<Option<Vec<u8>>> {
    (0..FILES.len()).map(|i| Some(made_up(i))).collect()
}

/// A valid made-up pins document for the three made-up files.
fn pins() -> Value {
    let files: Vec<Value> = FILES
        .iter()
        .enumerate()
        .map(|(i, (role, path, _))| {
            json!({ "role": role, "path": path, "sha256": sha256_hex(&made_up(i)) })
        })
        .collect();
    json!({
        "schema": "zkd-pins-forgeries/1",
        "checked_on": "2026-12-05",
        "note": "Made-up pins for a script test; the bytes are arithmetic patterns, not an artefact.",
        "artefacts": [{
            "id": "made_up_artefact",
            "repo": REPO,
            "rev": REV,
            "demonstrated_against": DEMONSTRATED,
            "publish_verdicts_for": ["nethermind_pr38_vulnerable", "nethermind_pr38"],
            "note": "Made-up.",
            "files": files
        }]
    })
}

fn pins_text(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap()
}

/// A scratch kit root holding a copy of the committed script and made-up pins.
struct Kit {
    root: PathBuf,
}

impl Kit {
    fn new(name: &str) -> Kit {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("csk003-s7fix-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let script = root.join(SCRIPT_REL);
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        let committed = kit_root().join(SCRIPT_REL);
        assert!(committed.is_file(), "{SCRIPT_REL} must exist (AC7)");
        std::fs::copy(&committed, &script).unwrap();
        let kit = Kit { root };
        kit.write_pins(&pins_text(&pins()));
        kit
    }

    fn write_pins(&self, text: &str) {
        let p = self.root.join(PINS_REL);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Source dir, deep enough that `..` paths in R3 resolve inside the scratch root.
    fn source(&self) -> PathBuf {
        self.root.join("s/a/b/src")
    }

    /// Explicit cache root, deep for the same reason.
    fn cache(&self) -> PathBuf {
        self.root.join("c/a/b/cache")
    }

    fn default_cache(&self) -> PathBuf {
        self.root.join(".cache/zk-diff-harness/forgeries")
    }

    /// Runs the scratch copy of the script with `--source` and, if given, `--cache`, from `cwd`,
    /// with the network closed off.
    fn run(&self, cwd: &Path, cache: Option<&Path>) -> Output {
        std::fs::create_dir_all(cwd).unwrap();
        let mut c = Command::new("bash");
        c.arg(self.root.join(SCRIPT_REL))
            .arg("--source")
            .arg(self.source());
        if let Some(cache) = cache {
            c.arg("--cache").arg(cache);
        }
        c.current_dir(cwd);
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

    /// Runs with the explicit cache root, from `<scratch>/cwd`.
    fn run_cache(&self) -> Output {
        self.run(&self.root.join("cwd"), Some(&self.cache()))
    }

    fn write_source(&self, contents: &[Option<Vec<u8>>]) {
        for ((_, path, _), c) in FILES.iter().zip(contents) {
            if let Some(bytes) = c {
                write_file(&self.source().join(path), bytes);
            }
        }
    }
}

impl Drop for Kit {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
}

fn write_file(p: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, bytes).unwrap();
}

fn cached(cache: &Path, path: &str) -> PathBuf {
    cache.join(format!("{OWNER}-{REV}")).join(path)
}

fn describe(o: &Output) -> String {
    format!(
        "status {:?}\n--- stdout\n{}\n--- stderr\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// One filesystem entry, never following symlinks.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    File(String),
    Dir,
    Link(PathBuf),
}

/// Every entry under `dir` (not `dir` itself), without following symlinks.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Node> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd {
            let p = e.unwrap().path();
            let ft = std::fs::symlink_metadata(&p).unwrap().file_type();
            if ft.is_symlink() {
                out.insert(p.clone(), Node::Link(std::fs::read_link(&p).unwrap()));
            } else if ft.is_dir() {
                out.insert(p.clone(), Node::Dir);
                stack.push(p);
            } else {
                out.insert(
                    p.clone(),
                    Node::File(sha256_hex(&std::fs::read(&p).unwrap())),
                );
            }
        }
    }
    out
}

/// Entries added, removed or changed between two snapshots.
fn diff(
    before: &BTreeMap<PathBuf, Node>,
    after: &BTreeMap<PathBuf, Node>,
) -> Vec<(PathBuf, Option<Node>, Option<Node>)> {
    let mut keys: Vec<&PathBuf> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|k| before.get(*k) != after.get(*k))
        .map(|k| ((*k).clone(), before.get(k).cloned(), after.get(k).cloned()))
        .collect()
}

/// Nothing was written anywhere under the scratch root, except that the cache root and its
/// ancestors may have been created as empty directories.
fn nothing_written(
    before: &BTreeMap<PathBuf, Node>,
    after: &BTreeMap<PathBuf, Node>,
    cache: &Path,
) -> Result<(), String> {
    let bad: Vec<_> = diff(before, after)
        .into_iter()
        .filter(|(p, b, a)| !(b.is_none() && *a == Some(Node::Dir) && cache.starts_with(p)))
        .collect();
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "written or changed (path, before, after): {bad:#?}"
        ))
    }
}

/// After a successful run: the only changes are new directories and the pinned files under the
/// cache root, each pinned file is a regular file holding its pinned bytes, and nothing outside
/// the cache root (or its creation) changed.
fn only_pinned_files_added(
    before: &BTreeMap<PathBuf, Node>,
    after: &BTreeMap<PathBuf, Node>,
    cache: &Path,
) -> Result<(), String> {
    let mut errs = Vec::new();
    for (i, (_, path, _)) in FILES.iter().enumerate() {
        let p = cached(cache, path);
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_file() => {
                let got = sha256_hex(&std::fs::read(&p).unwrap());
                if got != sha256_hex(&made_up(i)) {
                    errs.push(format!(
                        "{} holds bytes that do not match the pin",
                        p.display()
                    ));
                }
            }
            Ok(m) => errs.push(format!("{} is not a regular file: {m:?}", p.display())),
            Err(e) => errs.push(format!("{} missing: {e}", p.display())),
        }
    }
    let pinned: Vec<PathBuf> = FILES.iter().map(|(_, p, _)| cached(cache, p)).collect();
    for (p, b, a) in diff(before, after) {
        let ok = match (&b, &a) {
            (None, Some(Node::Dir)) => cache.starts_with(&p) || p.starts_with(cache),
            (_, Some(Node::File(_))) => pinned.contains(&p),
            _ => false,
        };
        if !ok {
            errs.push(format!(
                "unexpected change at {}: {b:?} -> {a:?}",
                p.display()
            ));
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs.join("\n"))
    }
}

fn expect_code(o: &Output, code: i32, what: &str) -> Result<(), String> {
    if o.status.code() == Some(code) {
        Ok(())
    } else {
        Err(format!("{what}: expected exit {code}\n{}", describe(o)))
    }
}

/// Fails the test with every collected case failure, so one run shows all red cases.
fn report(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} case(s) failed:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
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
    for p in [31, 32, 33, 63, 64, 65] {
        if p < len {
            v.push(p);
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// Runs one negative case in a fresh kit: the source holds `contents`, the run must exit 1, no
/// file anywhere under the scratch root may hold `bad_sha`, and every pinned cache path must be
/// absent or hold its pinned bytes.
fn negative_source_case(
    name: &str,
    contents: &[Option<Vec<u8>>],
    bad: &[&[u8]],
    what: &str,
) -> Result<(), String> {
    let kit = Kit::new(name);
    kit.write_source(contents);
    let o = kit.run_cache();
    expect_code(&o, 1, what)?;
    check_no_unverified(&kit, bad, what)
}

fn check_no_unverified(kit: &Kit, bad: &[&[u8]], what: &str) -> Result<(), String> {
    let cache = kit.cache();
    let bad_shas: Vec<String> = bad.iter().map(|b| sha256_hex(b)).collect();
    for (p, n) in snapshot(&cache) {
        if let Node::File(sha) = n
            && bad_shas.contains(&sha)
        {
            return Err(format!("{what}: unverified bytes left at {}", p.display()));
        }
    }
    for (i, (_, path, _)) in FILES.iter().enumerate() {
        let p = cached(&cache, path);
        if std::fs::symlink_metadata(&p).is_ok() {
            let got = std::fs::read(&p)
                .map(|b| sha256_hex(&b))
                .unwrap_or_default();
            if got != sha256_hex(&made_up(i)) {
                return Err(format!(
                    "{what}: pinned cache path {} holds unverified bytes",
                    p.display()
                ));
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------ R1 -------

/// R1, AC7: matching made-up bytes exit 0 (twice: fresh cache, then filled cache), land at the
/// documented cache paths, and nothing else is written (an unpinned source file is not copied; no
/// marker, lock or temporary file is left anywhere under the scratch root).
#[test]
fn csk003_s7fix_r1_matching_made_up_bytes_exit_0() {
    let kit = Kit::new("r1-match");
    kit.write_source(&all_made_up());
    write_file(&kit.source().join("made-up/not-pinned.bin"), b"not pinned");
    let before = snapshot(&kit.root);
    for round in 1..=2 {
        let o = kit.run_cache();
        assert_eq!(o.status.code(), Some(0), "round {round}\n{}", describe(&o));
        let mut after = snapshot(&kit.root);
        // The working directory is created by the test harness itself.
        after.retain(|p, _| !p.starts_with(kit.root.join("cwd")));
        if let Err(e) = only_pinned_files_added(&before, &after, &kit.cache()) {
            panic!("round {round}: {e}");
        }
    }
}

/// R1, C18 / I7 (weak check: size only, existence only): for each file, single-bit flips (low and
/// high bit) at the ends, word boundaries and middle, plus a one-byte-short and a one-byte-long
/// copy, exit 1 and leave no unverified bytes anywhere in the cache.
#[test]
fn csk003_s7fix_r1_wrong_bytes_exit_1() {
    let mut failures = Vec::new();
    for (i, (_, path, len)) in FILES.iter().enumerate() {
        let good = made_up(i);
        let mut variants: Vec<(String, Vec<u8>)> = Vec::new();
        for at in positions(*len) {
            for mask in [0x01u8, 0x80] {
                variants.push((
                    format!("bit {mask:#04x} of byte {at}"),
                    flip(&good, at, mask),
                ));
            }
        }
        variants.push(("last byte dropped".into(), good[..len - 1].to_vec()));
        let mut longer = good.clone();
        longer.push(0);
        variants.push(("one byte appended".into(), longer));
        for (k, (label, bad)) in variants.into_iter().enumerate() {
            let mut contents = all_made_up();
            contents[i] = Some(bad.clone());
            let what = format!("{path}: {label}");
            if let Err(e) =
                negative_source_case(&format!("r1-wrong-{i}-{k}"), &contents, &[&bad], &what)
            {
                failures.push(e);
            }
        }
    }
    report(failures);
}

/// R1, C18 / I7 (weak check: "the digest is one of the pinned digests"): pinned files swapped
/// between their paths exit 1 and none lands at another file's cache path. Includes a same-size
/// swap (`public_inputs` and `vk`).
#[test]
fn csk003_s7fix_r1_swapped_files_exit_1() {
    let m: Vec<Vec<u8>> = (0..3).map(made_up).collect();
    let cases: [(&str, [usize; 3]); 3] = [
        ("public_inputs and vk swapped (same size)", [0, 2, 1]),
        ("proof and vk swapped", [2, 1, 0]),
        ("all three rotated", [1, 2, 0]),
    ];
    let mut failures = Vec::new();
    for (k, (label, order)) in cases.iter().enumerate() {
        let contents: Vec<Option<Vec<u8>>> = order.iter().map(|&j| Some(m[j].clone())).collect();
        let kit = Kit::new(&format!("r1-swap-{k}"));
        kit.write_source(&contents);
        let o = kit.run_cache();
        let r = expect_code(&o, 1, label).and_then(|()| {
            // Each pinned path is absent or holds its own bytes; a swapped file never sits at the
            // other path.
            check_no_unverified(&kit, &[], label)
        });
        if let Err(e) = r {
            failures.push(e);
        }
    }
    report(failures);
}

/// R1, C18 / I7 (stale cache trusted): a same-size tampered file already at a pinned cache path is
/// re-hashed. With the right bytes in the source it is replaced (exit 0); without them the run
/// exits 1 and the tampered file is gone.
#[test]
fn csk003_s7fix_r1_tampered_cached_file_is_rechecked() {
    let mut failures = Vec::new();
    for (i, (_, path, len)) in FILES.iter().enumerate() {
        let bad = flip(&made_up(i), len / 2, 0x01);
        for source_has_it in [true, false] {
            let kit = Kit::new(&format!("r1-stale-{i}-{source_has_it}"));
            let mut contents = all_made_up();
            if !source_has_it {
                contents[i] = None;
            }
            kit.write_source(&contents);
            write_file(&cached(&kit.cache(), path), &bad);
            let o = kit.run_cache();
            let what = format!("tampered {path} in the cache, source has it: {source_has_it}");
            let r = expect_code(&o, if source_has_it { 0 } else { 1 }, &what)
                .and_then(|()| check_no_unverified(&kit, &[&bad], &what));
            if let Err(e) = r {
                failures.push(e);
            }
        }
    }
    report(failures);
}

// ------------------------------------------------------------------------------------ R2 -------

/// R2, I5 / D2: without `--cache` the verified files land under
/// `<kit root>/.cache/zk-diff-harness/forgeries/`, where the kit root is found from the script's
/// location, not the working directory; nothing is written under the working directory.
#[test]
fn csk003_s7fix_r2_default_cache_is_under_the_kit_root() {
    let kit = Kit::new("r2-default");
    kit.write_source(&all_made_up());
    let cwd = kit.root.join("elsewhere/cwd");
    std::fs::create_dir_all(&cwd).unwrap();
    let before = snapshot(&kit.root);
    let o = kit.run(&cwd, None);
    assert_eq!(o.status.code(), Some(0), "{}", describe(&o));
    let after = snapshot(&kit.root);
    if let Err(e) = only_pinned_files_added(&before, &after, &kit.default_cache()) {
        panic!("default cache: {e}");
    }
    assert!(
        snapshot(&cwd).is_empty(),
        "files written under the working directory: {:?}",
        snapshot(&cwd)
    );
}

// ------------------------------------------------------------------------------------ R3 -------

/// Writes the made-up bytes of file 0 where a bad pinned path would resolve under the source, as
/// long as that stays inside the scratch root, so only the path rule can reject the case.
fn place_for_bad_path(kit: &Kit, p: &str) {
    let last = p.rsplit('/').next().unwrap_or("");
    if p.is_empty() || p.ends_with('/') || last == "." || last == ".." {
        return;
    }
    if let Some(rel) = p.strip_prefix('/') {
        write_file(&kit.source().join(rel), &made_up(0));
        if Path::new(p).starts_with(&kit.root) {
            write_file(Path::new(p), &made_up(0));
        }
    } else {
        write_file(&kit.source().join(p), &made_up(0));
    }
}

/// R3, C10 (strict parsing at the trust root; path traversal; duplicate-key and non-canonical
/// encoding ambiguity): each malformed made-up pins file exits 1 and writes nothing, inside or
/// outside the cache. A control run with the valid made-up pins exits 0 first, so a rejection is
/// not explained by the scaffolding.
#[test]
fn csk003_s7fix_r3_pins_parser_rejections_exit_1_and_write_nothing() {
    {
        let kit = Kit::new("r3-control");
        kit.write_source(&all_made_up());
        let o = kit.run_cache();
        assert_eq!(o.status.code(), Some(0), "control run\n{}", describe(&o));
    }

    let good = pins();
    let good_text = pins_text(&good);
    let sha0 = sha256_hex(&made_up(0));
    let wrong_sha = sha256_hex(b"not the pinned bytes");
    let edit = |f: &dyn Fn(&mut Value)| -> String {
        let mut v = good.clone();
        f(&mut v);
        pins_text(&v)
    };
    let dup = |needle: &str, replacement: &str| -> String {
        assert!(good_text.contains(needle), "test bug: {needle} not in pins");
        good_text.replacen(needle, replacement, 1)
    };

    // (label, pins text, bad path to place in the source)
    let mut cases: Vec<(String, String, Option<String>)> = Vec::new();

    // `@ROOT@` is replaced by each case's scratch root, so this absolute path points inside it.
    let abs_inside = "@ROOT@/abs/proof.bin".to_string();
    let bad_paths: Vec<String> = vec![
        "made-up/../proof.bin".into(),
        "made-up/../../../outside.bin".into(),
        "../made-up/nested/proof.bin".into(),
        "..".into(),
        "made-up/nested/..".into(),
        "/made-up/nested/proof.bin".into(),
        abs_inside,
        String::new(),
        "made-up//nested/proof.bin".into(),
        "made-up/nested/proof.bin/".into(),
        ".".into(),
        "./made-up/nested/proof.bin".into(),
        "made-up/./nested/proof.bin".into(),
        "made-up/nested/.".into(),
    ];
    for p in bad_paths {
        let pp = p.clone();
        cases.push((
            format!("path {p:?}"),
            edit(&|v| v["artefacts"][0]["files"][0]["path"] = json!(pp)),
            Some(p),
        ));
    }

    cases.push((
        "unknown top-level key".into(),
        edit(&|v| v["extra"] = json!(1)),
        None,
    ));
    cases.push((
        "unknown artefact key".into(),
        edit(&|v| v["artefacts"][0]["extra"] = json!("x")),
        None,
    ));
    cases.push((
        "unknown file key".into(),
        edit(&|v| v["artefacts"][0]["files"][0]["size"] = json!(96)),
        None,
    ));

    let schema = "\"schema\": \"zkd-pins-forgeries/1\"";
    cases.push((
        "duplicate top-level key, same value".into(),
        dup(schema, &format!("{schema},\n  {schema}")),
        None,
    ));
    let rev = format!("\"rev\": \"{REV}\"");
    cases.push((
        "duplicate artefact key, same value".into(),
        dup(&rev, &format!("{rev},\n      {rev}")),
        None,
    ));
    let path0 = format!("\"path\": \"{}\"", FILES[0].1);
    cases.push((
        "duplicate file key, same value".into(),
        dup(&path0, &format!("{path0},\n          {path0}")),
        None,
    ));
    let s0 = format!("\"sha256\": \"{sha0}\"");
    cases.push((
        "duplicate sha256, wrong then right".into(),
        dup(
            &s0,
            &format!("\"sha256\": \"{wrong_sha}\",\n          {s0}"),
        ),
        None,
    ));
    cases.push((
        "duplicate sha256, right then wrong".into(),
        dup(
            &s0,
            &format!("{s0},\n          \"sha256\": \"{wrong_sha}\""),
        ),
        None,
    ));

    let sha_variants: Vec<(&str, String)> = vec![
        ("upper-case sha256", sha0.to_uppercase()),
        ("sha256 with one upper-case digit", {
            let mut s = sha0.clone();
            let k = s
                .find(|c: char| c.is_ascii_lowercase())
                .expect("hex letter");
            s.replace_range(k..=k, &s[k..=k].to_uppercase());
            s
        }),
        ("short sha256 (63 hex)", sha0[..63].to_string()),
        ("long sha256 (65 hex)", format!("{sha0}0")),
        ("empty sha256", String::new()),
        ("sha256 with a non-hex digit", format!("g{}", &sha0[1..])),
    ];
    for (label, s) in sha_variants {
        cases.push((
            label.to_string(),
            edit(&|v| v["artefacts"][0]["files"][0]["sha256"] = json!(s)),
            None,
        ));
    }

    cases.push((
        "duplicated role (vk entry labelled proof)".into(),
        edit(&|v| v["artefacts"][0]["files"][2]["role"] = json!("proof")),
        None,
    ));
    cases.push((
        "duplicated role (fourth entry, role proof)".into(),
        edit(&|v| {
            let mut extra = v["artefacts"][0]["files"][0].clone();
            extra["path"] = json!("made-up/extra.bin");
            v["artefacts"][0]["files"]
                .as_array_mut()
                .unwrap()
                .push(extra);
        }),
        Some("made-up/extra.bin".into()),
    ));
    cases.push((
        "missing role (no vk entry)".into(),
        edit(&|v| {
            v["artefacts"][0]["files"].as_array_mut().unwrap().pop();
        }),
        None,
    ));
    cases.push((
        "unknown role".into(),
        edit(&|v| v["artefacts"][0]["files"][2]["role"] = json!("witness")),
        None,
    ));

    let mut failures = Vec::new();
    for (k, (label, text, bad_path)) in cases.iter().enumerate() {
        let kit = Kit::new(&format!("r3-{k}"));
        let root = kit.root.display().to_string();
        kit.write_pins(&text.replace("@ROOT@", &root));
        kit.write_source(&all_made_up());
        if let Some(p) = bad_path {
            place_for_bad_path(&kit, &p.replace("@ROOT@", &root));
        }
        std::fs::create_dir_all(kit.root.join("cwd")).unwrap();
        let before = snapshot(&kit.root);
        let o = kit.run_cache();
        let r = expect_code(&o, 1, label)
            .and_then(|()| nothing_written(&before, &snapshot(&kit.root), &kit.cache()))
            .map_err(|e| format!("{label}: {e}"));
        if let Err(e) = r {
            failures.push(e);
        }
    }
    report(failures);
}

// ------------------------------------------------------------------------------------ R4 -------

#[cfg(unix)]
fn symlink(target: &Path, link: &Path) {
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(target, link).unwrap();
}

/// R4, SPEC 2.4 "Cache symlinks" (link following on write): a symlinked directory component below
/// the cache root (the `<owner>-<rev>` directory, or a directory inside it; pointing at an empty
/// directory, at a directory that already holds the right bytes, or dangling) makes the run exit 1,
/// and nothing (file, temporary file, directory) is written through the link. The source holds
/// the right bytes, so only the symlink rule can reject.
#[cfg(unix)]
#[test]
fn csk003_s7fix_r4_symlinked_directory_below_cache_root_exit_1() {
    let artefact_dir = format!("{OWNER}-{REV}");
    // (label, component below the cache root to replace by a link, target kind)
    let cases: [(&str, String, &str); 5] = [
        (
            "<owner>-<rev> links to an empty directory",
            artefact_dir.clone(),
            "empty",
        ),
        (
            "<owner>-<rev> links to a directory holding the right bytes",
            artefact_dir.clone(),
            "filled",
        ),
        (
            "<owner>-<rev> is a dangling link",
            artefact_dir.clone(),
            "dangling",
        ),
        (
            "<owner>-<rev>/made-up links to an empty directory",
            format!("{artefact_dir}/made-up"),
            "empty",
        ),
        (
            "<owner>-<rev>/made-up/nested links to an empty directory",
            format!("{artefact_dir}/made-up/nested"),
            "empty",
        ),
    ];
    let mut failures = Vec::new();
    for (k, (label, component, kind)) in cases.iter().enumerate() {
        let kit = Kit::new(&format!("r4-dir-{k}"));
        kit.write_source(&all_made_up());
        let outside = kit.root.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        let target = match *kind {
            "dangling" => outside.join("nowhere/deeper"),
            _ => outside.join("target"),
        };
        if *kind != "dangling" {
            std::fs::create_dir_all(&target).unwrap();
        }
        if *kind == "filled" {
            for (i, (_, path, _)) in FILES.iter().enumerate() {
                write_file(&target.join(path), &made_up(i));
            }
        }
        symlink(&target, &kit.cache().join(component));
        let before = snapshot(&outside);
        let o = kit.run_cache();
        let r = expect_code(&o, 1, label).and_then(|()| {
            let d = diff(&before, &snapshot(&outside));
            if d.is_empty() {
                Ok(())
            } else {
                Err(format!("{label}: written through the link: {d:#?}"))
            }
        });
        if let Err(e) = r {
            failures.push(e);
        }
    }
    report(failures);
}

/// R4, SPEC 2.4: the cache root itself may be a symlink or be reached through one (given with
/// `--cache`, or the default `.cache` reached through a symlinked `.cache`). The run exits 0 and
/// the verified files land in the real directory.
#[cfg(unix)]
#[test]
fn csk003_s7fix_r4_cache_root_through_a_symlink_is_allowed() {
    let mut failures = Vec::new();
    for k in 0..3 {
        let kit = Kit::new(&format!("r4-root-{k}"));
        kit.write_source(&all_made_up());
        let (label, arg, real): (&str, Option<PathBuf>, PathBuf) = match k {
            0 => {
                let real = kit.root.join("real-cache");
                std::fs::create_dir_all(&real).unwrap();
                symlink(&real, &kit.root.join("cache-link"));
                (
                    "--cache is a symlink",
                    Some(kit.root.join("cache-link")),
                    real,
                )
            }
            1 => {
                let real_parent = kit.root.join("real-parent");
                std::fs::create_dir_all(&real_parent).unwrap();
                symlink(&real_parent, &kit.root.join("link-parent"));
                (
                    "--cache is reached through a symlinked parent",
                    Some(kit.root.join("link-parent/cache")),
                    real_parent.join("cache"),
                )
            }
            _ => {
                let real = kit.root.join("real-dot-cache");
                std::fs::create_dir_all(&real).unwrap();
                symlink(&real, &kit.root.join(".cache"));
                (
                    "default cache reached through a symlinked .cache",
                    None,
                    real.join("zk-diff-harness/forgeries"),
                )
            }
        };
        let o = kit.run(&kit.root.join("cwd"), arg.as_deref());
        let r = expect_code(&o, 0, label).and_then(|()| {
            for (i, (_, path, _)) in FILES.iter().enumerate() {
                let p = cached(&real, path);
                let ok = std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_file())
                    && sha256_hex(&std::fs::read(&p).unwrap()) == sha256_hex(&made_up(i));
                if !ok {
                    return Err(format!("{label}: {} missing or wrong", p.display()));
                }
            }
            Ok(())
        });
        if let Err(e) = r {
            failures.push(e);
        }
    }
    report(failures);
}

// ------------------------------------------------------------------------------------ R5 -------

/// R5, SPEC 2.4 "Cache symlinks" (link following on read; stale cache trusted): a symlink at a
/// pinned cache path (to a file with the right bytes, to a file with wrong bytes, to a directory,
/// or dangling) is not accepted as cached. With the right bytes in the source the run exits 0, the
/// path then holds a regular file with the pinned bytes, and the link's target is untouched (not
/// written, not removed, nothing created inside it).
#[cfg(unix)]
#[test]
fn csk003_s7fix_r5_symlink_at_pinned_path_is_replaced_by_a_verified_file() {
    let kinds = ["right bytes", "wrong bytes", "directory", "dangling"];
    let mut failures = Vec::new();
    for (i, (_, path, _)) in FILES.iter().enumerate() {
        for (k, kind) in kinds.iter().enumerate() {
            let kit = Kit::new(&format!("r5-replace-{i}-{k}"));
            kit.write_source(&all_made_up());
            let outside = kit.root.join("outside");
            std::fs::create_dir_all(&outside).unwrap();
            let target = outside.join("target");
            match *kind {
                "right bytes" => write_file(&target, &made_up(i)),
                "wrong bytes" => write_file(&target, &flip(&made_up(i), 0, 0x01)),
                "directory" => std::fs::create_dir_all(&target).unwrap(),
                _ => {}
            }
            let link = cached(&kit.cache(), path);
            symlink(&target, &link);
            let before = snapshot(&outside);
            let o = kit.run_cache();
            let what = format!("{path} is a symlink to {kind}");
            let r = expect_code(&o, 0, &what).and_then(|()| {
                let m = std::fs::symlink_metadata(&link).map_err(|e| format!("{what}: {e}"))?;
                if !m.file_type().is_file() {
                    return Err(format!(
                        "{what}: cache path is still not a regular file: {m:?}"
                    ));
                }
                if sha256_hex(&std::fs::read(&link).unwrap()) != sha256_hex(&made_up(i)) {
                    return Err(format!("{what}: cache path does not hold the pinned bytes"));
                }
                let d = diff(&before, &snapshot(&outside));
                if !d.is_empty() {
                    return Err(format!("{what}: link target changed: {d:#?}"));
                }
                Ok(())
            });
            if let Err(e) = r {
                failures.push(e);
            }
        }
    }
    report(failures);
}

/// R5, SPEC 2.4 (stale cache trusted through a link): a symlink at a pinned cache path pointing at
/// a file with the right bytes, with nothing in the source to fetch, is not accepted as cached:
/// the run exits 1, the link is removed, and its target is untouched.
#[cfg(unix)]
#[test]
fn csk003_s7fix_r5_symlink_at_pinned_path_is_not_accepted_as_cached() {
    let mut failures = Vec::new();
    for (i, (_, path, _)) in FILES.iter().enumerate() {
        let kit = Kit::new(&format!("r5-notcached-{i}"));
        let mut contents = all_made_up();
        contents[i] = None;
        kit.write_source(&contents);
        let outside = kit.root.join("outside");
        let target = outside.join("target");
        write_file(&target, &made_up(i));
        let link = cached(&kit.cache(), path);
        symlink(&target, &link);
        let before = snapshot(&outside);
        let o = kit.run_cache();
        let what = format!("{path} is a symlink to the right bytes, source lacks it");
        let r = expect_code(&o, 1, &what).and_then(|()| {
            if std::fs::symlink_metadata(&link).is_ok() {
                return Err(format!(
                    "{what}: the link (or a file) is still at the cache path"
                ));
            }
            let d = diff(&before, &snapshot(&outside));
            if !d.is_empty() {
                return Err(format!("{what}: link target changed: {d:#?}"));
            }
            Ok(())
        });
        if let Err(e) = r {
            failures.push(e);
        }
    }
    report(failures);
}
