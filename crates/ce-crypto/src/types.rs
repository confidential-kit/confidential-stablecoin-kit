// SPDX-License-Identifier: Apache-2.0
//! Ciphertext and policy types shared by the contract and off-chain libraries.
//!
//! Layout rationale is in CRYPTO-SPEC.md section 5. In short:
//! * `TwistedCt` = Pedersen commitment `C = vG + rH` plus a decrypt handle `D = r*P` for one
//!   public key `P`. Several handles can share one commitment, which is what lets a single
//!   range proof (stage 2) cover every recipient.
//! * `ElGamalCt` = plain exponent ElGamal `(E1 = rho*G, E2 = vG + rho*P)` with its own
//!   randomness, used for the issuer and auditor channels so that decryption is *linear* in the
//!   secret key and t-of-n threshold decryption needs only Shamir shares and DLEQ proofs
//!   (DISCLOSURE.md). Whether to keep this split is spike CE-008.

use crate::encoding::{G1Point, G1_LEN};
use crate::limbs::AMOUNT_LIMBS;
use crate::CryptoError;

/// Twisted ElGamal ciphertext for a single limb or balance: commitment and one handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwistedCt {
    /// Pedersen commitment `C = vG + rH`.
    pub commitment: G1Point,
    /// Decrypt handle `D = r*P` for the holder public key `P`.
    pub handle: G1Point,
}

/// Plain exponent-ElGamal ciphertext `(E1, E2)` for an oversight channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElGamalCt {
    /// `E1 = rho*G`.
    pub e1: G1Point,
    /// `E2 = vG + rho*P`.
    pub e2: G1Point,
}

/// Wire length of one [`ElGamalCt`].
pub const ELGAMAL_CT_LEN: usize = 2 * G1_LEN;

/// All ciphertexts attached to one confidential transfer (stage 1 layout).
///
/// Per limb: one shared commitment, a handle for the sender and one for the receiver, an issuer
/// ElGamal ciphertext, and (if the payment names an auditor) an auditor ElGamal ciphertext.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferCiphertexts {
    /// Shared per-limb commitments `C_i`.
    pub commitments: [G1Point; AMOUNT_LIMBS],
    /// Sender handles `D_s,i = r_i * P_sender`.
    pub sender_handles: [G1Point; AMOUNT_LIMBS],
    /// Receiver handles `D_r,i = r_i * P_receiver`.
    pub receiver_handles: [G1Point; AMOUNT_LIMBS],
    /// Issuer channel, independent randomness per limb.
    pub issuer: [ElGamalCt; AMOUNT_LIMBS],
    /// Auditor channel, present iff the payment names an auditor (SPEC.md section 14).
    pub auditor: Option<[ElGamalCt; AMOUNT_LIMBS]>,
}

/// Wire length of [`TransferCiphertexts`] without an auditor channel.
pub const TRANSFER_CT_LEN_NO_AUDITOR: usize = AMOUNT_LIMBS * (3 * G1_LEN + ELGAMAL_CT_LEN);
/// Wire length of [`TransferCiphertexts`] with an auditor channel.
pub const TRANSFER_CT_LEN_WITH_AUDITOR: usize =
    TRANSFER_CT_LEN_NO_AUDITOR + AMOUNT_LIMBS * ELGAMAL_CT_LEN;

fn take_point(buf: &[u8], off: &mut usize) -> Result<G1Point, CryptoError> {
    let end = *off + G1_LEN;
    let p = G1Point::from_slice_wellformed(buf.get(*off..end).ok_or(CryptoError::BadLength)?)?;
    *off = end;
    Ok(p)
}

