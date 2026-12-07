// SPDX-License-Identifier: Apache-2.0
//! Host side of the adapter protocol (`zkd-adapter/1`): runs one adapter process per request and
//! classifies anything other than a well-formed reply as [`Verdict::Crash`] (SPEC 3.2, invariant I3).
//!
//! Hardening (ZKD-009, CSK-005; SPEC 3.2 "Host limits"): each adapter leads its own process
//! group; one wall-clock deadline from the spawn covers the stdin write, the exit and both pipes.
//! On the deadline the adapter's process group is sent SIGKILL (exceptions in SPEC 3.2 "Not
//! guaranteed") and the `verify` verdict is a timeout crash. stdout and stderr are drained on
//! separate threads and capped (1 MiB kept of stdout, 4 KiB of stderr), so the output kept for one
//! request cannot grow without bound (held threads, fds and request memory can still accumulate,
//! SPEC 3.2 "Not guaranteed"). An exit by signal is reported with the signal number. The kept
//! stderr goes into `detail` only for a timeout, a non-zero exit, an exit by signal or a missing
//! exit status.

use sik_zkd_core::adapter::{
    AdapterInfo, AdapterRequest, AdapterResponse, VerifyRequest, VerifyResponse,
};
use sik_zkd_core::error::{Result, ZkdError};
use sik_zkd_core::verifier::{Verdict, VerifierId};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Bytes of stdout kept (a valid reply is a few hundred bytes).
pub const STDOUT_CAP: usize = 1 << 20;
/// Bytes of stderr copied into a crash detail.
pub const STDERR_CAP: usize = 4096;
/// Default per-request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);
/// System `kill`, by absolute path (no PATH lookup), used to SIGKILL an adapter's process group.
const KILL_PROGRAM: &str = "/usr/bin/kill";
/// The one grace period, in total, the host waits for the adapter's exit and the output readers
/// after the group signal and the kill (SPEC 3.2 "On the deadline"); it starts once the group
/// signal has been sent or has failed. Also used on the host-error paths (a helper thread could
/// not start, or `try_wait` failed), where the host waits only for the adapter's exit. The readers
/// may not finish within it: a descendant that left the process group may hold the pipes open.
const DRAIN_GRACE: Duration = Duration::from_millis(500);

/// Anything the harness can ask for a verdict.
pub trait VerifierUnderTest {
    /// Which verifier this is.
    fn id(&self) -> VerifierId;
    /// One verification. Never fails: problems become [`Verdict::Crash`].
    fn verify(&self, req: &VerifyRequest) -> VerifyResponse;
}

/// A per-verifier adapter binary (`zkd-adapter-<id>`).
#[derive(Debug, Clone)]
pub struct ProcessAdapter {
    id: VerifierId,
    program: PathBuf,
    args: Vec<String>,
    timeout: Duration,
}

/// What came back from one adapter process.
#[derive(Debug)]
struct Exchange {
    status: Option<ExitStatus>,
    timed_out: bool,
    /// Whether the process-group SIGKILL was sent (only meaningful when `timed_out`).
    group_signalled: bool,
    /// Empty when `timed_out`: stdout is never parsed on the timeout path.
    stdout: String,
    stderr: String,
}

#[derive(Debug, Clone, Copy)]
enum Pipe {
    Stdout,
    Stderr,
}

/// What a reader thread sends: some bytes read from a pipe, or `None` at end-of-file.
type Chunk = (Pipe, Option<Vec<u8>>);

/// Read `r` to end-of-file on its own thread, forwarding at most `cap` bytes in total. Errors only
/// if the thread cannot be started.
fn drain(
    mut r: impl Read + Send + 'static,
    pipe: Pipe,
    cap: usize,
    tx: mpsc::Sender<Chunk>,
) -> std::io::Result<()> {
    std::thread::Builder::new().spawn(move || {
        let mut kept = 0usize;
        let mut buf = [0u8; 8192];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let take = n.min(cap.saturating_sub(kept));
                    kept += take;
                    // Sent after every read, empty once at the cap, so a reader at its cap also
                    // stops at its next read once the host stopped listening (it returned).
                    if tx.send((pipe, Some(buf[..take].to_vec()))).is_err() {
                        return;
                    }
                }
            }
        }
        let _ = tx.send((pipe, None));
    })?;
    Ok(())
}

/// Bytes collected from both pipes, and which pipes reached end-of-file.
#[derive(Default)]
struct Collected {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    stdout_eof: bool,
    stderr_eof: bool,
}

