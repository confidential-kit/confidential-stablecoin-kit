// SPDX-License-Identifier: Apache-2.0
//! Error type shared by all crypto traits.

/// Errors returned by encoding checks, backends and verifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CryptoError {
    /// Scalar is `>= r` (the BN254 scalar field order). The Soroban host silently reduces
    /// such values mod `r` (verified in soroban-env-host 29.0.2), so contracts must reject
    /// them explicitly to keep encodings unique (malleability).
    NonCanonicalScalar,
    /// A coordinate is `>= p` (the BN254 base field modulus).
    NonCanonicalFieldElement,
    /// One of the two reserved high bits of a G1 encoding is set (CAP-74: no flag bits).
    BadPointFlags,
    /// Input has the wrong length for the expected fixed encoding.
    BadLength,
    /// Point is not on the curve `y^2 = x^3 + 3`.
    PointNotOnCurve,
    /// The point at infinity (encoded `(0,0)`) where it is not allowed.
    IdentityNotAllowed,
    /// A zero scalar where a non-zero scalar is required.
    ZeroScalar,
    /// Amount is outside `[0, 2^64)` or does not fit the limb layout.
    AmountOutOfRange,
    /// A proof failed verification.
    ProofInvalid,
    /// A transcript was built from a statement missing a declared field.
    TranscriptIncomplete,
    /// The backend for the requested operation is not wired (skeleton).
    BackendUnavailable,
    /// The input asks for a feature outside this build, or names an auditor in one place and not
    /// in another (SPEC.md 14.3); rejected rather than ignored.
    FeatureUnsupported,
    /// A host or library call failed (for example the hash backend could not allocate).
    BackendFailure,
}
