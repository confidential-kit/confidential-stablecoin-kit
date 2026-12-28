// SPDX-License-Identifier: Apache-2.0
//! Error codes (SPEC.md section 9). Numbers are part of the interface; never reuse one.
use soroban_sdk::contracterror;

/// Contract errors.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Constructor has not run.
    NotInitialized = 1,
    /// Constructor already ran.
    AlreadyInitialized = 2,
    /// Caller lacks the required role.
    Unauthorized = 3,
    /// Contract is paused.
    Paused = 4,
    /// Optional feature is disabled in this deployment.
    FeatureDisabled = 5,

    /// Wrong length or malformed envelope.
    BadEncoding = 100,
    /// Scalar `>= r`.
    NonCanonicalScalar = 101,
    /// Point coordinate `>= p`, flag bits set, or wrong length.
    NonCanonicalPoint = 102,
    /// Point not on the curve.
    PointNotOnCurve = 103,

    /// Sigma proof failed.
    ProofInvalid = 200,
    /// Required issuer authorisation was not provided.
    AttestationMissing = 201,
    /// Bound sender version does not match current state (stale or replayed).
    StaleVersion = 202,
    /// Operation does not satisfy the active range mode.
    RangeModeViolation = 203,
    /// `valid_until_ledger` has passed.
    DeadlineExpired = 204,
    /// Bound auditor epoch is not the active one.
    AuditorEpochMismatch = 205,
    /// Bound issuer key epoch is not the active one.
    IssuerEpochMismatch = 206,

    /// Account has no registered key.
    AccountNotRegistered = 300,
    /// Account already registered.
    AlreadyRegistered = 301,
    /// Pending credit counter is at its cap; holder must `merge`.
    PendingFull = 302,
    /// Operation requires an empty pending balance.
    PendingNotEmpty = 303,
    /// Unwrap would exceed the public pool backing.
    InsufficientPool = 304,
    /// Amount is negative, zero where forbidden, or `>= 2^64`.
    AmountInvalid = 305,
    /// `from == to`.
    SelfTransfer = 306,

    /// Account is frozen.
    AccountFrozen = 400,
    /// Caller is not an active operator of the account.
    NotOperator = 401,
    /// Operator grant has expired.
    OperatorExpired = 402,
    /// Policy hook denied the operation.
    PolicyDenied = 403,
    /// Range mode may only move toward stronger assurance.
    InvalidModeTransition = 404,

    /// Wrap would exceed `max_total_wrapped`.
    PoolCapExceeded = 500,
    /// Unwrap would exceed the velocity cap for the current window.
    VelocityCapExceeded = 501,
    /// Amount requires the delayed unwrap path.
    DelayedPathRequired = 502,
    /// Delayed unwrap is not executable yet.
    UnwrapNotReady = 503,
    /// Unknown unwrap request id.
    UnwrapRequestNotFound = 504,
    /// Oversight key activation is sooner than the minimum delay.
    ActivationTooSoon = 505,

    /// Auditor has no registered key.
    AuditorNotRegistered = 600,
    /// Auditor already registered a key.
    AuditorAlreadyRegistered = 601,
    /// The account has no active grant for this auditor.
    AuditorNotGranted = 602,
}
