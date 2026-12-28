// SPDX-License-Identifier: Apache-2.0
//! The issuer's check before it co-signs a transfer (CRYPTO-SPEC.md section 8, SPEC.md 7).
//!
//! Reference logic only (CE-032 subset). The issuer runs it on its own infrastructure; this
//! repository hosts nothing (G-LEGAL). Steps: recompute the context hash from the bytes shown,
//! re-verify the sigma proof with the same verifier the contract runs, decrypt the issuer
//! channel, require every limb in `[0, 2^16)`, require the sender's shadow balance to cover the
//! amount. Only if every step passes does the issuer sign the context hash.

use sik_ce_crypto::encoding::G1Point;
use sik_ce_crypto::limbs::{AMOUNT_LIMBS, LIMB_BITS};
use sik_ce_crypto::sigma::{verify_transfer_validity, TransferContext, TransferValidityStatement};
use sik_ce_crypto::types::TransferCiphertexts;
use sik_ce_crypto::CryptoError;

use crate::bsgs::Bsgs;
use crate::keys::IssuerKey;
use crate::native::NativeBackend;
use crate::transfer::issuer_decrypt_limbs;

/// Outcome of the issuer's check. `approve` is true only if every check passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerDecision {
    /// Sigma proof verified natively.
    pub proof_ok: bool,
    /// Decrypted issuer-channel limbs (`None` = outside the BSGS table, i.e. not a 16-bit limb).
    pub limbs: [Option<u64>; AMOUNT_LIMBS],
    /// Every limb in `[0, 2^16)`.
    pub limbs_in_range: bool,
    /// Amount, if every limb decrypted in range.
    pub amount: Option<u64>,
    /// Sender shadow balance before the transfer.
    pub sender_shadow_balance: u64,
    /// `amount <= sender_shadow_balance`.
    pub sufficient: bool,
    /// Sign or refuse.
    pub approve: bool,
    /// Human-readable reasons for a refusal.
    pub reasons: Vec<String>,
}

/// Run the issuer's checks for a transfer without an auditor.
#[allow(clippy::too_many_arguments)]
pub fn check_transfer(
    issuer: &IssuerKey,
    context_hash: &[u8; 32],
    sender_key: &G1Point,
    receiver_key: &G1Point,
    cts: &TransferCiphertexts,
    proof: &[u8],
    sender_shadow_balance: u64,
    table: &Bsgs,
) -> Result<IssuerDecision, CryptoError> {
    check_transfer_audited(
        issuer,
        context_hash,
        sender_key,
        receiver_key,
        cts,
        proof,
        sender_shadow_balance,
        table,
        None,
    )
}

/// As [`check_transfer`], for a transfer that may name an auditor. `auditor_key` is the key the
/// contract holds for that auditor. A key without an auditor copy, or a copy without a key, is a
/// refusal (`proof_ok = false`).
#[allow(clippy::too_many_arguments)]
pub fn check_transfer_audited(
    issuer: &IssuerKey,
    context_hash: &[u8; 32],
    sender_key: &G1Point,
    receiver_key: &G1Point,
    cts: &TransferCiphertexts,
    proof: &[u8],
    sender_shadow_balance: u64,
    table: &Bsgs,
    auditor_key: Option<&G1Point>,
) -> Result<IssuerDecision, CryptoError> {
    let ik = issuer.public();
    let st = TransferValidityStatement {
        context: TransferContext {
            context_hash,
            sender_key,
            receiver_key,
            issuer_key: &ik,
            auditor_key,
        },
        ciphertexts: cts,
    };
    let mut reasons = Vec::new();
    let proof_ok = match verify_transfer_validity(&NativeBackend, &st, proof) {
        Ok(()) => true,
        Err(e) => {
            reasons.push(format!("sigma proof rejected: {e:?}"));
            false
        }
    };
    let limbs = issuer_decrypt_limbs(issuer, cts, table)?;
    let limbs_in_range = limbs
        .iter()
        .all(|l| matches!(l, Some(x) if *x < (1u64 << LIMB_BITS)));
    if !limbs_in_range {
        reasons.push("a limb is outside [0, 2^16)".into());
    }
    let amount = if limbs_in_range {
        let mut a = 0u64;
        for (i, l) in limbs.iter().enumerate() {
            a |= l.unwrap_or(0) << (LIMB_BITS as usize * i);
        }
        Some(a)
    } else {
        None
    };
    let sufficient = matches!(amount, Some(a) if a <= sender_shadow_balance);
    if amount.is_some() && !sufficient {
        reasons.push("sender shadow balance does not cover the amount".into());
    }
    if amount == Some(0) {
        reasons.push("zero-amount transfer refused by policy".into());
    }
    let approve = proof_ok && limbs_in_range && sufficient && amount != Some(0);
    Ok(IssuerDecision {
        proof_ok,
        limbs,
        limbs_in_range,
        amount,
        sender_shadow_balance,
        sufficient,
        approve,
        reasons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::HolderKey;
    use crate::transfer::prove_transfer;

    #[test]
    fn approves_affordable_and_refuses_unaffordable_or_tampered() {
        let (s, r, i) = (
            HolderKey::generate(),
            HolderKey::generate(),
            IssuerKey::generate(),
        );
        let ctx = |_: &[u8]| Ok([3u8; 32]);
        let pt = prove_transfer(&ctx, &s.public(), &r.public(), &i.public(), 70_000).unwrap();
        let t = Bsgs::new(16);
        let ok = check_transfer(
            &i,
            &pt.context_hash,
            &s.public(),
            &r.public(),
            &pt.ciphertexts,
            &pt.proof,
            100_000,
            &t,
        )
        .unwrap();
        assert!(ok.approve, "{ok:?}");
        assert_eq!(ok.amount, Some(70_000));
        let poor = check_transfer(
            &i,
            &pt.context_hash,
            &s.public(),
            &r.public(),
            &pt.ciphertexts,
            &pt.proof,
            69_999,
            &t,
        )
        .unwrap();
        assert!(!poor.approve && !poor.sufficient);
        let mut bad = pt.proof.clone();
        bad[1663] ^= 1;
        let tampered = check_transfer(
            &i,
            &pt.context_hash,
            &s.public(),
            &r.public(),
            &pt.ciphertexts,
            &bad,
            100_000,
            &t,
        )
        .unwrap();
        assert!(!tampered.approve && !tampered.proof_ok);
    }
}
