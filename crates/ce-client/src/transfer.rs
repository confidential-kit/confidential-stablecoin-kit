// SPDX-License-Identifier: Apache-2.0
//! Transfer ciphertexts, the transfer-validity prover (CE-016, CE-017, CE-018) and decryption.
//!
//! DEMO-ONLY. Amounts are encrypted from the public; visible to the issuer; not zero-knowledge
//! (G-ZK). A payment that names an auditor carries one more copy, which that auditor can read
//! (SPEC.md section 14). The proof shows every channel encrypts the same limb values; it does not prove range
//! or affordability (the issuer checks those before co-signing).

use ark_bn254::{Fr, G1Affine, G1Projective};
use ark_ec::AffineRepr;
use sik_ce_crypto::domain::DomainTag;
use sik_ce_crypto::encoding::G1Point;
use sik_ce_crypto::limbs::{join_limbs, split_u64, AMOUNT_LIMBS, LIMB_BITS};
use sik_ce_crypto::params::GEN_H;
use sik_ce_crypto::sigma::{
    transfer_challenges, TransferContext, TransferValidityStatement, RESPONSES_PER_LIMB,
    RESPONSES_PER_LIMB_AUDITED, TRANSFER_PROOF_LEN_AUDITED,
};
use sik_ce_crypto::types::{ElGamalCt, TransferCiphertexts, TRANSFER_CT_LEN_WITH_AUDITOR};
use sik_ce_crypto::CryptoError;

use crate::bsgs::Bsgs;
use crate::keys::{AuditorKey, HolderKey, IssuerKey};
use crate::native::{fr_from, fr_to, g1_from, g1p_to, NativeBackend};
use crate::rng::{hedged_nonce, random_fr};

/// Canonical wire bytes of a bundle, with the auditor copy last if there is one (SPEC.md 3.2).
pub fn ciphertexts_to_wire(c: &TransferCiphertexts) -> Vec<u8> {
    let mut out = Vec::with_capacity(TRANSFER_CT_LEN_WITH_AUDITOR);
    for p in c
        .commitments
        .iter()
        .chain(&c.sender_handles)
        .chain(&c.receiver_handles)
    {
        out.extend_from_slice(&p.to_be_bytes());
    }
    for ct in &c.issuer {
        out.extend_from_slice(&ct.e1.to_be_bytes());
        out.extend_from_slice(&ct.e2.to_be_bytes());
    }
    if let Some(a) = &c.auditor {
        for ct in a {
            out.extend_from_slice(&ct.e1.to_be_bytes());
            out.extend_from_slice(&ct.e2.to_be_bytes());
        }
    }
    out
}

/// Output of [`prove_transfer`] and [`prove_transfer_audited`].
#[derive(Clone, Debug)]
pub struct ProvenTransfer {
    /// The ciphertext bundle.
    pub ciphertexts: TransferCiphertexts,
    /// Its canonical wire bytes (1,280 B, or 1,792 B with an auditor copy).
    pub ciphertexts_wire: Vec<u8>,
    /// The context hash the proof is bound to (computed by the caller's closure).
    pub context_hash: [u8; 32],
    /// The proof (1,664 B, or 2,304 B with an auditor copy).
    pub proof: Vec<u8>,
}

/// Maps canonical bundle bytes to the 32-byte context hash.
pub type ContextFn<'a> = &'a dyn Fn(&[u8]) -> Result<[u8; 32], CryptoError>;

/// Encrypt `amount` to sender, receiver and issuer, and prove the copies are consistent.
///
/// `context_for_bundle` receives the canonical bundle bytes and returns the context hash
/// (SPEC.md section 7); the proof transcript absorbs that hash (rule T3).
pub fn prove_transfer(
    context_for_bundle: ContextFn<'_>,
    sender_key: &G1Point,
    receiver_key: &G1Point,
    issuer_key: &G1Point,
    amount: u64,
) -> Result<ProvenTransfer, CryptoError> {
    prove(
        context_for_bundle,
        sender_key,
        receiver_key,
        issuer_key,
        None,
        amount,
    )
}

