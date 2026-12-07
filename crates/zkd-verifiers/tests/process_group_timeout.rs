// SPDX-License-Identifier: Apache-2.0
//! CSK-005: the adapter timeout stops the whole process group and `verify` returns within
//! the SPEC 3.2 "Bounded return" bound, whichever shell `/bin/sh` is (bash tested locally;
//! dash [I] until CI, AC9) (`work/CSK-005/CONTRACT.md` AC2-AC7; SPEC 3.2
//! "Host limits"; SPEC 10 I9).
//!
//! Bug classes guarded (ENGINEERING section 6 has no row for process supervision; the contract
//! names these):
//! - **C6**: a check with no test that fails when the check is removed. The original miss: the
//!   ZKD-009 timeout test passed on Fedora only because bash execs a lone `sleep` [I].
//! - **"descendant holds the adapter's output pipes past the timeout"** (`work/CSK-005/ROOT-CAUSE.md`).
//!
//! Every fake adapter is a `/bin/sh -c` script whose hang is `sleep 30; true` (or a background
//! `sleep 30 &`), so `sleep` is a forked grandchild under bash as well as dash [I]: only a final simple
//! command may be exec'd. Scripts first `cd` into a per-test scratch directory under
//! `CARGO_TARGET_TMPDIR`; the drop guard kills every process whose working directory is that
//! directory, so nothing a test starts outlives it, even when an assertion fails. Pids are
//! identity-checked by the start time recorded from `/proc/<pid>/stat` when the script wrote them,
//! so a reused pid can neither pass a "gone" check nor be killed by cleanup. Linux only (`/proc`).
//!
//! No test sleeps longer than 3 s on success. On failure a test waits for `verify` at most
//! [`VERIFY_CAP`] (longer than the fakes' 30 s lifetime, so the red run shows the real elapsed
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

/// Request timeout used by every test (CONTRACT AC2, AC5, AC6: 300 ms).
const TIMEOUT: Duration = Duration::from_millis(300);
/// The contract bound on `verify` returning (ZKD-009, AC2-AC7).
const BOUND: Duration = Duration::from_secs(3);
/// AC3: how long a killed process may take to disappear (or become a zombie).
const GONE_POLL: Duration = Duration::from_secs(1);
/// Hard cap on waiting for `verify` in a failing run; beyond the 30 s fakes so red shows ~30 s.
const VERIFY_CAP: Duration = Duration::from_secs(40);
/// Absolute path, no PATH lookup (also used by the contract, D1 = A).
const KILL: &str = "/usr/bin/kill";
const SETSID: &str = "/usr/bin/setsid";

// ---------------------------------------------------------------------------------------------
// /proc helpers
// ---------------------------------------------------------------------------------------------

/// The fields of `/proc/<pid>/stat` these tests use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stat {
    pid: u32,
    state: char,
    pgrp: u32,
    session: u32,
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
        pgrp: f.get(2)?.parse().ok()?,
        session: f.get(3)?.parse().ok()?,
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

