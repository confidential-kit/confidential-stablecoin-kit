// SPDX-License-Identifier: Apache-2.0
//! Shared types for `zk-diff-harness`.
//!
//! This crate has no heavy dependencies on purpose: it must build offline-fast and it is shared
//! with the per-verifier adapter binaries under `adapters/` (each pins its own `soroban-sdk`).
//!
//! Evidence boundary: nothing in this workspace proves zero-knowledge, soundness or correctness
//! of any verifier. See [`EVIDENCE_NOTICE`].

pub mod adapter;
pub mod circuit;
pub mod error;
pub mod flavour;
pub mod matrix;
pub mod pins;
pub mod profile;
pub mod verifier;

/// Text that every report, JSON result and CLI banner must carry (SPEC section 1, ZKD-001).
pub const EVIDENCE_NOTICE: &str = "Evidence for reviewers, not an audit and not a proof of \
zero-knowledge. A statistical difference between ZK proofs of one witness is a witness-hiding \
sanity check only. Gate G-ZK stays closed until a ZK verifier is merged upstream, released, \
adopted by the token in use, and independently audited.";

/// Gate status line copied into reports (docs/GATES.md, status 2026-10-31).
pub const G_ZK_STATUS: &str =
    "G-ZK: CLOSED (OZ verifier is non-ZK; no ZK verifier merged upstream)";
