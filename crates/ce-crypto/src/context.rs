// SPDX-License-Identifier: Apache-2.0
//! Issuer attestation context hash and the event log chain (SPEC.md sections 7 and 8.2).
//!
//! The contract computes these on-chain with the host SHA-256; the issuer tooling recomputes
//! them off-chain from the bytes it was shown and signs only a hash it reproduced (CE-032).
//! Addresses are passed as `XDR(ScVal::Address)` bytes, which both sides can produce
//! (`Address::to_xdr` in a contract, `Address.toScVal().toXDR()` in the JS SDK).

use crate::backend::HashBackend;
use crate::domain::DomainTag;
use crate::CryptoError;

/// Operation codes bound into the context hash (SPEC.md section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AttestOp {
    /// `register_key`.
    Register = 0,
    /// `confidential_transfer`.
    Transfer = 1,
    /// `confidential_transfer_from` (not in this build).
    TransferFrom = 2,
    /// `unwrap`.
    Unwrap = 3,
    /// `clawback` (not in this build).
    Clawback = 4,
    /// `rotate_key` (not in this build).
    Rotate = 5,
    /// `request_unwrap` (not in this build).
    RequestUnwrap = 6,
    /// `register_auditor` (SPEC.md 14.2).
    AuditorRegister = 7,
}

/// Inputs of the issuer attestation context hash.
#[derive(Clone, Copy, Debug)]
pub struct AttestationContext<'a> {
    /// `XDR(ScVal::Address(this contract))`.
    pub contract: &'a [u8],
    /// `env.ledger().network_id()` = SHA-256 of the network passphrase.
    pub network_id: &'a [u8; 32],
    /// Operation.
    pub op: AttestOp,
    /// `XDR(ScVal::Address(from or account))`.
    pub from: &'a [u8],
    /// `XDR(ScVal::Address(to))` or empty.
    pub to: &'a [u8],
    /// `XDR(ScVal::Address(operator))` or empty.
    pub operator: &'a [u8],
    /// Sender (or account) version the payload was built against.
    pub from_version: u32,
    /// Issuer key epoch.
    pub issuer_epoch: u32,
    /// Auditor epoch (0 = none).
    pub auditor_epoch: u32,
    /// Range mode (0 in stage 1).
    pub range_mode: u8,
    /// Last ledger at which the payload is acceptable.
    pub valid_until: u32,
    /// SHA-256 of the ciphertext bundle (transfer), of the key (register), or of "" (unwrap).
    pub ct_hash: &'a [u8; 32],
    /// Public amount (unwrap) or 0.
    pub amount: i128,
    /// `XDR(ScVal::Address(auditor))`, or empty when the operation names no auditor
    /// (SPEC.md 14.4).
    pub auditor: &'a [u8],
}

/// `field(name, bytes) = u8(len name) || name || u32be(len bytes) || bytes`; hashed in one pass.
///
/// With an auditor, `field("auditor", XDR address)` follows `amount` (SPEC.md 14.4); without one
/// the hash is that of interface version 1. An auditor address without an auditor epoch, or the
/// reverse, has no hash (`FeatureUnsupported`).
pub fn context_hash<B: HashBackend>(
    b: &B,
    c: &AttestationContext<'_>,
) -> Result<[u8; 32], CryptoError> {
    if c.auditor.is_empty() != (c.auditor_epoch == 0) {
        return Err(CryptoError::FeatureUnsupported);
    }
    let tag = DomainTag::AttestationContext.as_str().as_bytes();
    let op = [c.op as u8];
    let fv = c.from_version.to_be_bytes();
    let ie = c.issuer_epoch.to_be_bytes();
    let ae = c.auditor_epoch.to_be_bytes();
    let rm = [c.range_mode];
    let vu = c.valid_until.to_be_bytes();
    let am = c.amount.to_be_bytes();
    let fields: [(&[u8], &[u8]); 15] = [
        (b"tag", tag),
        (b"contract", c.contract),
        (b"network", c.network_id),
        (b"op", &op),
        (b"from", c.from),
        (b"to", c.to),
        (b"operator", c.operator),
        (b"from_version", &fv),
        (b"issuer_epoch", &ie),
        (b"auditor_epoch", &ae),
        (b"range_mode", &rm),
        (b"valid_until", &vu),
        (b"ct_hash", c.ct_hash),
        (b"amount", &am),
        (b"auditor", c.auditor),
    ];
    // The last field is hashed only when there is an auditor.
    let n = if c.auditor.is_empty() { 14 } else { 15 };
    let mut nl = [[0u8; 1]; 15];
    let mut bl = [[0u8; 4]; 15];
    for (i, (n, v)) in fields.iter().enumerate() {
        nl[i] = [n.len() as u8];
        bl[i] = (v.len() as u32).to_be_bytes();
    }
    let mut parts: [&[u8]; 60] = [&[]; 60];
    for i in 0..n {
        parts[4 * i] = &nl[i];
        parts[4 * i + 1] = fields[i].0;
        parts[4 * i + 2] = &bl[i];
        parts[4 * i + 3] = fields[i].1;
    }
    b.sha256(&parts[..4 * n])
}

/// `log_head' = SHA-256(LogChain tag || log_head || SHA-256(op || from || to || ct_hash ||
/// u32be(from_version)))` (SPEC.md 8.2). XDR address encodings are self-delimiting.
pub fn log_next<B: HashBackend>(
    b: &B,
    head: &[u8; 32],
    op: AttestOp,
    from: &[u8],
    to: &[u8],
    ct_hash: &[u8; 32],
    from_version: u32,
) -> Result<[u8; 32], CryptoError> {
    let env_hash = b.sha256(&[&[op as u8], from, to, ct_hash, &from_version.to_be_bytes()])?;
    b.sha256(&[DomainTag::LogChain.as_str().as_bytes(), head, &env_hash])
}
