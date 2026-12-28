// SPDX-License-Identifier: Apache-2.0
//! Storage and payload types (SPEC.md sections 4 and 5).
use soroban_sdk::{contracttype, Address, Bytes, BytesN, String};

/// Wire length of a twisted ciphertext `C || D`.
pub const TWISTED_CT_LEN: u32 = 128;
/// Wire length of the pending accumulator (4 limbs of `C || D`).
pub const PENDING_LEN: u32 = 4 * TWISTED_CT_LEN;
/// Wire length of the balance hint (AEAD nonce 12 + ciphertext 8 + tag 16). [E]: CE-006.
pub const HINT_LEN: u32 = 36;

/// Active auditor key record.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditorKeyInfo {
    /// Monotonic epoch; bound into every transfer context.
    pub epoch: u32,
    /// ElGamal public key `P_A` (64 bytes, G1).
    pub key: BytesN<64>,
    /// Ledger at which this key became (or becomes) active.
    pub activate_at_ledger: u32,
}

/// A registered auditor (SPEC.md 14.1).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditorInfo {
    /// ElGamal public key `P_A = x_A*G` (64 bytes, G1).
    pub key: BytesN<64>,
    /// Ledger of the registration.
    pub registered_at_ledger: u32,
}

/// Issuer encryption key record (not the issuer's Stellar auth account).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerKeyInfo {
    /// Monotonic epoch.
    pub epoch: u32,
    /// ElGamal public key `P_I`.
    pub key: BytesN<64>,
}

/// Constructor parameters. Everything here is immutable after construction (v0 has no setter
/// and no upgrade function), except what SPEC.md section 5 says the admin may ratchet.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitParams {
    /// Admin: mode ratchet, pause, auditor schedule. Should be a multisig / smart account.
    pub admin: Address,
    /// Issuer Stellar account whose `require_auth_for_args` is the co-signature (stage 1).
    pub issuer: Address,
    /// The public SEP-41 token being wrapped (SAC or contract token).
    pub underlying: Address,
    /// Issuer ElGamal encryption public key `P_I` (G1, 64 bytes), epoch 1.
    pub issuer_key: BytesN<64>,
    /// Maximum pending credits before `merge` is forced (provisional, CE-006).
    pub max_pending_credits: u32,
    /// Hard cap on `total_wrapped` (G-VALUE: value is capped). Must be `< 2^64`.
    pub max_total_wrapped: i128,
    /// Length in ledgers of the unwrap velocity window (0 disables the velocity cap).
    pub unwrap_window_ledgers: u32,
    /// Maximum total unwrapped per window.
    pub max_unwrap_per_window: i128,
    /// Unwraps `>=` this amount must use the delayed path (0 disables the delayed path).
    pub large_unwrap_threshold: i128,
    /// Delay in ledgers of the delayed path; the admin may cancel during the delay.
    pub large_unwrap_delay_ledgers: u32,
    /// Minimum delay in ledgers between scheduling an oversight key and its activation.
    pub key_activation_delay_ledgers: u32,
    /// Whether the clawback entry point exists in this deployment (G-LEGAL; default false).
    pub clawback_enabled: bool,
}

/// A delayed large unwrap awaiting execution.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnwrapRequest {
    /// Debited holder.
    pub from: Address,
    /// Public recipient.
    pub to: Address,
    /// Public amount.
    pub amount: i128,
    /// First ledger at which `execute_unwrap` is allowed.
    pub executable_at_ledger: u32,
    /// Hash of the original `data` payload (re-supplied on execution).
    pub data_hash: BytesN<32>,
}

/// Per-account state. Persistent storage, one entry per registered account.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountState {
    /// Holder encryption key `P` (G1, 64 bytes).
    pub key: BytesN<64>,
    /// Available (spendable) balance, twisted ciphertext `C || D` (128 bytes).
    pub available: Bytes,
    /// Pending (receiving) accumulator, 4 limbs of `C || D` (512 bytes).
    pub pending: Bytes,
    /// Plaintext sum of public `wrap` credits since the last `merge` (public by construction).
    pub pending_public: u64,
    /// Number of credits accumulated in `pending` since the last `merge`.
    pub pending_credits: u32,
    /// Monotonic version, bound into sender proofs and attestations (XLS-96 style).
    pub version: u32,
    /// AEAD-encrypted balance hint for fast self-decryption (convenience, not authoritative).
    pub balance_hint: Bytes,
    /// Frozen by the issuer or admin policy.
    pub frozen: bool,
}

/// Operator grant (ERC-7984 style operator model; amount caps are issuer policy, not on-chain,
/// because amounts are hidden).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorGrant {
    /// Last ledger (inclusive) at which the operator may act.
    pub live_until_ledger: u32,
}

/// Payload of `confidential_transfer` / `confidential_transfer_from` (XDR-encoded in `data`).
/// All byte fields have fixed canonical lengths given in SPEC.md.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferPayload {
    /// `TransferCiphertexts` canonical wire form (1280 B, or 1792 B with auditor channel).
    pub ciphertexts: Bytes,
    /// Stage-1 transfer-validity sigma proof (length fixed by CE-018).
    pub proof: Bytes,
    /// Stage 2 only: aggregated range proof. Must be empty in `IssuerAttested` mode.
    pub range_proof: Bytes,
    /// Sender `version` this payload was built against.
    pub from_version: u32,
    /// Issuer encryption-key epoch this payload was built against.
    pub issuer_epoch: u32,
    /// Auditor epoch this payload was built against (0 = no auditor channel).
    pub auditor_epoch: u32,
    /// Last ledger at which the payload is acceptable.
    pub valid_until_ledger: u32,
    /// Replacement balance hint for the sender (self-protecting; unverified).
    pub new_sender_hint: Bytes,
    /// Auditor named by the payer, if any (SPEC.md 14.3).
    pub auditor: Option<Address>,
}

/// Payload of `unwrap` and `request_unwrap` (XDR-encoded in `data`).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnwrapPayload {
    /// Sender `version` this payload was built against.
    pub from_version: u32,
    /// Last ledger at which the payload is acceptable.
    pub valid_until_ledger: u32,
    /// Replacement balance hint (unverified, self-protecting).
    pub new_hint: Bytes,
    /// Stage 2 only: opaque blob (fresh commitment, equality proof, range proof). Must be empty
    /// in `IssuerAttested` mode.
    pub range_proof: Bytes,
}

/// Storage keys (SPEC.md section 4).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    /// `InitParams` (instance).
    Config,
    /// `TokenMeta` copied from the underlying token at construction (instance).
    Meta,
    /// `bool` (instance).
    Paused,
    /// `i128` (instance).
    TotalWrapped,
    /// `IssuerKeyInfo` (instance).
    IssuerKey,
    /// `BytesN<32>` (instance).
    LogHead,
    /// `UnwrapWindow` (instance).
    UnwrapWindow,
    /// `AccountState` (persistent).
    Account(Address),
    /// `AuditorInfo` (persistent), by auditor.
    Auditor(Address),
    /// `u32`, ledger of the grant (persistent), by `(account, auditor)`.
    AuditorGrant(Address, Address),
}

/// SEP-41 metadata copied from the underlying token.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenMeta {
    /// Underlying token name.
    pub name: String,
    /// Underlying token symbol.
    pub symbol: String,
    /// Underlying token decimals.
    pub decimals: u32,
}

/// Unwrap velocity window (SPEC.md 6.2).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnwrapWindow {
    /// First ledger of the current window.
    pub window_start_ledger: u32,
    /// Total unwrapped in the current window.
    pub total: i128,
}
