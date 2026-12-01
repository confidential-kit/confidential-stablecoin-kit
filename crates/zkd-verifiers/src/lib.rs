// SPDX-License-Identifier: Apache-2.0
//! Host side of the adapter protocol (`zkd-adapter/1`): runs one adapter process per request and
//! classifies anything other than a well-formed reply as [`Verdict::Crash`] (SPEC 3.2, invariant I3).
//!
//! Hardening (ZKD-009): a wall-clock timeout kills the child; stdout and stderr are drained on
//! separate threads and bounded (1 MiB kept of stdout, 4 KiB of stderr) so a runaway adapter
//! cannot exhaust memory; an exit by signal is reported with the signal number; the first 4 KiB of
//! stderr go into `detail` for every crash.

use sik_zkd_core::adapter::{
    AdapterInfo, AdapterRequest, AdapterResponse, VerifyRequest, VerifyResponse,
};
use sik_zkd_core::error::{Result, ZkdError};
use sik_zkd_core::verifier::{Verdict, VerifierId};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// Bytes of stdout kept (a valid reply is a few hundred bytes).
pub const STDOUT_CAP: usize = 1 << 20;
/// Bytes of stderr copied into a crash detail.
pub const STDERR_CAP: usize = 4096;
/// Default per-request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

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
    stdout: String,
    stderr: String,
}

fn drain(mut r: impl Read + Send + 'static, cap: usize) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = cap.saturating_sub(kept.len());
                    kept.extend_from_slice(&buf[..n.min(room)]);
                }
            }
        }
        kept
    })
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
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let out_h = drain(child.stdout.take().expect("piped"), STDOUT_CAP);
        let err_h = drain(child.stderr.take().expect("piped"), STDERR_CAP);
        let line = serde_json::to_string(req).map_err(std::io::Error::other)?;
        if let Some(mut stdin) = child.stdin.take() {
            // A crashing child may close stdin early; the exit status tells, so ignore EPIPE.
            let _ = writeln!(stdin, "{line}");
        }
        let start = Instant::now();
        let mut timed_out = false;
        let status = loop {
            if let Some(s) = child.try_wait()? {
                break Some(s);
            }
            if start.elapsed() >= self.timeout {
                let _ = child.kill();
                timed_out = true;
                break child.wait().ok();
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let stdout = out_h.join().unwrap_or_default();
        let stderr = err_h.join().unwrap_or_default();
        Ok(Exchange {
            status,
            timed_out,
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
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
            return crash(format!(
                "timeout after {}s; stderr: {stderr}",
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