/// Poll until none of `recs` is running, at most `limit`. Returns the ones still running.
fn wait_gone(recs: &[(&str, Stat)], limit: Duration) -> Vec<String> {
    let until = Instant::now() + limit;
    loop {
        let alive: Vec<String> = recs
            .iter()
            .filter(|(_, s)| running(s))
            .map(|(what, s)| format!("{what} (pid {}, starttime {})", s.pid, s.starttime))
            .collect();
        if alive.is_empty() || Instant::now() >= until {
            return alive;
        }
        thread::sleep(Duration::from_millis(20));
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

fn own_pgrp() -> u32 {
    let text = fs::read_to_string("/proc/self/stat").expect("read /proc/self/stat");
    parse_stat(&text).expect("parse /proc/self/stat").pgrp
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

/// Kills one recorded process on drop (identity-checked), even if an assertion failed.
struct KillOnDrop(Option<Stat>);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        if let Some(rec) = self.0 {
            kill_if_same(&rec);
            let _ = wait_gone(&[("descendant", rec)], GONE_POLL);
        }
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

/// A well-formed `accept` reply line, serialised from the protocol types (not hand-written).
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

/// Collects every failed condition so one red run shows all the reasons, then panics once.
#[derive(Default)]
struct Failures(Vec<String>);

impl Failures {
    fn check(&mut self, ok: bool, msg: impl FnOnce() -> String) {
        if !ok {
            self.0.push(msg());
        }
    }

    fn timeout_crash_within_bound(&mut self, resp: &VerifyResponse, elapsed: Duration) {
        self.check(resp.verdict == Verdict::Crash, || {
            format!(
                "verdict {:?}, expected Crash (detail {:?})",
                resp.verdict, resp.detail
            )
        });
        self.check(resp.detail.contains("timeout"), || {
            format!("detail does not contain \"timeout\": {:?}", resp.detail)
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

// ---------------------------------------------------------------------------------------------
// AC2-AC7
// ---------------------------------------------------------------------------------------------

/// AC2 (grandchild hang, any `/bin/sh`). `sleep 30; true` makes `sleep` a forked grandchild under
/// bash and dash [I] alike, still holding stdout and stderr when the direct child is killed.
///
/// Bug class: C6 (the ZKD-009 timeout test depended on the shell) and "descendant holds the
/// adapter's output pipes past the timeout".
#[test]
fn ac2_grandchild_hang_is_crash_timeout_under_3s_on_any_sh() {
    let scratch = Scratch::new("ac2");
    let script = format!("{}sleep 30; true\n", scratch.cd());
    let (resp, elapsed) = verify_or_fail("ac2", sh_adapter(script), small_request());

    let mut f = Failures::default();
    f.timeout_crash_within_bound(&resp, elapsed);
    drop(scratch);
    f.finish("ac2");
}

/// AC3 (no process of the group survives). The adapter records its own stat line and that of a
/// background grandchild, then hangs in `wait`. The grandchild's stdio is redirected away from the
/// adapter's pipes, so this test isolates the group signal from the pipe handling: after `verify`
/// returns, both recorded processes must be gone or zombies within 1 s, identity-checked by start
/// time so a reused pid cannot pass.
///
/// Bug class: C6 (the group signal has a test that fails without it) and "descendant holds the
/// adapter's output pipes past the timeout" (here: outlives it; SPEC 10 I9).
#[test]
fn ac3_no_process_of_the_adapter_group_survives_a_timeout() {
    let scratch = Scratch::new("ac3");
    let script = format!(
        "{}cat /proc/$$/stat > adapter.stat\n\
         sleep 30 </dev/null >/dev/null 2>&1 &\n\
         cat /proc/$!/stat > grandchild.stat\n\
         wait\n\
         true\n",
        scratch.cd()
    );
    let (resp, elapsed) = verify_or_fail("ac3", sh_adapter(script), small_request());

    let mut f = Failures::default();
    f.timeout_crash_within_bound(&resp, elapsed);
    match (
        recorded(&scratch.dir, "adapter.stat"),
        recorded(&scratch.dir, "grandchild.stat"),
    ) {
        (Ok(adapter), Ok(grandchild)) => {
            let alive = wait_gone(
                &[
                    ("adapter", adapter),
                    ("background grandchild sleep", grandchild),
                ],
                GONE_POLL,
            );
            f.check(alive.is_empty(), || {
                format!(
                    "still running {GONE_POLL:?} after verify returned: {}",
                    alive.join(", ")
                )
            });
        }
        (a, g) => {
            for e in [a.err(), g.err()].into_iter().flatten() {
                f.0.push(format!("setup: {e}"));
            }
        }
    }
    drop(scratch);
    f.finish("ac3");
}

/// AC4 (own process group). The adapter records its stat line (pid and process-group id) and then
/// replies `accept`. Its group id must equal its pid (it leads a new group) and differ from this
/// test process's group; the reply is still passed through.
///
/// Bug class: C6 (the process-group rule has its own test) and "descendant holds the adapter's
/// output pipes past the timeout" (without its own group the adapter's descendants cannot be
/// signalled together).
#[test]
fn ac4_adapter_leads_its_own_process_group() {
    let scratch = Scratch::new("ac4");
    let script = format!(
        "{}cat /proc/$$/stat > adapter.stat\n\
         cat >/dev/null\n\
         printf '%s\\n' '{}'\n",
        scratch.cd(),
        accept_reply()
    );
    let (resp, _elapsed) = verify_or_fail("ac4", sh_adapter(script), small_request());

    let mut f = Failures::default();
    let ours = own_pgrp();
    match recorded(&scratch.dir, "adapter.stat") {
        Ok(a) => {
            f.check(a.pgrp == a.pid, || {
                format!(
                    "adapter pid {} is in process group {}, not its own",
                    a.pid, a.pgrp
                )
            });
            f.check(a.pgrp != ours, || {
                format!("adapter shares the test process's group {ours}")
            });
        }
        Err(e) => f.0.push(format!("setup: {e}")),
    }
    f.check(resp.verdict == Verdict::Accept, || {
        format!(
            "reply not passed through: verdict {:?}, detail {:?}",
            resp.verdict, resp.detail
        )
    });
    drop(scratch);
    f.finish("ac4");
}

/// AC5 (stdin inside the deadline, D3). A request whose hex fields total at least 1 MiB, far over
/// the 64 KiB pipe capacity, to an adapter that never reads stdin: the write must count against
/// the deadline.
///
/// Bug class: C6 (the stdin-inside-the-deadline check) and C12 in part (`verify` must never block
/// without bound); the hang is again a forked `sleep` holding the adapter's pipes.
#[test]
fn ac5_large_request_to_adapter_that_never_reads_stdin_times_out() {
    let scratch = Scratch::new("ac5");
    let script = format!("{}sleep 30; true\n", scratch.cd());
    let req = VerifyRequest {
        vk_hex: "00".repeat(128 * 1024),
        proof_hex: "ab".repeat(512 * 1024),
        public_inputs_hex: "01".repeat(32),
        require_flavour: None,
    };
    let total = req.vk_hex.len() + req.proof_hex.len() + req.public_inputs_hex.len();
    assert!(
        total >= 1 << 20,
        "precondition: hex fields total {total} < 1 MiB"
    );

    let (resp, elapsed) = verify_or_fail("ac5", sh_adapter(script), req);
    let mut f = Failures::default();
    f.timeout_crash_within_bound(&resp, elapsed);
    drop(scratch);
    f.finish("ac5");
}

/// AC6 (output held after exit, D4). The adapter reads its request, starts a background `sleep`
/// that inherits stdout, prints a well-formed `accept` and exits. The exchange is not complete
/// before the deadline, so the verdict is `crash` "timeout", never `accept` (SPEC 3.2 "Complete
/// exchange").
///
/// Bug class: C6 (no parse on the timeout path; the deadline covers both pipes) and "descendant
/// holds the adapter's output pipes past the timeout".
#[test]
fn ac6_reply_then_held_pipe_is_crash_timeout_never_accept() {
    let scratch = Scratch::new("ac6");
    let script = format!(
        "{}cat >/dev/null\n\
         sleep 30 &\n\
         cat /proc/$!/stat > grandchild.stat\n\
         printf '%s\\n' '{}'\n",
        scratch.cd(),
        accept_reply()
    );
    let (resp, elapsed) = verify_or_fail("ac6", sh_adapter(script), small_request());

    let mut f = Failures::default();
    f.check(resp.verdict != Verdict::Accept, || {
        "verdict Accept: a reply was classified although a descendant held stdout past the deadline"
            .to_string()
    });
    f.timeout_crash_within_bound(&resp, elapsed);
    if let Err(e) = recorded(&scratch.dir, "grandchild.stat") {
        f.0.push(format!("setup: {e}"));
    }
    drop(scratch);
    f.finish("ac6");
}

/// AC7 (escaped descendant, bounded return). A descendant started with `setsid` leaves the
/// adapter's group and keeps stdout and stderr open for 30 s (far over 3 s); the adapter itself
/// hangs. `verify` must still return `crash` "timeout" in under 3 s. Nothing is asserted about
/// stopping the descendant (SPEC 3.2 "Not guaranteed"); the test kills it itself, by its recorded
/// and start-time-checked pid.
///
/// Bug class: C6 (the bounded reader wait) and "descendant holds the adapter's output pipes past
/// the timeout".
#[test]
fn ac7_setsid_descendant_holding_pipes_does_not_block_verify() {
    let scratch = Scratch::new("ac7");
    let script = format!(
        "{}{SETSID} /bin/sh -c 'cat /proc/$$/stat > escaped.stat; exec sleep 30' &\n\
         sleep 30; true\n",
        scratch.cd()
    );
    let (resp, elapsed) = verify_or_fail("ac7", sh_adapter(script), small_request());

    let escaped = recorded(&scratch.dir, "escaped.stat");
    let kill_guard = KillOnDrop(escaped.as_ref().ok().copied());

    let mut f = Failures::default();
    f.timeout_crash_within_bound(&resp, elapsed);
    match &escaped {
        // Precondition: the descendant really left the adapter's group (it leads a new session).
        Ok(d) => f.check(d.session == d.pid && d.pgrp == d.pid, || {
            format!("setup: descendant did not escape: {d:?}")
        }),
        Err(e) => f.0.push(format!("setup: {e}")),
    }
    drop(kill_guard);
    drop(scratch);
    f.finish("ac7");
}
