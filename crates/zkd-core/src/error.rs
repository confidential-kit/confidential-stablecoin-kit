// SPDX-License-Identifier: Apache-2.0
//! Error type shared by the harness crates.

/// Harness-level error. Verifier verdicts are *not* errors: a rejected proof is a normal result.
#[derive(Debug, thiserror::Error)]
pub enum ZkdError {
    /// A pins file could not be read or parsed.
    #[error("pins file {path}: {reason}")]
    Pins {
        /// Path or logical name of the pins file.
        path: String,
        /// Human-readable reason.
        reason: String,
    },
    /// A required external tool (nargo, bb, adapter binary) is missing or has the wrong version.
    #[error("toolchain: {0}")]
    Toolchain(String),
    /// Input bytes do not have the shape the operation needs.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// A witness could not be derived from the circuit's fixture (ZKD-005).
    #[error("witness: {0}")]
    Witness(String),
    /// An external command (nargo, bb) ran and failed.
    #[error("command `{cmd}` failed ({status}): {stderr}")]
    Command {
        /// Program and arguments, space-joined.
        cmd: String,
        /// Exit status as text.
        status: String,
        /// Last part of stderr.
        stderr: String,
    },
    /// I/O failure.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// JSON failure.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

/// Convenience alias.
pub type Result<T> = std::result::Result<T, ZkdError>;