impl Collected {
    fn add(&mut self, (pipe, chunk): Chunk) {
        let (buf, eof) = match pipe {
            Pipe::Stdout => (&mut self.stdout, &mut self.stdout_eof),
            Pipe::Stderr => (&mut self.stderr, &mut self.stderr_eof),
        };
        match chunk {
            Some(bytes) => buf.extend_from_slice(&bytes),
            None => *eof = true,
        }
    }

    fn both_eof(&self) -> bool {
        self.stdout_eof && self.stderr_eof
    }

    /// Wait for chunks until both pipes reach end-of-file or `until` passes; stops waiting at
    /// `until`. A chunk can still be taken just after `until` (a pause between the check and the
    /// receive); it does not count toward the verdict, because the caller re-checks the deadline
    /// before it classifies (a late stderr chunk can still appear in a timeout `detail`).
    fn receive_until(&mut self, rx: &mpsc::Receiver<Chunk>, until: Instant) {
        while !self.both_eof() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            match rx.recv_timeout(left) {
                Ok(c) => self.add(c),
                Err(mpsc::RecvTimeoutError::Timeout) => return,
                // Both readers are gone, so nothing more can arrive.
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.stdout_eof = true;
                    self.stderr_eof = true;
                }
            }
        }
    }
}

#[cfg(unix)]
fn signal_of(s: &ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    s.signal()
}

#[cfg(not(unix))]
fn signal_of(_s: &ExitStatus) -> Option<i32> {
    None
}

/// Start the adapter as the leader of a new process group (its pid is the group id).
#[cfg(unix)]
fn new_process_group(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
}

#[cfg(not(unix))]
fn new_process_group(_cmd: &mut Command) {}

/// SIGKILL the adapter's whole process group via [`KILL_PROGRAM`]. The caller must not have
/// reaped the adapter yet, so its pid still names the group. Returns whether the signal was sent.
#[cfg(unix)]
fn kill_group(child: &Child) -> bool {
    Command::new(KILL_PROGRAM)
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(not(unix))]
fn kill_group(_child: &Child) -> bool {
    false
}

/// `now + d`, saturating (SPEC 3.2 "Deadline"): if the sum is not representable, `d` is halved
/// until it is, giving a far-future deadline (in effect, none). Never panics; ends because
/// `now + 0` is representable.
fn deadline_after(now: Instant, mut d: Duration) -> Instant {
    loop {
        if let Some(t) = now.checked_add(d) {
            return t;
        }
        d /= 2;
    }
}

/// On the deadline (SPEC 3.2): signal the group before reaping, then kill the adapter, then poll
/// for its exit for one `grace` period, which starts once the group signal has been sent (or has
/// failed), so a slow `kill` does not use it up. Never blocks on reaping: if the exit is not
/// observed by the end of the grace period, the adapter is left unreaped. Returns the exit status
/// (if reaped), whether the group signal was sent, and the end of the grace period (shared with
/// the reader wait).
fn stop(child: &mut Child, grace: Duration) -> (Option<ExitStatus>, bool, Instant) {
    let group_signalled = kill_group(child);
    let until = deadline_after(Instant::now(), grace);
    let _ = child.kill();
    loop {
        match child.try_wait() {
            Ok(Some(s)) => return (Some(s), group_signalled, until),
            Ok(None) => {}
            Err(_) => return (None, group_signalled, until),
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return (None, group_signalled, until);
        }
        std::thread::sleep(left.min(Duration::from_millis(5)));
    }
}

