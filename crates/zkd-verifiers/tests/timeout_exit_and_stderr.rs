// SPDX-License-Identifier: Apache-2.0
//! CSK-005 final spec review (A10): the request deadline covers the adapter's exit and the
//! stderr end-of-file, not only stdout (`work/CSK-005/CONTRACT.md` AC13, AC14; SPEC 3.2
//! "Host limits": "Complete exchange" and "On the deadline").
//!
//! Bug classes guarded:
//! - **C6**: a check with no test that fails when the check is removed. AC13 guards the deadline
//!   check in the exit poll (mutant X1); AC14 guards stderr in the end-of-file rule (mutant X2).
//! - **C12 (in part)**: `verify` must never hang without bound.
//!
//! Same conventions as the locked `process_group_timeout.rs` (helpers copied, not shared): every
//! fake adapter is a `/bin/sh -c` script that first `cd`s into a per-test scratch directory under
//! `CARGO_TARGET_TMPDIR`; the drop guard kills every process whose working directory is that
//! directory, so nothing a test starts outlives it, even when an assertion fails. Pids are
//! identity-checked by the start time from `/proc/<pid>/stat`, so a reused pid can neither pass a
//! "gone" check nor be killed by cleanup. The hang is `sleep 30; true`, so `sleep` is a forked
//! grandchild under bash and dash [I] alike. Linux only (`/proc`).
//!
//! No test sleeps longer than 3 s on success. On failure a test waits for `verify` at most
//! [`VERIFY_CAP`] (longer than the fakes' 30 s lifetime, so a mutant run shows the real elapsed
//! time) and then fails.

use sik_zkd_core::adapter::{AdapterResponse, VerifyRequest, VerifyResponse};
use sik_zkd_core::verifier::{Verdict, VerifierId};
use sik_zkd_verifiers::{ProcessAdapter, VerifierUnderTest};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Request timeout used by every test (CONTRACT AC13, AC14: 300 ms).
const TIMEOUT: Duration = Duration::from_millis(300);
/// The contract bound on `verify` returning (AC13, AC14: under 3 s).
const BOUND: Duration = Duration::from_secs(3);
/// How long a killed process may take to disappear (or become a zombie), as in AC3.
const GONE_POLL: Duration = Duration::from_secs(1);
/// Hard cap on waiting for `verify` in a failing run; beyond the 30 s fakes so a mutant shows ~30 s.
const VERIFY_CAP: Duration = Duration::from_secs(40);
/// Absolute path, no PATH lookup (cleanup only).
const KILL: &str = "/usr/bin/kill";

// ---------------------------------------------------------------------------------------------
// /proc helpers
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

/// A stat line the fake adapter recorded about itself or a descendant.
fn recorded(dir: &Path, name: &str) -> Result<Stat, String> {
    let p = dir.join(name);
    let text = fs::read_to_string(&p)
        .map_err(|e| format!("fake adapter did not record {}: {e}", p.display()))?;
    parse_stat(&text).ok_or_else(|| format!("unparseable stat in {}: {text:?}", p.display()))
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
// Scratch directory and cleanup guard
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
            .join(format!("csk005-{test}-{}-{nanos}", std::process::id()));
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

    /// Poll until no process started in this directory is running, at most `limit`. Returns the
    /// ones still running.
    fn wait_none_running(&self, limit: Duration) -> Vec<Stat> {
        let until = Instant::now() + limit;
        loop {
            let left: Vec<Stat> = self.processes().into_iter().filter(running).collect();
            if left.is_empty() || Instant::now() >= until {
                return left;
            }
            thread::sleep(Duration::from_millis(20));
        }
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
// Running the adapter
// ---------------------------------------------------------------------------------------------

fn small_request() -> VerifyRequest {
    VerifyRequest {
        vk_hex: "00".into(),
        proof_hex: "00".into(),
        public_inputs_hex: String::new(),
        require_flavour: None,
    }
}

/// A well-formed `accept` reply line, serialised from the protocol types (not hand-written),
/// exactly as `accept_reply()` in the locked `process_group_timeout.rs`.
fn accept_reply() -> String {
    serde_json::to_string(&AdapterResponse::Verify(VerifyResponse::accept()))
        .expect("serialise reply")
}

fn sh_adapter(script: String) -> ProcessAdapter {
    ProcessAdapter::new(VerifierId::PerchZk, "/bin/sh")
        .with_args(["-c".to_string(), script])
        .with_timeout(TIMEOUT)
}

/// Run `verify` on a thread; `None` if it has not returned after [`VERIFY_CAP`].
fn timed_verify(adapter: ProcessAdapter, req: VerifyRequest) -> Option<(VerifyResponse, Duration)> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let t = Instant::now();
        let resp = adapter.verify(&req);
        let _ = tx.send((resp, t.elapsed()));
    });
    rx.recv_timeout(VERIFY_CAP).ok()
}

fn verify_or_fail(
    test: &str,
    adapter: ProcessAdapter,
    req: VerifyRequest,
) -> (VerifyResponse, Duration) {
    match timed_verify(adapter, req) {
        Some(r) => r,
        None => panic!("{test}: verify did not return within {VERIFY_CAP:?} (bound {BOUND:?})"),
    }
}

/// Collects every failed condition so one red run shows all the reasons, then panics once.
#[derive(Default)]
struct Failures(Vec<String>);

impl Failures {
    fn check(&mut self, ok: bool, msg: impl FnOnce() -> String) {
        if !ok {
            self.0.push(msg());
        }
    }