impl TransferCiphertexts {
    /// Parse the canonical wire form. Field order: all `commitments`, all `sender_handles`,
    /// all `receiver_handles`, all `issuer` (`e1` then `e2` per limb), then all `auditor`
    /// if present. Length must match exactly; there is no trailing data.
    pub fn from_wire(buf: &[u8]) -> Result<Self, CryptoError> {
        let with_auditor = match buf.len() {
            TRANSFER_CT_LEN_NO_AUDITOR => false,
            TRANSFER_CT_LEN_WITH_AUDITOR => true,
            _ => return Err(CryptoError::BadLength),
        };
        let mut off = 0usize;
        let mut commitments = [G1Point::IDENTITY; AMOUNT_LIMBS];
        let mut sender_handles = [G1Point::IDENTITY; AMOUNT_LIMBS];
        let mut receiver_handles = [G1Point::IDENTITY; AMOUNT_LIMBS];
        let mut issuer = [ElGamalCt {
            e1: G1Point::IDENTITY,
            e2: G1Point::IDENTITY,
        }; AMOUNT_LIMBS];
        for p in commitments.iter_mut() {
            *p = take_point(buf, &mut off)?;
        }
        for p in sender_handles.iter_mut() {
            *p = take_point(buf, &mut off)?;
        }
        for p in receiver_handles.iter_mut() {
            *p = take_point(buf, &mut off)?;
        }
        for ct in issuer.iter_mut() {
            ct.e1 = take_point(buf, &mut off)?;
            ct.e2 = take_point(buf, &mut off)?;
        }
        let auditor = if with_auditor {
            let mut a = [ElGamalCt {
                e1: G1Point::IDENTITY,
                e2: G1Point::IDENTITY,
            }; AMOUNT_LIMBS];
            for ct in a.iter_mut() {
                ct.e1 = take_point(buf, &mut off)?;
                ct.e2 = take_point(buf, &mut off)?;
            }
            Some(a)
        } else {
            None
        };
        debug_assert_eq!(off, buf.len());
        Ok(TransferCiphertexts {
            commitments,
            sender_handles,
            receiver_handles,
            issuer,
            auditor,
        })
    }
}

/// How range and policy validity of hidden amounts is established (CRYPTO-SPEC.md section 9).
///
/// Transitions are a one-way ratchet toward more cryptographic assurance; see
/// [`RangeMode::can_transition_to`]. `Paused` is orthogonal and lives in contract config.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum RangeMode {
    /// Stage 1: the issuer co-signature attests range, balance sufficiency and policy.
    IssuerAttested = 0,
    /// Stage 2a: range proofs are required AND the issuer still co-signs (defence in depth).
    ProofAndIssuer = 1,
    /// Stage 2b: range proofs only; issuer co-signature no longer required for validity.
    ProofOnly = 2,
}

impl RangeMode {
    /// A mode may stay the same or move to a strictly stronger one, never back.
    pub fn can_transition_to(self, next: RangeMode) -> bool {
        next >= self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_lengths() {
        // 4 limbs * (3 points + one ElGamal ct of 2 points) * 64 B = 4 * 5 * 64
        assert_eq!(TRANSFER_CT_LEN_NO_AUDITOR, 1280);
        assert_eq!(TRANSFER_CT_LEN_WITH_AUDITOR, 1280 + 512);
    }

    #[test]
    fn parse_all_identity_and_reject_bad_len() {
        let zeros = [0u8; TRANSFER_CT_LEN_WITH_AUDITOR];
        assert!(TransferCiphertexts::from_wire(&zeros)
            .unwrap()
            .auditor
            .is_some());
        assert!(
            TransferCiphertexts::from_wire(&zeros[..TRANSFER_CT_LEN_NO_AUDITOR])
                .unwrap()
                .auditor
                .is_none()
        );
        assert_eq!(
            TransferCiphertexts::from_wire(&zeros[..TRANSFER_CT_LEN_NO_AUDITOR + 1]),
            Err(CryptoError::BadLength)
        );
        let mut bad = zeros;
        bad[0] = 0x80;
        assert_eq!(
            TransferCiphertexts::from_wire(&bad),
            Err(CryptoError::BadPointFlags)
        );
    }

    #[test]
    fn range_mode_ratchet() {
        use RangeMode::*;
        assert!(IssuerAttested.can_transition_to(ProofAndIssuer));
        assert!(ProofAndIssuer.can_transition_to(ProofOnly));
        assert!(!ProofOnly.can_transition_to(ProofAndIssuer));
        assert!(!ProofAndIssuer.can_transition_to(IssuerAttested));
        assert!(IssuerAttested.can_transition_to(IssuerAttested));
    }
}