impl ProcessAdapter {
    /// An adapter at an explicit path.
    pub fn new(id: VerifierId, program: impl Into<PathBuf>) -> Self {
        Self {
            id,
            program: program.into(),
            args: Vec::new(),
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Extra arguments (tests use `/bin/sh -c ...`).
    pub fn with_args(mut self, args: impl IntoIterator<Item = String>) -> Self {
        self.args = args.into_iter().collect();
        self
    }

    /// Per-request wall-clock timeout.
    pub fn with_timeout(mut self, t: Duration) -> Self {
        self.timeout = t;
        self
    }

    /// Find `zkd-adapter-<id>` in `dir` (what `scripts/zk-diff-harness/build-adapters.sh` writes).
    pub fn locate(id: VerifierId, dir: &Path) -> Result<Self> {
        let p = dir.join(id.adapter_binary());
        if p.is_file() {
            Ok(Self::new(id, p))
        } else {
            Err(ZkdError::Toolchain(format!(
                "adapter {} not found in {}; run scripts/zk-diff-harness/build-adapters.sh",
                id.adapter_binary(),
                dir.display()
            )))
        }
    }

    fn exchange(&self, req: &AdapterRequest) -> std::io::Result<Exchange> {
        let line = serde_json::to_string(req).map_err(std::io::Error::other)?;
        let mut cmd = Command::new(&self.program);
        cmd.args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        new_process_group(&mut cmd);
        let mut child = cmd.spawn()?;
        // One deadline from the spawn covers the stdin write, the exit and both pipes.
        let deadline = deadline_after(Instant::now(), self.timeout);
        let (tx, rx) = mpsc::channel();
        let started = drain(
            child.stdout.take().expect("piped"),
            Pipe::Stdout,
            STDOUT_CAP,
            tx.clone(),
        )
        .and_then(|()| {
            drain(
                child.stderr.take().expect("piped"),
                Pipe::Stderr,
                STDERR_CAP,
                tx,
            )
        })
        .and_then(|()| match child.stdin.take() {
            // On its own thread, so an adapter that does not read stdin cannot block the host
            // past the deadline. A crashing child may close stdin early; the exit status tells, so
            // ignore EPIPE.
            Some(mut stdin) => std::thread::Builder::new()
                .spawn(move || {
                    let _ = writeln!(stdin, "{line}");
                })
                .map(drop),
            None => Ok(()),
        });
        if let Err(e) = started {
            // A helper thread could not be started: stop the adapter as on the deadline.
            let _ = stop(&mut child, DRAIN_GRACE);
            return Err(e);
        }
        // Complete exchange: both pipes at end-of-file, then the exit, each observed before the
        // deadline (the deadline is checked before every observation, and again after the exit is
        // observed). The adapter is reaped only after both pipes closed, so on the timeout path
        // it is normally still unreaped and its pid still names its process group when the group
        // is signalled. The one exception is an exit that `try_wait` observes (and so reaps) at or
        // after the deadline: that exit does not count, and since the pid may already be reused,
        // the group is not signalled (`detail` says so, SPEC 3.2 "Not guaranteed").
        let mut got = Collected::default();
        got.receive_until(&rx, deadline);
        let mut status = None;
        let mut reaped_late = false;
        while got.both_eof() {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            match child.try_wait() {
                Ok(Some(s)) => {
                    reaped_late = Instant::now() >= deadline;
                    status = Some(s);
                    break;
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = stop(&mut child, DRAIN_GRACE);
                    return Err(e);
                }
            }
            std::thread::sleep(left.min(Duration::from_millis(5)));
        }
        let timed_out = status.is_none() || reaped_late;
        let mut group_signalled = false;
        if status.is_none() {
            // One grace period, in total, for the adapter's exit and the readers (a descendant
            // outside the group may hold the pipes).
            let grace;
            (status, group_signalled, grace) = stop(&mut child, DRAIN_GRACE);
            got.receive_until(&rx, grace);
        }
        Ok(Exchange {
            status,
            timed_out,
            group_signalled,
            stdout: if timed_out {
                String::new()
            } else {
                String::from_utf8_lossy(&got.stdout).into_owned()
            },
            stderr: String::from_utf8_lossy(&got.stderr).into_owned(),
        })
    }

    /// Ask the adapter to describe itself.
    pub fn info(&self) -> Result<AdapterInfo> {
        let ex = self.exchange(&AdapterRequest::Info)?;
        match serde_json::from_str::<AdapterResponse>(ex.stdout.trim()) {
            Ok(AdapterResponse::Info(i)) => Ok(i),
            _ => Err(ZkdError::Toolchain(format!(
                "{}: bad info reply: {} {}",
                self.program.display(),
                ex.stdout.trim(),
                ex.stderr.trim()
            ))),
        }
    }
}

fn crash(why: String) -> VerifyResponse {
    VerifyResponse {
        verdict: Verdict::Crash,
        reject_kind: None,
        detail: why,
        cpu_instructions: None,
        memory_bytes: None,
    }
}

impl VerifierUnderTest for ProcessAdapter {
    fn id(&self) -> VerifierId {
        self.id
    }

    fn verify(&self, req: &VerifyRequest) -> VerifyResponse {
        let ex = match self.exchange(&AdapterRequest::Verify(req.clone())) {
            Err(e) => return crash(format!("could not run adapter: {e}")),
            Ok(ex) => ex,
        };
        let stderr = ex.stderr.trim();
        if ex.timed_out {
            let group = if ex.group_signalled {
                ""
            } else {
                "; process group not signalled"
            };
            return crash(format!(
                "timeout after {}s{group}; stderr: {stderr}",
                self.timeout.as_secs()
            ));
        }
        match ex.status {
            None => crash(format!("no exit status; stderr: {stderr}")),
            Some(s) if !s.success() => match signal_of(&s) {
                Some(sig) => crash(format!("adapter killed by signal {sig}; stderr: {stderr}")),
                None => crash(format!("adapter exited with {s}; stderr: {stderr}")),
            },
            Some(_) => match serde_json::from_str::<AdapterResponse>(ex.stdout.trim()) {
                Ok(AdapterResponse::Verify(r)) if r.verdict == Verdict::Crash => crash(format!(
                    "adapter self-reported crash (protocol violation): {}",
                    r.detail
                )),
                Ok(AdapterResponse::Verify(r)) => r,
                Ok(other) => crash(format!("unexpected response {other:?}")),
                Err(e) => {
                    let head: String = ex.stdout.trim().chars().take(200).collect();
                    crash(format!("unparseable adapter output ({e}): {head}"))
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> VerifyRequest {
        VerifyRequest {
            vk_hex: String::new(),
            proof_hex: String::new(),
            public_inputs_hex: String::new(),
            require_flavour: None,
        }
    }

    fn sh(script: &str) -> ProcessAdapter {
        ProcessAdapter::new(VerifierId::PerchZk, "/bin/sh")
            .with_args(["-c".to_string(), script.to_string()])
    }

    #[test]
    fn well_formed_reply_is_passed_through() {
        let a = sh(
            r#"cat >/dev/null; echo '{"op":"verify","verdict":"accept","reject_kind":null,"detail":"","cpu_instructions":7,"memory_bytes":null}'"#,
        );
        let r = a.verify(&req());
        assert_eq!(r.verdict, Verdict::Accept);
        assert_eq!(r.cpu_instructions, Some(7));
    }

    #[test]
    fn non_zero_exit_is_a_crash_with_stderr_in_detail() {
        let r =
            sh("cat >/dev/null; echo 'zkd-adapter: trap: unreachable' >&2; exit 70").verify(&req());
        assert_eq!(r.verdict, Verdict::Crash);
        assert!(r.detail.contains("trap: unreachable"), "{}", r.detail);
    }

    #[test]
    fn garbage_output_is_a_crash() {
        let r = sh("cat >/dev/null; echo not-json").verify(&req());
        assert_eq!(r.verdict, Verdict::Crash);
    }

    #[test]
    fn missing_program_is_a_crash() {
        let a = ProcessAdapter::new(VerifierId::NethermindMain, "/nonexistent/zkd-adapter");
        assert_eq!(a.verify(&req()).verdict, Verdict::Crash);
    }

    #[test]
    fn locate_errors_when_unbuilt() {
        let e = ProcessAdapter::locate(VerifierId::PerchZk, Path::new("/nonexistent")).unwrap_err();
        assert!(e.to_string().contains("build-adapters.sh"));
    }

    #[test]
    fn hang_is_killed_and_reported_as_timeout() {
        let t = Instant::now();
        let r = sh("sleep 30")
            .with_timeout(Duration::from_millis(300))
            .verify(&req());
        assert_eq!(r.verdict, Verdict::Crash);
        assert!(r.detail.contains("timeout"), "{}", r.detail);
        assert!(t.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn signal_exit_is_named() {
        let r = sh("cat >/dev/null; kill -SEGV $$").verify(&req());
        assert_eq!(r.verdict, Verdict::Crash);
        assert!(r.detail.contains("signal 11"), "{}", r.detail);
    }

    #[test]
    fn ten_megabytes_of_stdout_is_bounded_and_a_crash() {
        let r = sh("cat >/dev/null; head -c 10000000 /dev/zero | tr '\\0' 'x'").verify(&req());
        assert_eq!(r.verdict, Verdict::Crash);
        assert!(r.detail.len() < 1000);
    }

    #[test]
    fn self_reported_crash_is_a_protocol_violation() {
        let r = sh(
            r#"cat >/dev/null; echo '{"op":"verify","verdict":"crash","reject_kind":null,"detail":"x","cpu_instructions":null,"memory_bytes":null}'"#,
        )
        .verify(&req());
        assert_eq!(r.verdict, Verdict::Crash);
        assert!(r.detail.contains("protocol violation"));
    }
}