/// As [`prove_transfer`], with one more encrypted copy of the amount for `auditor_key`
/// (SPEC.md 14.3).
pub fn prove_transfer_audited(
    context_for_bundle: ContextFn<'_>,
    sender_key: &G1Point,
    receiver_key: &G1Point,
    issuer_key: &G1Point,
    auditor_key: &G1Point,
    amount: u64,
) -> Result<ProvenTransfer, CryptoError> {
    prove(
        context_for_bundle,
        sender_key,
        receiver_key,
        issuer_key,
        Some(auditor_key),
        amount,
    )
}

fn prove(
    context_for_bundle: ContextFn<'_>,
    sender_key: &G1Point,
    receiver_key: &G1Point,
    issuer_key: &G1Point,
    auditor_key: Option<&G1Point>,
    amount: u64,
) -> Result<ProvenTransfer, CryptoError> {
    let g = G1Affine::generator();
    let h = g1_from(&GEN_H)?;
    let ps = g1_from(sender_key)?;
    let pr = g1_from(receiver_key)?;
    let pi = g1_from(issuer_key)?;
    let pa = auditor_key.map(g1_from).transpose()?;
    for k in [ps, pr, pi].into_iter().chain(pa) {
        if k.is_zero() {
            return Err(CryptoError::IdentityNotAllowed);
        }
    }
    let limbs = split_u64(amount);
    let mut v = [Fr::from(0u64); AMOUNT_LIMBS];
    let mut r = [Fr::from(0u64); AMOUNT_LIMBS];
    let mut rho = [Fr::from(0u64); AMOUNT_LIMBS];
    let mut sig = [Fr::from(0u64); AMOUNT_LIMBS];
    let empty = [ElGamalCt {
        e1: G1Point::IDENTITY,
        e2: G1Point::IDENTITY,
    }; AMOUNT_LIMBS];
    let mut copy = empty;
    let mut cts = TransferCiphertexts {
        commitments: [G1Point::IDENTITY; AMOUNT_LIMBS],
        sender_handles: [G1Point::IDENTITY; AMOUNT_LIMBS],
        receiver_handles: [G1Point::IDENTITY; AMOUNT_LIMBS],
        issuer: empty,
        auditor: None,
    };
    for i in 0..AMOUNT_LIMBS {
        // Rule N2: fresh CSPRNG randomness per limb and per channel.
        v[i] = Fr::from(limbs[i] as u64);
        r[i] = random_fr();
        rho[i] = random_fr();
        cts.commitments[i] = g1p_to(&(g * v[i] + h * r[i]));
        cts.sender_handles[i] = g1p_to(&(ps * r[i]));
        cts.receiver_handles[i] = g1p_to(&(pr * r[i]));
        cts.issuer[i] = ElGamalCt {
            e1: g1p_to(&(g * rho[i])),
            e2: g1p_to(&(g * v[i] + pi * rho[i])),
        };
        if let Some(pa) = pa {
            sig[i] = random_fr();
            copy[i] = ElGamalCt {
                e1: g1p_to(&(g * sig[i])),
                e2: g1p_to(&(g * v[i] + pa * sig[i])),
            };
        }
    }
    cts.auditor = pa.map(|_| copy);
    let wire = ciphertexts_to_wire(&cts);
    let context_hash = context_for_bundle(&wire)?;
    let st = TransferValidityStatement {
        context: TransferContext {
            context_hash: &context_hash,
            sender_key,
            receiver_key,
            issuer_key,
            auditor_key,
        },
        ciphertexts: &cts,
    };

    // Hedged nonces over (witness, statement bytes).
    let mut stmt = Vec::with_capacity(32 + 4 * 64 + wire.len());
    stmt.extend_from_slice(&context_hash);
    stmt.extend_from_slice(&sender_key.to_be_bytes());
    stmt.extend_from_slice(&receiver_key.to_be_bytes());
    stmt.extend_from_slice(&issuer_key.to_be_bytes());
    if let Some(k) = auditor_key {
        stmt.extend_from_slice(&k.to_be_bytes());
    }
    stmt.extend_from_slice(&wire);
    // Wire order (SPEC.md 3.3): all commitments `A_j` limb by limb, then all responses. The
    // auditor's equations and response come last within each limb.
    let mut proof = Vec::with_capacity(TRANSFER_PROOF_LEN_AUDITED);
    let mut k = [[Fr::from(0u64); RESPONSES_PER_LIMB_AUDITED]; AMOUNT_LIMBS];
    for i in 0..AMOUNT_LIMBS {
        let mut wit = Vec::with_capacity(129);
        wit.push(i as u8);
        for x in [v[i], r[i], rho[i]] {
            wit.extend_from_slice(&fr_to(&x).to_be_bytes());
        }
        if pa.is_some() {
            wit.extend_from_slice(&fr_to(&sig[i]).to_be_bytes());
        }
        let nonce = |label: &[u8]| hedged_nonce(DomainTag::TransferValidity, label, &wit, &stmt);
        let [kv, kr, krho] = [b"kv" as &[u8], b"kr", b"krho"].map(nonce);
        let mut a = vec![
            g * kv + h * kr,
            ps * kr,
            pr * kr,
            g * krho,
            g * kv + pi * krho,
        ];
        k[i][..3].copy_from_slice(&[kv, kr, krho]);
        if let Some(pa) = pa {
            let ksig = nonce(b"ksig");
            k[i][3] = ksig;
            a.extend([g * ksig, g * kv + pa * ksig]);
        }
        for p in &a {
            proof.extend_from_slice(&g1p_to(p).to_be_bytes());
        }
    }
    let (e, _) = transfer_challenges(&NativeBackend, &st, &proof, None)?;
    let e = fr_from(&e);
    let responses = match pa {
        Some(_) => RESPONSES_PER_LIMB_AUDITED,
        None => RESPONSES_PER_LIMB,
    };
    for i in 0..AMOUNT_LIMBS {
        let witness = [v[i], r[i], rho[i], sig[i]];
        for (k, x) in k[i].iter().zip(&witness).take(responses) {
            proof.extend_from_slice(&fr_to(&(*k + e * x)).to_be_bytes());
        }
    }
    Ok(ProvenTransfer {
        ciphertexts: cts,
        ciphertexts_wire: wire,
        context_hash,
        proof,
    })
}

