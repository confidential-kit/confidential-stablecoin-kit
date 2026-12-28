// SPDX-License-Identifier: Apache-2.0
//! Events (SPEC.md section 8). Total event bytes per tx are capped at 16,384 on mainnet
//! (settings read 2026-10-31); a transfer event with auditor channel is about 1.9 KB.
use soroban_sdk::{contractevent, Address, Bytes, BytesN};

/// A holder encryption key was registered.
#[contractevent]
pub struct KeyRegistered {
    /// Account.
    #[topic]
    pub account: Address,
    /// Registered key.
    pub key: BytesN<64>,
}

/// Public token wrapped into the pending balance of `to`. Amount is public by construction.
#[contractevent]
pub struct Wrapped {
    /// Payer.
    #[topic]
    pub from: Address,
    /// Recipient of the confidential credit.
    #[topic]
    pub to: Address,
    /// Public amount.
    pub amount: i128,
}

/// Confidential balance unwrapped to the public token. Amount is public by construction.
#[contractevent]
pub struct Unwrapped {
    /// Holder debited.
    #[topic]
    pub from: Address,
    /// Public recipient.
    #[topic]
    pub to: Address,
    /// Public amount.
    pub amount: i128,
}

/// Pending folded into available.
#[contractevent]
pub struct Merged {
    /// Account.
    #[topic]
    pub account: Address,
    /// New version.
    pub version: u32,
}

/// A confidential transfer. Carries every ciphertext so that holders, the issuer and the
/// auditor can decrypt their channel from the event archive.
#[contractevent]
pub struct ConfidentialTransfer {
    /// Sender.
    #[topic]
    pub from: Address,
    /// Receiver.
    #[topic]
    pub to: Address,
    /// Canonical `TransferCiphertexts` bytes.
    pub ciphertexts: Bytes,
    /// Sender version the payload was bound to (as in the context hash), so archives can
    /// recompute the context hash and the log chain from events alone.
    pub from_version: u32,
    /// Issuer key epoch.
    pub issuer_epoch: u32,
    /// Auditor epoch (0 = none).
    pub auditor_epoch: u32,
    /// Rolling hash over envelopes so archives can prove completeness.
    pub log_head: BytesN<32>,
    /// Auditor named by the payer, if any (SPEC.md 14.3).
    pub auditor: Option<Address>,
}

/// An auditor registered an encryption key for its own account (SPEC.md 14.2).
#[contractevent]
pub struct AuditorRegistered {
    /// Auditor.
    #[topic]
    pub auditor: Address,
    /// Registered key.
    pub key: BytesN<64>,
}

/// An account allowed an auditor to be named in its payments.
#[contractevent]
pub struct AuditorGranted {
    /// Granting account.
    #[topic]
    pub account: Address,
    /// Auditor.
    #[topic]
    pub auditor: Address,
}

/// An account withdrew a grant. Payments that already named the auditor stay readable to it.
#[contractevent]
pub struct AuditorRevoked {
    /// Revoking account.
    #[topic]
    pub account: Address,
    /// Auditor.
    #[topic]
    pub auditor: Address,
}

/// An operator grant was set.
#[contractevent]
pub struct OperatorSet {
    /// Granting account.
    #[topic]
    pub account: Address,
    /// Operator.
    #[topic]
    pub operator: Address,
    /// Expiry ledger.
    pub live_until_ledger: u32,
}

/// A new auditor key was scheduled (forward-only: it cannot decrypt earlier transfers).
#[contractevent]
pub struct AuditorKeyScheduled {
    /// New epoch.
    pub epoch: u32,
    /// Activation ledger.
    pub activate_at_ledger: u32,
}

/// The range mode ratcheted forward.
#[contractevent]
pub struct RangeModeChanged {
    /// New mode (0, 1, 2).
    pub mode: u32,
}
