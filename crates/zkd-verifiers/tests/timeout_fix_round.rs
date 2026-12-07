// SPDX-License-Identifier: Apache-2.0
//! CSK-005 fix round: a huge request timeout saturates instead of panicking (R3), and stdout is
//! never parsed on the timeout path, also through `info()` (R6). Sources: `work/CSK-005/CONTRACT.md`
//! "Fix round (2026-12-07)" (A6); SPEC 3.2 "Host limits" ("Deadline", "Complete exchange", "On the
//! deadline"); `work/CSK-005/REVIEW.md` R3 and R6. R1 is reviewed, not tested (user decision, A6).
//!
//! Bug classes guarded (ENGINEERING section 6 has no row for process supervision; the contract
//! names these):
//! - **C6**: a check with no test that fails when the check is removed (R6: the stdout blanking on
//!   the timeout path was observable only through `info()`, which no test called).
//! - **C12** (in part): `verify` must never panic (R3: `Instant + Duration` overflow).
//! - **"descendant holds the adapter's output pipes past the timeout"** (`work/CSK-005/ROOT-CAUSE.md`):
//!   the R6 fakes keep stdout open through a forked `sleep` after printing a well-formed reply.
//!
//! Every fake adapter is a `/bin/sh -c` script that first `cd`s into a per-test scratch directory
//! under `CARGO_TARGET_TMPDIR`; the drop guard kills every process whose working directory is that
//! directory (identity-checked by start time from `/proc/<pid>/stat`), so nothing a test starts
//! outlives it, even when an assertion fails. Hangs are `sleep 30; true` (or a background
//! `sleep 30 &`), so `sleep` is a forked grandchild under bash as well as dash [I]. Linux only (`/proc`).
//! Helpers are copied from the locked `process_group_timeout.rs`, not shared with it.
//!
//! No test sleeps longer than 3 s on success. Each call runs on its own thread: a panic inside
//! the host becomes a test failure that names the panic message, and a call that does not return
//! is abandoned after [`CALL_CAP`] (beyond the fakes' 30 s lifetime, so a red run shows the real
//! elapsed time). No network, no ptrace.

use sik_zkd_core::adapter::{
    AdapterInfo, AdapterResponse, PROTOCOL, VerifyRequest, VerifyResponse,
};
use sik_zkd_core::flavour::ProofFlavour;
use sik_zkd_core::verifier::{RejectKind, Verdict, VerifierId};
use sik_zkd_verifiers::{ProcessAdapter, VerifierUnderTest};
use std::any::Any;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// R6: request timeout (CONTRACT fix round R6: 300 ms).
const TIMEOUT: Duration = Duration::from_millis(300);
/// The contract bound on a request returning (ZKD-009, AC2-AC7, R3, R6).
const BOUND: Duration = Duration::from_secs(3);
/// Hard cap on waiting for a call in a failing run; beyond the 30 s fakes so red shows ~30 s.
const CALL_CAP: Duration = Duration::from_secs(40);
/// Absolute path, no PATH lookup (cleanup only).
const KILL: &str = "/usr/bin/kill";

// ---------------------------------------------------------------------------------------------
// /proc helpers (copied from process_group_timeout.rs)
// ---------------------------------------------------------------------------------------------

/// The fields of `/proc/<pid>/stat` these tests use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stat {
    pid: u32,
    state: char,
    /// Field 22, clock ticks since boot; unchanged by `exec`, so it identifies the process.
    starttime: u64,
}

fn parse_stat(text: &str) -> Option<Stat> {
    let pid = text.split_whitespace().next()?.parse().ok()?;
    // `comm` (field 2) is in parentheses and may contain spaces: split after the last ')'.
    let rest = text.get(text.rfind(')')? + 1..)?;
    let f: Vec<&str> = rest.split_whitespace().collect();
    // f[0] is field 3 (state), so field n is f[n - 3].
    Some(Stat {
        pid,
        state: f.first()?.chars().next()?,
        starttime: f.get(19)?.parse().ok()?,
    })
}

