// SPDX-License-Identifier: Apache-2.0
//! CSK-006, security review S3: the issuer refuses a payment with a limb of 65,536 or more, even
//! though its proof is valid. DEMO-ONLY.
//!
//! In stage 1 the proof says that every copy holds the same limb values. It does not say that a
//! limb is below 2^16 (CRYPTO-SPEC.md 6.2: "Soundness does not imply range"), so the contract's
//! verifier accepts such a payment. Only the issuer's check stops it (CRYPTO-SPEC.md 8). These
//! tests hold both halves of that statement in place. Bug class: C5 (range line of the
//! statement). Keys are random and made here (G-SECRETS).

// Test helpers outside `#[test]` functions may unwrap too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use ark_bn254::{Fr, G1Affine};
use ark_ec::AffineRepr;
use sik_ce_client::bsgs::Bsgs;
use sik_ce_client::issuer::{check_transfer_audited, IssuerDecision};
use sik_ce_client::keys::{AuditorKey, HolderKey, IssuerKey};
use sik_ce_client::native::{fr_from, fr_to, g1_from, g1p_to};
use sik_ce_client::rng::random_fr;
use sik_ce_client::transfer::{auditor_decrypt_transfer, ciphertexts_to_wire};
use sik_ce_client::NativeBackend;
use sik_ce_crypto::backend::HashBackend;
use sik_ce_crypto::encoding::G1Point;
use sik_ce_crypto::params::GEN_H;
use sik_ce_crypto::sigma::{
    transfer_challenges, verify_transfer_validity, TransferContext, TransferValidityStatement,
};
use sik_ce_crypto::types::{ElGamalCt, TransferCiphertexts};
use sik_ce_crypto::CryptoError;

const LIMBS: usize = 4;
const LIMB_BOUND: u64 = 1 << 16;

struct Parties {
    s: HolderKey,
    r: HolderKey,
    i: IssuerKey,
    a: AuditorKey,
}

struct Payment {
    cts: TransferCiphertexts,
    context_hash: [u8; 32],
    proof: Vec<u8>,
}

impl Parties {
    fn new() -> Self {
        Parties {
            s: HolderKey::generate(),
            r: HolderKey::generate(),
            i: IssuerKey::generate(),
            a: AuditorKey::generate(),
        }
    }

