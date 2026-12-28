// SPDX-License-Identifier: Apache-2.0
//! CSK-006: `open_payment`, the function behind the browser exports (SPEC.md 14.6). DEMO-ONLY.
//!
//! Keys are random and made here (G-SECRETS). Bug classes: C10 (strict parsing), C12 (bad input
//! gives an error, not a panic). The browser build itself is checked by the Verifier.
// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use sik_ce_client::keys::{AuditorKey, HolderKey, IssuerKey};
use sik_ce_client::transfer::{prove_transfer, prove_transfer_audited};
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::CryptoError;
use sik_ce_web::open_payment;

fn ctx(_: &[u8]) -> Result<[u8; 32], CryptoError> {
    Ok([3; 32])
}

fn audited(auditor: &G1Point, amount: u64) -> Vec<u8> {
    prove_transfer_audited(
        &ctx,
        &HolderKey::generate().public(),
        &HolderKey::generate().public(),
        &IssuerKey::generate().public(),
        auditor,
        amount,
    )
    .expect("audited transfer")
    .ciphertexts_wire
}

fn secret(k: &AuditorKey) -> [u8; 32] {
    k.secret().to_be_bytes()
}

#[test]
fn opens_with_the_right_key_only() {
    let (k, other) = (AuditorKey::generate(), AuditorKey::generate());
    for amount in [0, 1, 65_535, 65_536, 1 << 32, u64::MAX - 1, u64::MAX] {
        let wire = audited(&k.public(), amount);
        assert_eq!(open_payment(&secret(&k), &wire), Ok(Some(amount)));
        assert_eq!(open_payment(&secret(&other), &wire), Ok(None));
    }
}

#[test]
fn refuses_wrong_lengths() {
    let k = AuditorKey::generate();
    let wire = audited(&k.public(), 5);
    assert_eq!(open_payment(&secret(&k), &wire), Ok(Some(5)));
    let mut long = wire.clone();
    long.push(0);
    for bad in [&[][..], &wire[..1], &wire[..1_279], &wire[..1_791], &long] {
        assert_eq!(open_payment(&secret(&k), bad), Err(CryptoError::BadLength));
    }
}

#[test]
fn refuses_zero_and_non_canonical_secrets() {
    let k = AuditorKey::generate();
    let wire = audited(&k.public(), 5);
    assert_eq!(open_payment(&secret(&k), &wire), Ok(Some(5)));
    assert_eq!(
        open_payment(&Scalar::ZERO.to_be_bytes(), &wire),
        Err(CryptoError::ZeroScalar)
    );
    assert_eq!(
        open_payment(&[0xff; 32], &wire),
        Err(CryptoError::NonCanonicalScalar)
    );
}

#[test]
fn refuses_a_payment_without_an_auditor_copy() {
    let k = AuditorKey::generate();
    let wire = audited(&k.public(), 5);
    assert_eq!(open_payment(&secret(&k), &wire), Ok(Some(5)));
    let plain = prove_transfer(
        &ctx,
        &HolderKey::generate().public(),
        &HolderKey::generate().public(),
        &IssuerKey::generate().public(),
        5,
    )
    .unwrap()
    .ciphertexts_wire;
    // Both a payment that never had a copy and one whose copy was cut off.
    for bad in [&plain[..], &wire[..1_280]] {
        assert_eq!(
            open_payment(&secret(&k), bad),
            Err(CryptoError::FeatureUnsupported)
        );
    }
}

#[test]
fn refuses_malformed_points_in_the_copy() {
    let k = AuditorKey::generate();
    let wire = audited(&k.public(), 5);
    assert_eq!(open_payment(&secret(&k), &wire), Ok(Some(5)));
    for point in 0..8 {
        let at = 1_280 + 64 * point;
        let mut flagged = wire.clone();
        flagged[at] |= 0x80;
        assert_eq!(
            open_payment(&secret(&k), &flagged),
            Err(CryptoError::BadPointFlags)
        );
        // (1, 3) is not on the curve.
        let mut off_curve = wire.clone();
        off_curve[at..at + 64].fill(0);
        off_curve[at + 31] = 1;
        off_curve[at + 63] = 3;
        assert_eq!(
            open_payment(&secret(&k), &off_curve),
            Err(CryptoError::PointNotOnCurve)
        );
    }
}