/// Which twisted handle a holder decrypts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Uses `Ds_i`.
    Sender,
    /// Uses `Dr_i`.
    Receiver,
}

/// Decrypt a transfer's four limbs with a holder key (`C_i - s*D_i = v_i*G`, BSGS).
/// Returns `None` if a limb is outside `[0, 2^16)` (a malformed or dishonest transfer).
pub fn holder_decrypt_transfer(
    key: &HolderKey,
    cts: &TransferCiphertexts,
    side: Side,
    table: &Bsgs,
) -> Result<Option<u64>, CryptoError> {
    let mut limbs = [0u16; AMOUNT_LIMBS];
    #[allow(clippy::needless_range_loop)]
    for i in 0..AMOUNT_LIMBS {
        let d = match side {
            Side::Sender => &cts.sender_handles[i],
            Side::Receiver => &cts.receiver_handles[i],
        };
        let vg: G1Projective =
            G1Projective::from(g1_from(&cts.commitments[i])?) - key.mul_handle(d)?;
        match table.solve(&vg) {
            Some(x) if x < (1u64 << LIMB_BITS) => limbs[i] = x as u16,
            _ => return Ok(None),
        }
    }
    Ok(Some(join_limbs(&limbs)))
}

/// Per-limb result of the issuer's decryption of its channel.
pub fn issuer_decrypt_limbs(
    key: &IssuerKey,
    cts: &TransferCiphertexts,
    table: &Bsgs,
) -> Result<[Option<u64>; AMOUNT_LIMBS], CryptoError> {
    elgamal_limbs(&cts.issuer, |e1| key.mul_e1(e1), table)
}