    /// Runs `f` on the statement the contract verifies for this payment.
    fn statement<T>(
        &self,
        cts: &TransferCiphertexts,
        context_hash: &[u8; 32],
        f: impl FnOnce(&TransferValidityStatement<'_>) -> T,
    ) -> T {
        let auditor = self.a.public();
        f(&TransferValidityStatement {
            context: TransferContext {
                context_hash,
                sender_key: &self.s.public(),
                receiver_key: &self.r.public(),
                issuer_key: &self.i.public(),
                auditor_key: cts.auditor.is_some().then_some(&auditor),
            },
            ciphertexts: cts,
        })
    }

    /// The verifier the contract runs.
    fn chain_verdict(&self, p: &Payment) -> Result<(), CryptoError> {
        self.statement(&p.cts, &p.context_hash, |st| {
            verify_transfer_validity(&NativeBackend, st, &p.proof)
        })
    }

    /// The issuer's check. The balance is the largest there is, so it is never the reason.
    fn issuer_check(&self, p: &Payment, table: &Bsgs) -> IssuerDecision {
        let auditor = self.a.public();
        check_transfer_audited(
            &self.i,
            &p.context_hash,
            &self.s.public(),
            &self.r.public(),
            &p.cts,
            &p.proof,
            u64::MAX,
            table,
            p.cts.auditor.is_some().then_some(&auditor),
        )
        .expect("a decision, not an error")
    }

    /// CRYPTO-SPEC.md 5.1 and 6.2, run as written on these limb values. Every equation holds.
    fn pay(&self, limbs: [u64; LIMBS], with_auditor: bool) -> Payment {
        let g = G1Affine::generator();
        let on_curve = |p: &G1Point| g1_from(p).unwrap();
        let h = on_curve(&GEN_H);
        let (ps, pr) = (on_curve(&self.s.public()), on_curve(&self.r.public()));
        let (pi, pa) = (on_curve(&self.i.public()), on_curve(&self.a.public()));
        let blank = ElGamalCt {
            e1: G1Point::IDENTITY,
            e2: G1Point::IDENTITY,
        };
        let mut cts = TransferCiphertexts {
            commitments: [G1Point::IDENTITY; LIMBS],
            sender_handles: [G1Point::IDENTITY; LIMBS],
            receiver_handles: [G1Point::IDENTITY; LIMBS],
            issuer: [blank; LIMBS],
            auditor: with_auditor.then_some([blank; LIMBS]),
        };
        let (mut witness, mut nonces, mut proof) = (vec![], vec![], vec![]);
        for (l, limb) in limbs.into_iter().enumerate() {
            let v = Fr::from(limb);
            let [r, rho, sig, kv, kr, krho, ksig] = [(); 7].map(|_| random_fr());
            cts.commitments[l] = g1p_to(&(g * v + h * r));
            cts.sender_handles[l] = g1p_to(&(ps * r));
            cts.receiver_handles[l] = g1p_to(&(pr * r));
            cts.issuer[l] = ElGamalCt {
                e1: g1p_to(&(g * rho)),
                e2: g1p_to(&(g * v + pi * rho)),
            };
            let mut a = vec![
                g * kv + h * kr,
                ps * kr,
                pr * kr,
                g * krho,
                g * kv + pi * krho,
            ];
            let (mut w, mut k) = (vec![v, r, rho], vec![kv, kr, krho]);
            if let Some(copy) = cts.auditor.as_mut() {
                copy[l] = ElGamalCt {
                    e1: g1p_to(&(g * sig)),
                    e2: g1p_to(&(g * v + pa * sig)),
                };
                a.extend([g * ksig, g * kv + pa * ksig]);
                w.push(sig);
                k.push(ksig);
            }
            for x in &a {
                proof.extend_from_slice(&g1p_to(x).to_be_bytes());
            }
            witness.extend(w);
            nonces.extend(k);
        }
        let wire = ciphertexts_to_wire(&cts);
        let context_hash = NativeBackend.sha256(&[b"csk-006-range", &wire]).unwrap();
        let (e, _) = self
            .statement(&cts, &context_hash, |st| {
                transfer_challenges(&NativeBackend, st, &proof, None)
            })
            .unwrap();
        let e = fr_from(&e);
        for (k, w) in nonces.iter().zip(&witness) {
            proof.extend_from_slice(&fr_to(&(*k + e * w)).to_be_bytes());
        }
        Payment {
            cts,
            context_hash,
            proof,
        }
    }
}

fn check_every_limb(with_auditor: bool) {
    let p = Parties::new();
    // 17 bits: the wider table finds the value, so only the range check itself can refuse it.
    let (narrow, wide) = (Bsgs::new(16), Bsgs::new(17));
    for l in 0..LIMBS {
        let what = format!("limb {l}, auditor: {with_auditor}");
        // The largest limb allowed is approved.
        let mut limbs = [1; LIMBS];
        limbs[l] = LIMB_BOUND - 1;
        let good = p.pay(limbs, with_auditor);
        assert_eq!(p.chain_verdict(&good), Ok(()), "{what}");
        for table in [&narrow, &wide] {
            let d = p.issuer_check(&good, table);
            assert!(d.approve && d.limbs_in_range, "{what}: {d:?}");
        }

        for value in [LIMB_BOUND, LIMB_BOUND + 1, LIMB_BOUND + 1_000] {
            limbs[l] = value;
            let bad = p.pay(limbs, with_auditor);
            // The documented stage-1 limit: the proof alone does not stop this.
            assert_eq!(p.chain_verdict(&bad), Ok(()), "{what}, value {value}");
            for (table, seen) in [(&narrow, None), (&wide, Some(value))] {
                let d = p.issuer_check(&bad, table);
                assert!(!d.approve && !d.limbs_in_range, "{what}: {d:?}");
                // Refused for the range, not for the proof.
                assert!(d.proof_ok, "{what}: {d:?}");
                assert_eq!((d.limbs[l], d.amount), (seen, None), "{what}");
                if with_auditor {
                    // The auditor could not have read it either.
                    assert_eq!(auditor_decrypt_transfer(&p.a, &bad.cts, table), Ok(None));
                }
            }
        }
    }
}

#[test]
fn issuer_refuses_an_out_of_range_limb_without_auditor() {
    check_every_limb(false);
}

#[test]
fn issuer_refuses_an_out_of_range_limb_with_auditor() {
    check_every_limb(true);
}