fn read_stat_of(pid: u32) -> Option<Stat> {
    parse_stat(&fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
}

/// Still running: same pid, same start time (not a reused pid), and not a zombie.
fn running(rec: &Stat) -> bool {
    match read_stat_of(rec.pid) {
        Some(now) => now.starttime == rec.starttime && !matches!(now.state, 'Z' | 'X'),
        None => false,
    }
}

/// SIGKILL one process, only if it is still the recorded one.
fn kill_if_same(rec: &Stat) {
    if running(rec) {
        let _ = Command::new(KILL)
            .args(["-KILL", "--", &rec.pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

// ---------------------------------------------------------------------------------------------
// Scratch directory and cleanup guard (copied from process_group_timeout.rs)
// ---------------------------------------------------------------------------------------------

/// Per-test scratch directory. On drop, kills every process whose cwd is this directory (the
/// scripts `cd` here first, so every process a test starts inherits it), then removes it.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let raw = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("csk005fr-{test}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&raw).expect("create scratch dir");
        // /proc/<pid>/cwd shows the canonical path; the script must cd to the same string.
        let dir = fs::canonicalize(&raw).expect("canonicalize scratch dir");
        let s = dir.to_str().expect("utf-8 scratch path");
        assert!(
            !s.contains('\''),
            "scratch path must not contain a single quote: {s}"
        );
        Self { dir }
    }

    /// Prefix every script with this so all its processes are findable by cwd.
    fn cd(&self) -> String {
        format!("cd '{}' || exit 97\n", self.dir.display())
    }

    /// Processes (other than this test binary) whose cwd is the scratch directory.
    fn processes(&self) -> Vec<Stat> {
        let me = std::process::id();
        let Ok(entries) = fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|&pid| pid != me)
            .filter(|&pid| {
                fs::read_link(format!("/proc/{pid}/cwd")).is_ok_and(|cwd| cwd == self.dir)
            })
            .filter_map(read_stat_of)
            .collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            let left: Vec<Stat> = self.processes().into_iter().filter(running).collect();
            if left.is_empty() || Instant::now() >= until {
                break;
            }
            for p in &left {
                // Re-checked by start time inside, and the cwd match makes a stranger unlikely.
                kill_if_same(p);
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

// ---------------------------------------------------------------------------------------------
// Running a call on its own thread
// ---------------------------------------------------------------------------------------------

/// How a call ended, seen from the test thread.
enum Outcome<T> {
    /// Returned a value after the given wall time.
    Returned(T, Duration),
    /// Panicked inside the host; the panic message.
    Panicked(String),
    /// Still running after [`CALL_CAP`].
    NoReturn,
}

fn panic_message(p: &(dyn Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

/// Runs `call` on a new thread (the adapter is built there too, so a panic in `with_timeout`
/// is caught as well), timing it from the thread's start.
fn run_on_thread<T: Send + 'static>(call: impl FnOnce() -> T + Send + 'static) -> Outcome<T> {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let t = Instant::now();
        let v = call();
        let _ = tx.send((v, t.elapsed()));
    });
    match rx.recv_timeout(CALL_CAP) {
        Ok((v, elapsed)) => Outcome::Returned(v, elapsed),
        Err(RecvTimeoutError::Disconnected) => match handle.join() {
            Err(p) => Outcome::Panicked(panic_message(p.as_ref())),
            Ok(()) => Outcome::Panicked("call thread ended without a result".to_string()),
        },
        Err(RecvTimeoutError::Timeout) => Outcome::NoReturn,
    }
}

fn sh_adapter(script: String, timeout: Duration) -> ProcessAdapter {
    ProcessAdapter::new(VerifierId::PerchZk, "/bin/sh")
        .with_args(["-c".to_string(), script])
        .with_timeout(timeout)
}

/// A shell single-quoted argument; the protocol JSON used here never contains a single quote.
fn quoted(json: &str) -> String {
    assert!(
        !json.contains('\''),
        "precondition: reply contains a single quote: {json}"
    );
    format!("'{json}'")
}

// ---------------------------------------------------------------------------------------------
// R3: a huge timeout saturates (SPEC 3.2 "Deadline")
// ---------------------------------------------------------------------------------------------

fn small_request() -> VerifyRequest {
    VerifyRequest {
        vk_hex: "00".into(),
        proof_hex: "00".into(),
        public_inputs_hex: String::new(),
        require_flavour: None,
    }
}

/// A distinctive well-formed reply (a `reject` with a kind, a detail and a metered cost), so a
/// pass-through cannot be confused with a default or host-made response.
fn r3_reply() -> VerifyResponse {
    VerifyResponse {
        verdict: Verdict::Reject,
        reject_kind: Some(RejectKind::SumcheckFailed),
        detail: "r3 pass-through".to_string(),
        cpu_instructions: Some(7),
        memory_bytes: Some(11),
    }
}

/// Runs `verify` with `timeout` against a fake that reads its request, prints [`r3_reply`] and
/// exits. Returns every failed condition (empty when the reply is passed through, with no panic,
/// in under [`BOUND`]).
fn r3_check(test: &str, timeout: Duration) -> Vec<String> {
    let scratch = Scratch::new(test);
    let reply = r3_reply();
    let line =
        serde_json::to_string(&AdapterResponse::Verify(reply.clone())).expect("serialise reply");
    let script = format!(
        "{}cat >/dev/null\nprintf '%s\\n' {}\n",
        scratch.cd(),
        quoted(&line)
    );
    let outcome = run_on_thread(move || sh_adapter(script, timeout).verify(&small_request()));
    let mut f = Vec::new();
    match outcome {
        Outcome::Returned(resp, elapsed) => {
            if resp != reply {
                f.push(format!(
                    "timeout {timeout:?}: reply not passed through: got {resp:?}, expected {reply:?}"
                ));
            }
            if elapsed >= BOUND {
                f.push(format!(
                    "timeout {timeout:?}: verify returned after {elapsed:.2?}, bound {BOUND:?}"
                ));
            }
        }
        Outcome::Panicked(msg) => f.push(format!(
            "timeout {timeout:?}: verify panicked instead of saturating the deadline: {msg:?}"
        )),
        Outcome::NoReturn => f.push(format!(
            "timeout {timeout:?}: verify did not return within {CALL_CAP:?} (bound {BOUND:?})"
        )),
    }
    drop(scratch);
    f
}

fn finish(test: &str, failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{test} failed:\n  - {}",
        failures.join("\n  - ")
    );
}

/// R3, `Duration::MAX` (the largest value `with_timeout` accepts).
///
/// Bug class: C12 in part (`verify` must never panic; here `Instant + Duration` overflow) and C6
/// (the saturating deadline has a test that fails without it).
#[test]
fn r3_duration_max_timeout_passes_reply_through_without_panic() {
    let f = r3_check("r3max", Duration::MAX);
    finish("r3_duration_max", f);
}

/// R3, `Duration::from_secs(u64::MAX)` (what `zkd run --timeout 18446744073709551615` asks for).
///
/// Bug class: C12 in part (`verify` must never panic; `Instant + Duration` overflow) and C6.
#[test]
fn r3_u64_max_seconds_timeout_passes_reply_through_without_panic() {
    let f = r3_check("r3u64", Duration::from_secs(u64::MAX));
    finish("r3_u64_max_seconds", f);
}

/// R3 boundary neighbours of the overflow (C11 habit: max, max - 1 and the signed-seconds limb
/// boundary, since `Instant` holds signed seconds on Linux [I]). Each must saturate, not panic.
///
/// Bug class: C12 in part (never panic) and C6.
#[test]
fn r3_overflow_boundary_timeouts_pass_reply_through_without_panic() {
    let i64_max_secs = u64::try_from(i64::MAX).expect("i64::MAX fits u64");
    let cases = [
        Duration::MAX - Duration::from_nanos(1),
        Duration::from_secs(u64::MAX - 1),
        Duration::from_secs(i64_max_secs + 1),
        Duration::from_secs(i64_max_secs),
        Duration::from_secs(i64_max_secs - 1),
    ];
    let mut f = Vec::new();
    for (i, t) in cases.into_iter().enumerate() {
        f.extend(r3_check(&format!("r3edge{i}"), t));
    }
    finish("r3_overflow_boundary", f);
}

// ---------------------------------------------------------------------------------------------
// R6: stdout is never parsed on the timeout path, also through `info()` (SPEC 3.2)
// ---------------------------------------------------------------------------------------------

/// A well-formed `info` reply for the adapter id used by [`sh_adapter`], serialised from the
/// protocol types (not hand-written).
fn info_reply() -> AdapterInfo {
    AdapterInfo {
        protocol: PROTOCOL.to_string(),
        verifier: VerifierId::PerchZk,
        verifier_rev: "0123456789abcdef0123456789abcdef01234567".to_string(),
        soroban_sdk_major: 26,
        flavours: vec![ProofFlavour::UltraKeccak, ProofFlavour::UltraKeccakZk],
        probe_wasm_sha256: None,
    }
}

fn info_line() -> String {
    serde_json::to_string(&AdapterResponse::Info(info_reply())).expect("serialise info reply")
}

/// Runs `info()` with the 300 ms timeout; errors are rendered as text so they cross threads.
fn timed_info(script: String) -> Outcome<Result<AdapterInfo, String>> {
    run_on_thread(move || {
        sh_adapter(script, TIMEOUT)
            .info()
            .map_err(|e| e.to_string())
    })
}

/// Fails unless `info()` returned `Err` in under [`BOUND`].
fn expect_err_within_bound(
    test: &str,
    outcome: Outcome<Result<AdapterInfo, String>>,
) -> Vec<String> {
    let mut f = Vec::new();
    match outcome {
        Outcome::Returned(Ok(info), elapsed) => f.push(format!(
            "{test}: info() returned Ok({info:?}) after {elapsed:.2?}: stdout was parsed on the \
             timeout path"
        )),
        Outcome::Returned(Err(_), elapsed) if elapsed >= BOUND => f.push(format!(
            "{test}: info() returned Err after {elapsed:.2?}, bound {BOUND:?}"
        )),
        Outcome::Returned(Err(_), _) => {}
        Outcome::Panicked(msg) => f.push(format!("{test}: info() panicked: {msg:?}")),
        Outcome::NoReturn => f.push(format!(
            "{test}: info() did not return within {CALL_CAP:?} (bound {BOUND:?})"
        )),
    }
    f
}

/// Control for the R6 tests: the same reply line, from a fake that exits at once, is accepted.
/// Shows the R6 fakes fail only because of the timeout, not because the reply is malformed.
#[test]
fn r6_control_same_info_reply_without_hang_is_ok() {
    let scratch = Scratch::new("r6ctl");
    let script = format!(
        "{}cat >/dev/null\nprintf '%s\\n' {}\n",
        scratch.cd(),
        quoted(&info_line())
    );
    let outcome = timed_info(script);
    let mut f = Vec::new();
    match outcome {
        Outcome::Returned(Ok(info), elapsed) => {
            if info != info_reply() {
                f.push(format!(
                    "info differs: got {info:?}, expected {:?}",
                    info_reply()
                ));
            }
            if elapsed >= BOUND {
                f.push(format!(
                    "info() returned after {elapsed:.2?}, bound {BOUND:?}"
                ));
            }
        }
        Outcome::Returned(Err(e), _) => f.push(format!("well-formed info reply rejected: {e}")),
        Outcome::Panicked(msg) => f.push(format!("info() panicked: {msg:?}")),
        Outcome::NoReturn => f.push(format!("info() did not return within {CALL_CAP:?}")),
    }
    drop(scratch);
    finish("r6_control", f);
}

/// R6 (as the contract states it). The adapter reads its request, prints a well-formed `info`
/// reply and then hangs with stdout open (`sleep 30; true`: a forked `sleep` under bash and dash [I]).
/// With a 300 ms timeout `info()` must return `Err`, never `Ok`, in under 3 s.
///
/// Bug class: C6 (the stdout blanking on the timeout path had no test that fails without it) and
/// "descendant holds the adapter's output pipes past the timeout".
#[test]
fn r6_info_reply_then_hang_is_err_never_ok() {
    let scratch = Scratch::new("r6hang");
    let script = format!(
        "{}cat >/dev/null\nprintf '%s\\n' {}\nsleep 30; true\n",
        scratch.cd(),
        quoted(&info_line())
    );
    let f = expect_err_within_bound("r6_hang", timed_info(script));
    drop(scratch);
    finish("r6_info_reply_then_hang", f);
}

/// R6, held-pipe variant (SPEC 3.2 "Complete exchange" and "On the deadline": also when the
/// adapter already exited with a well-formed reply but a descendant kept stdout open). The adapter
/// starts a background `sleep 30` that inherits stdout, prints the reply and exits 0.
///
/// Bug class: C6 (no parse on the timeout path) and "descendant holds the adapter's output pipes
/// past the timeout".
#[test]
fn r6_info_reply_then_exit_with_held_stdout_is_err_never_ok() {
    let scratch = Scratch::new("r6held");
    let script = format!(
        "{}cat >/dev/null\nsleep 30 &\nprintf '%s\\n' {}\nexit 0\n",
        scratch.cd(),
        quoted(&info_line())
    );
    let f = expect_err_within_bound("r6_held", timed_info(script));
    drop(scratch);
    finish("r6_info_reply_then_exit_with_held_stdout", f);
}