/// `E2 - x*E1 = v*G` per limb, solved with the table; `mul_e1` computes `x*E1`.
fn elgamal_limbs(
    channel: &[ElGamalCt; AMOUNT_LIMBS],
    mul_e1: impl Fn(&G1Point) -> Result<G1Projective, CryptoError>,
    table: &Bsgs,
) -> Result<[Option<u64>; AMOUNT_LIMBS], CryptoError> {
    let mut out = [None; AMOUNT_LIMBS];
    for (o, ct) in out.iter_mut().zip(channel) {
        let vg = G1Projective::from(g1_from(&ct.e2)?) - mul_e1(&ct.e1)?;
        *o = table.solve(&vg);
    }
    Ok(out)
}

/// Decrypt the auditor copy of a transfer. `Ok(None)`: wrong key, or a part of the amount is out
/// of range (SPEC.md 14.6). `Err(FeatureUnsupported)`: the transfer carries no auditor copy.
pub fn auditor_decrypt_transfer(
    key: &AuditorKey,
    cts: &TransferCiphertexts,
    table: &Bsgs,
) -> Result<Option<u64>, CryptoError> {
    let copy = cts
        .auditor
        .as_ref()
        .ok_or(CryptoError::FeatureUnsupported)?;
    let found = elgamal_limbs(copy, |e1| key.mul_e1(e1), table)?;
    let mut limbs = [0u16; AMOUNT_LIMBS];
    for (l, x) in limbs.iter_mut().zip(found) {
        match x.and_then(|x| u16::try_from(x).ok()) {
            Some(x) => *l = x,
            None => return Ok(None),
        }
    }
    Ok(Some(join_limbs(&limbs)))
}

/// Check a holder's claimed balance `b` against an on-chain twisted ciphertext `C || D`:
/// `C - s*D == b*G`. This is how a holder confirms a balance reconstructed from events.
pub fn holder_check_balance(
    key: &HolderKey,
    c: &G1Point,
    d: &G1Point,
    b: u64,
) -> Result<bool, CryptoError> {
    let lhs = G1Projective::from(g1_from(c)?) - key.mul_handle(d)?;
    let rhs = G1Affine::generator() * Fr::from(b);
    Ok(lhs == rhs)
}