    fn crash_within_bound(&mut self, resp: &VerifyResponse, elapsed: Duration) {
        self.check(resp.verdict == Verdict::Crash, || {
            format!(
                "verdict {:?}, expected Crash (detail {:?})",
                resp.verdict, resp.detail
            )
        });
        self.check(elapsed < BOUND, || {
            format!("verify returned after {elapsed:.2?}, bound {BOUND:?}")
        });
    }

    fn finish(self, test: &str) {
        assert!(
            self.0.is_empty(),
            "{test} failed:\n  - {}",
            self.0.join("\n  - ")
        );
    }
}

// ---------------------------------------------------------------------------------------------
// AC13, AC14
// ---------------------------------------------------------------------------------------------

/// AC13 (exit deadline, X1). The adapter records its own stat line, reads its request, closes
/// both output pipes (`exec >/dev/null 2>&1`) and then hangs in `sleep 30; true`. Both pipes reach
/// end-of-file at once, so only the deadline on the adapter's exit can end the request: verdict
/// `crash`, `detail` starting "timeout after", `verify` back in under 3 s (SPEC 3.2 "Complete
/// exchange", "On the deadline"). Afterwards the recorded adapter, and every other process the
/// script started (found by its working directory), must be gone or a zombie within 1 s, with
/// identity checked by start time as in AC3. Fails against mutant X1 (the `left.is_zero()` break
/// in the exit poll removed): `verify` then waits for the adapter to exit by itself (~30 s).
///
/// Bug class: C6 (the deadline check in the exit poll has a test that fails without it) and C12 in
/// part (`verify` must never hang without bound, here on an adapter that holds no pipe).
#[test]
fn ac13_adapter_closes_both_pipes_then_hangs_is_crash_timeout_under_3s() {
    let scratch = Scratch::new("ac13");
    let script = format!(
        "{}cat /proc/$$/stat > adapter.stat\n\
         cat >/dev/null\n\
         exec >/dev/null 2>&1\n\
         sleep 30; true\n",
        scratch.cd()
    );
    let (resp, elapsed) = verify_or_fail("ac13", sh_adapter(script), small_request());

    let mut f = Failures::default();
    f.crash_within_bound(&resp, elapsed);
    f.check(resp.detail.starts_with("timeout after"), || {
        format!(
            "detail does not start with \"timeout after\": {:?}",
            resp.detail
        )
    });
    match recorded(&scratch.dir, "adapter.stat") {
        Ok(adapter) => {
            let left = scratch.wait_none_running(GONE_POLL);
            f.check(left.is_empty(), || {
                format!(
                    "still running {GONE_POLL:?} after verify returned: {}",
                    left.iter()
                        .map(|s| {
                            let who = if s.pid == adapter.pid && s.starttime == adapter.starttime {
                                "adapter"
                            } else {
                                "descendant"
                            };
                            format!("{who} (pid {}, starttime {})", s.pid, s.starttime)
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            });
            f.check(!running(&adapter), || {
                format!(
                    "adapter (pid {}, starttime {}) still running {GONE_POLL:?} after verify returned",
                    adapter.pid, adapter.starttime
                )
            });
        }
        Err(e) => f.0.push(format!("setup: {e}")),
    }
    drop(scratch);
    f.finish("ac13");
}

/// AC14 (stderr end-of-file, X2). The adapter reads its request, starts `sleep 30 >/dev/null &`
/// (so the descendant holds the adapter's stderr only, not stdout), prints a well-formed `accept`
/// reply on stdout and exits 0. Stdout reaches end-of-file and the adapter exits before the
/// deadline, but stderr does not, so the exchange is not complete: verdict `crash` (never
/// `accept`), `detail` containing "timeout", `verify` back in under 3 s (SPEC 3.2 "Complete
/// exchange": both stdout and stderr; "On the deadline"). Fails against mutant X2 (`both_eof`
/// returns `stdout_eof` only): the reply is then classified as `accept`. The drop guard leaves no
/// stray; the Verifier's `ps` check confirms it.
///
/// Bug class: C6 (stderr in the end-of-file rule has a test that fails without it) and C12 in part
/// (`verify` must never hang without bound); the hold is the ticket's class "descendant holds the
/// adapter's output pipes past the timeout", on stderr alone.
#[test]
fn ac14_reply_then_stderr_held_by_descendant_is_crash_timeout_never_accept() {
    let scratch = Scratch::new("ac14");
    let script = format!(
        "{}cat >/dev/null\n\
         sleep 30 >/dev/null &\n\
         cat /proc/$!/stat > grandchild.stat\n\
         printf '%s\\n' '{}'\n\
         exit 0\n",
        scratch.cd(),
        accept_reply()
    );
    let (resp, elapsed) = verify_or_fail("ac14", sh_adapter(script), small_request());

    let mut f = Failures::default();
    f.check(resp.verdict != Verdict::Accept, || {
        format!(
            "verdict Accept: a reply was classified although a descendant held stderr past the \
             deadline (detail {:?})",
            resp.detail
        )
    });
    f.crash_within_bound(&resp, elapsed);
    f.check(resp.detail.contains("timeout"), || {
        format!("detail does not contain \"timeout\": {:?}", resp.detail)
    });
    if let Err(e) = recorded(&scratch.dir, "grandchild.stat") {
        f.0.push(format!("setup: {e}"));
    }
    drop(scratch);
    f.finish("ac14");
}