/// Decrypt a pending limb accumulator (`C - s*D`) with values up to `2^bits`.
pub fn holder_decrypt_point(
    key: &HolderKey,
    c: &G1Point,
    d: &G1Point,
    table: &Bsgs,
) -> Result<Option<u64>, CryptoError> {
    let lhs = G1Projective::from(g1_from(c)?) - key.mul_handle(d)?;
    Ok(table.solve(&lhs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sik_ce_crypto::sigma::verify_transfer_validity;

    fn ctx_fn(wire: &[u8]) -> Result<[u8; 32], CryptoError> {
        use sik_ce_crypto::backend::HashBackend;
        NativeBackend.sha256(&[b"test-context", wire])
    }

    fn setup() -> (HolderKey, HolderKey, IssuerKey) {
        (
            HolderKey::generate(),
            HolderKey::generate(),
            IssuerKey::generate(),
        )
    }

    #[test]
    fn prove_verify_decrypt_roundtrip() {
        let (s, r, i) = setup();
        let amount = 0x0001_2345_6789_abcd_u64;
        let pt = prove_transfer(&ctx_fn, &s.public(), &r.public(), &i.public(), amount).unwrap();
        assert_eq!(pt.ciphertexts_wire.len(), 1280);
        assert_eq!(pt.proof.len(), 1664);
        let (sk, rk, ik) = (s.public(), r.public(), i.public());
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &pt.context_hash,
                sender_key: &sk,
                receiver_key: &rk,
                issuer_key: &ik,
                auditor_key: None,
            },
            ciphertexts: &pt.ciphertexts,
        };
        assert_eq!(
            verify_transfer_validity(&NativeBackend, &st, &pt.proof),
            Ok(())
        );
        let t = Bsgs::new(16);
        assert_eq!(
            holder_decrypt_transfer(&r, &pt.ciphertexts, Side::Receiver, &t).unwrap(),
            Some(amount)
        );
        assert_eq!(
            holder_decrypt_transfer(&s, &pt.ciphertexts, Side::Sender, &t).unwrap(),
            Some(amount)
        );
        // the receiver's key does not open the sender handle
        assert_eq!(
            holder_decrypt_transfer(&r, &pt.ciphertexts, Side::Sender, &t).unwrap(),
            None
        );
        let limbs = issuer_decrypt_limbs(&i, &pt.ciphertexts, &t).unwrap();
        let want = split_u64(amount);
        for k in 0..4 {
            assert_eq!(limbs[k], Some(want[k] as u64));
        }
    }

    #[test]
    fn every_proof_byte_flip_is_rejected_sampled() {
        let (s, r, i) = setup();
        let pt = prove_transfer(&ctx_fn, &s.public(), &r.public(), &i.public(), 42).unwrap();
        let (sk, rk, ik) = (s.public(), r.public(), i.public());
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &pt.context_hash,
                sender_key: &sk,
                receiver_key: &rk,
                issuer_key: &ik,
                auditor_key: None,
            },
            ciphertexts: &pt.ciphertexts,
        };
        // Every 7th byte (full sweep is CE-034); each flip must fail closed.
        for pos in (0..pt.proof.len()).step_by(7) {
            let mut p = pt.proof.clone();
            p[pos] ^= 0x01;
            assert!(
                verify_transfer_validity(&NativeBackend, &st, &p).is_err(),
                "pos {pos}"
            );
        }
    }

    #[test]
    fn wrong_context_or_swapped_receiver_is_rejected() {
        let (s, r, i) = setup();
        let pt = prove_transfer(&ctx_fn, &s.public(), &r.public(), &i.public(), 7).unwrap();
        let (sk, rk, ik) = (s.public(), r.public(), i.public());
        let other_ctx = [9u8; 32];
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &other_ctx,
                sender_key: &sk,
                receiver_key: &rk,
                issuer_key: &ik,
                auditor_key: None,
            },
            ciphertexts: &pt.ciphertexts,
        };
        assert_eq!(
            verify_transfer_validity(&NativeBackend, &st, &pt.proof),
            Err(CryptoError::ProofInvalid)
        );
        let mallory = HolderKey::generate().public();
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &pt.context_hash,
                sender_key: &sk,
                receiver_key: &mallory,
                issuer_key: &ik,
                auditor_key: None,
            },
            ciphertexts: &pt.ciphertexts,
        };
        assert_eq!(
            verify_transfer_validity(&NativeBackend, &st, &pt.proof),
            Err(CryptoError::ProofInvalid)
        );
    }

    /// A sender who encrypts a different amount to the issuer than to the receiver cannot make
    /// a passing proof with the honest prover (the issuer channel is rebuilt here).
    #[test]
    fn inconsistent_issuer_channel_is_rejected() {
        let (s, r, i) = setup();
        let mut pt = prove_transfer(&ctx_fn, &s.public(), &r.public(), &i.public(), 500).unwrap();
        let g = G1Affine::generator();
        let pi = g1_from(&i.public()).unwrap();
        let rho = random_fr();
        pt.ciphertexts.issuer[0] = ElGamalCt {
            e1: g1p_to(&(g * rho)),
            e2: g1p_to(&(g * Fr::from(1u64) + pi * rho)),
        };
        let (sk, rk, ik) = (s.public(), r.public(), i.public());
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &pt.context_hash,
                sender_key: &sk,
                receiver_key: &rk,
                issuer_key: &ik,
                auditor_key: None,
            },
            ciphertexts: &pt.ciphertexts,
        };
        assert_eq!(
            verify_transfer_validity(&NativeBackend, &st, &pt.proof),
            Err(CryptoError::ProofInvalid)
        );
    }

    #[test]
    fn balance_check() {
        let k = HolderKey::generate();
        let g = G1Affine::generator();
        let h = g1_from(&GEN_H).unwrap();
        let p = g1_from(&k.public()).unwrap();
        let r = random_fr();
        let b = 123_456_789_012u64;
        let c = g1p_to(&(g * Fr::from(b) + h * r));
        let d = g1p_to(&(p * r));
        assert!(holder_check_balance(&k, &c, &d, b).unwrap());
        assert!(!holder_check_balance(&k, &c, &d, b + 1).unwrap());
    }
}
