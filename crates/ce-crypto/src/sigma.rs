// SPDX-License-Identifier: Apache-2.0
//! Stage-1 sigma statements and their verifiers (CRYPTO-SPEC.md section 6).
//!
//! DEMO-ONLY, unaudited (G-CRYPTO). These proofs show that every copy of a transfer amount
//! encrypts the same value; they do NOT prove range or affordability (the issuer co-signature
//! does that in stage 1) and nothing here is described as zero-knowledge (G-ZK).
//!
//! Stage 1 proves, per limb `i` (all AND-composed under one Fiat-Shamir challenge, batched into
//! one MSM by the verifier):
//!
//! ```text
//! C_i      = v_i*G + r_i*H            commitment opens to v_i
//! Ds_i     = r_i*P_sender             sender handle uses the same r_i
//! Dr_i     = r_i*P_receiver           receiver handle uses the same r_i
//! E1_I,i   = rho_i*G ; E2_I,i = v_i*G + rho_i*P_issuer     issuer channel, same v_i
//! E1_A,i   = sigma_i*G ; E2_A,i = v_i*G + sigma_i*P_auditor (auditor channel: not in this
//!                                                            build, CE-025; rejected)
//! ```
//!
//! Verification (one MSM of 45 points): with challenge `e` and batching weights
//! `w_j = omega^j`, check `sum_j w_j * (lhs_j(z) - A_j - e*Y_j) == 0` where `lhs_j(z)` is the
//! response side of equation `j`.
//!
//! The verifier is generic over [`Backend`]: the contract runs it on the Soroban host, the
//! client and issuer tooling run the identical code over arkworks.

use crate::backend::{Backend, FrBackend, G1Backend};
use crate::domain::DomainTag;
use crate::encoding::{G1Point, Scalar, G1_LEN, SCALAR_LEN};
use crate::limbs::AMOUNT_LIMBS;
use crate::params::{GEN_G, GEN_H};
use crate::transcript::{Sha256Transcript, Statement, Transcript};
use crate::types::TransferCiphertexts;
use crate::CryptoError;

/// Protocol version absorbed after the domain tag (rule T12).
pub const SIGMA_VERSION: u32 = 1;
/// Equations per limb without an auditor channel.
pub const EQS_PER_LIMB: usize = 5;
/// Responses per limb without an auditor channel (`z_v, z_r, z_rho`).
pub const RESPONSES_PER_LIMB: usize = 3;
/// Bytes of the commitment part of a transfer proof.
pub const TRANSFER_PROOF_A_LEN: usize = AMOUNT_LIMBS * EQS_PER_LIMB * G1_LEN;
/// Wire length of a stage-1 transfer proof without auditor channel (SPEC.md 3.3): 1,664 B.
pub const TRANSFER_PROOF_LEN: usize =
    TRANSFER_PROOF_A_LEN + AMOUNT_LIMBS * RESPONSES_PER_LIMB * SCALAR_LEN;
/// Number of MSM points in transfer verification: 5 bases + 20 statement points + 20 `A_j`.
pub const TRANSFER_MSM_POINTS: usize = 5 + 2 * AMOUNT_LIMBS * EQS_PER_LIMB;
/// Upper bound kept for callers that size buffers.
pub const TRANSFER_PROOF_MAX_LEN: usize = 4096;
/// Wire length of a key proof of knowledge: `A || z`.
pub const KEY_POK_LEN: usize = G1_LEN + SCALAR_LEN;

/// Everything a prover knows publicly before it creates ciphertexts.
#[derive(Clone, Copy, Debug)]
pub struct TransferContext<'a> {
    /// Hash binding contract id, network id, operation, accounts, versions, epochs, ledger
    /// bound and the ciphertext bundle. Computed by [`crate::context::context_hash`].
    pub context_hash: &'a [u8; 32],
    /// Sender public key `P_sender` (registered).
    pub sender_key: &'a G1Point,
    /// Receiver public key `P_receiver` (registered).
    pub receiver_key: &'a G1Point,
    /// Issuer encryption key `P_issuer` at the bound issuer epoch.
    pub issuer_key: &'a G1Point,
    /// Auditor key at the bound auditor epoch, if any (unsupported in this build).
    pub auditor_key: Option<&'a G1Point>,
}

/// Public inputs of the transfer-validity proof. Every field is absorbed (rule T1/T9).
#[derive(Clone, Copy, Debug)]
pub struct TransferValidityStatement<'a> {
    /// Keys and context.
    pub context: TransferContext<'a>,
    /// The ciphertext bundle being proven.
    pub ciphertexts: &'a TransferCiphertexts,
}

impl Statement for TransferValidityStatement<'_> {
    const FIELDS: &'static [&'static str] = &[
        "context_hash",
        "generator_g",
        "generator_h",
        "sender_key",
        "receiver_key",
        "issuer_key",
        "auditor_key_or_absent",
        "commitments",
        "sender_handles",
        "receiver_handles",
        "issuer_ct",
        "auditor_ct_or_absent",
    ];

    fn absorb(&self, t: &mut dyn Transcript) {
        let c = self.ciphertexts;
        t.begin(DomainTag::TransferValidity, SIGMA_VERSION);
        t.append_bytes("context_hash", self.context.context_hash);
        t.append_point("generator_g", &GEN_G);
        t.append_point("generator_h", &GEN_H);
        t.append_point("sender_key", self.context.sender_key);
        t.append_point("receiver_key", self.context.receiver_key);
        t.append_point("issuer_key", self.context.issuer_key);
        match self.context.auditor_key {
            Some(k) => t.append_point("auditor_key_or_absent", k),
            None => t.append_bytes("auditor_key_or_absent", &[]),
        }
        let pts = |a: &[G1Point; AMOUNT_LIMBS]| a.map(|p| p.to_be_bytes());
        let cm = pts(&c.commitments);
        t.append_parts("commitments", &[&cm[0], &cm[1], &cm[2], &cm[3]]);
        let sh = pts(&c.sender_handles);
        t.append_parts("sender_handles", &[&sh[0], &sh[1], &sh[2], &sh[3]]);
        let rh = pts(&c.receiver_handles);
        t.append_parts("receiver_handles", &[&rh[0], &rh[1], &rh[2], &rh[3]]);
        let is = c
            .issuer
            .map(|ct| (ct.e1.to_be_bytes(), ct.e2.to_be_bytes()));
        t.append_parts(
            "issuer_ct",
            &[
                &is[0].0, &is[0].1, &is[1].0, &is[1].1, &is[2].0, &is[2].1, &is[3].0, &is[3].1,
            ],
        );
        match &c.auditor {
            Some(a) => {
                let au = a.map(|ct| (ct.e1.to_be_bytes(), ct.e2.to_be_bytes()));
                t.append_parts(
                    "auditor_ct_or_absent",
                    &[
                        &au[0].0, &au[0].1, &au[1].0, &au[1].1, &au[2].0, &au[2].1, &au[3].0,
                        &au[3].1,
                    ],
                );
            }
            None => t.append_bytes("auditor_ct_or_absent", &[]),
        }
    }
}

/// Parsed stage-1 transfer proof (SPEC.md 3.3 wire order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferProof {
    /// Per limb: `[A_C, A_Ds, A_Dr, A_E1I, A_E2I]`.
    pub a: [[G1Point; EQS_PER_LIMB]; AMOUNT_LIMBS],
    /// Per limb: `[z_v, z_r, z_rho]`.
    pub z: [[Scalar; RESPONSES_PER_LIMB]; AMOUNT_LIMBS],
}

impl TransferProof {
    /// Parse the canonical wire form; exact length, canonical scalars, well-formed points.
    pub fn from_wire(buf: &[u8]) -> Result<Self, CryptoError> {
        if buf.len() != TRANSFER_PROOF_LEN {
            return Err(CryptoError::BadLength);
        }
        let mut a = [[G1Point::IDENTITY; EQS_PER_LIMB]; AMOUNT_LIMBS];
        let mut z = [[Scalar::ZERO; RESPONSES_PER_LIMB]; AMOUNT_LIMBS];
        let mut off = 0;
        for limb in a.iter_mut() {
            for p in limb.iter_mut() {
                *p = G1Point::from_slice_wellformed(&buf[off..off + G1_LEN])?;
                off += G1_LEN;
            }
        }
        for limb in z.iter_mut() {
            for s in limb.iter_mut() {
                *s = Scalar::from_slice_canonical(&buf[off..off + SCALAR_LEN])?;
                off += SCALAR_LEN;
            }
        }
        Ok(Self { a, z })
    }

    /// Canonical wire bytes.
    pub fn to_wire(&self) -> [u8; TRANSFER_PROOF_LEN] {
        let mut out = [0u8; TRANSFER_PROOF_LEN];
        let mut off = 0;
        for limb in &self.a {
            for p in limb {
                out[off..off + G1_LEN].copy_from_slice(&p.to_be_bytes());
                off += G1_LEN;
            }
        }
        for limb in &self.z {
            for s in limb {
                out[off..off + SCALAR_LEN].copy_from_slice(&s.to_be_bytes());
                off += SCALAR_LEN;
            }
        }
        out
    }
}

/// Reject identity and off-curve points (rule T7).
pub fn check_point<B: G1Backend>(b: &B, p: &G1Point) -> Result<(), CryptoError> {
    if p.is_identity() {
        return Err(CryptoError::IdentityNotAllowed);
    }
    if !b.is_on_curve(p)? {
        return Err(CryptoError::PointNotOnCurve);
    }
    Ok(())
}

fn fadd<B: FrBackend>(b: &B, x: &Scalar, y: &Scalar) -> Result<Scalar, CryptoError> {
    FrBackend::add(b, x, y)
}
fn fmul<B: FrBackend>(b: &B, x: &Scalar, y: &Scalar) -> Result<Scalar, CryptoError> {
    FrBackend::mul(b, x, y)
}
fn fneg<B: FrBackend>(b: &B, x: &Scalar) -> Result<Scalar, CryptoError> {
    FrBackend::sub(b, &Scalar::ZERO, x)
}

/// Transcript for a transfer proof up to and including both challenges `(e, omega)`.
/// Shared by the prover (which needs only `e`) and the verifier.
pub fn transfer_challenges<B: Backend>(
    b: &B,
    st: &TransferValidityStatement<'_>,
    proof_a_bytes: &[u8],
    proof_z_bytes: Option<&[u8]>,
) -> Result<(Scalar, Option<Scalar>), CryptoError> {
    let mut t = Sha256Transcript::new(b);
    st.absorb(&mut t);
    t.append_bytes("proof_commitments", proof_a_bytes);
    let e = t.challenge_scalar("e")?;
    let omega = match proof_z_bytes {
        Some(z) => {
            t.append_bytes("proof_responses", z);
            Some(t.challenge_scalar("omega")?)
        }
        None => None,
    };
    Ok((e, omega))
}

/// Verify a stage-1 transfer-validity proof. On-chain this runs over the Soroban host backend.
pub fn verify_transfer_validity<B: Backend>(
    b: &B,
    st: &TransferValidityStatement<'_>,
    proof: &[u8],
) -> Result<(), CryptoError> {
    let c = st.ciphertexts;
    if st.context.auditor_key.is_some() || c.auditor.is_some() {
        return Err(CryptoError::FeatureUnsupported);
    }
    let pr = TransferProof::from_wire(proof)?;

    let bases = [
        GEN_G,
        GEN_H,
        *st.context.sender_key,
        *st.context.receiver_key,
        *st.context.issuer_key,
    ];
    for p in &bases[2..] {
        check_point(b, p)?;
    }
    for i in 0..AMOUNT_LIMBS {
        for p in [
            c.commitments[i],
            c.sender_handles[i],
            c.receiver_handles[i],
            c.issuer[i].e1,
            c.issuer[i].e2,
        ] {
            check_point(b, &p)?;
        }
        for p in &pr.a[i] {
            check_point(b, p)?;
        }
    }

    let (e, omega) = transfer_challenges(
        b,
        st,
        &proof[..TRANSFER_PROOF_A_LEN],
        Some(&proof[TRANSFER_PROOF_A_LEN..]),
    )?;
    let omega = omega.ok_or(CryptoError::TranscriptIncomplete)?;

    let mut points = [G1Point::IDENTITY; TRANSFER_MSM_POINTS];
    let mut scalars = [Scalar::ZERO; TRANSFER_MSM_POINTS];
    points[..5].copy_from_slice(&bases);
    let (mut sg, mut sh, mut sps, mut spr, mut spi) = (
        Scalar::ZERO,
        Scalar::ZERO,
        Scalar::ZERO,
        Scalar::ZERO,
        Scalar::ZERO,
    );
    let n_eq = AMOUNT_LIMBS * EQS_PER_LIMB;
    let mut w = Scalar::ONE;
    for i in 0..AMOUNT_LIMBS {
        let ys = [
            c.commitments[i],
            c.sender_handles[i],
            c.receiver_handles[i],
            c.issuer[i].e1,
            c.issuer[i].e2,
        ];
        let [zv, zr, zrho] = pr.z[i];
        let mut wk = [Scalar::ZERO; EQS_PER_LIMB];
        for slot in wk.iter_mut() {
            *slot = w;
            w = fmul(b, &w, &omega)?;
        }
        // G: C (z_v), E1 (z_rho), E2 (z_v)
        sg = fadd(b, &sg, &fmul(b, &wk[0], &zv)?)?;
        sg = fadd(b, &sg, &fmul(b, &wk[3], &zrho)?)?;
        sg = fadd(b, &sg, &fmul(b, &wk[4], &zv)?)?;
        // H: C (z_r)
        sh = fadd(b, &sh, &fmul(b, &wk[0], &zr)?)?;
        // P_s: Ds (z_r); P_r: Dr (z_r); P_I: E2 (z_rho)
        sps = fadd(b, &sps, &fmul(b, &wk[1], &zr)?)?;
        spr = fadd(b, &spr, &fmul(b, &wk[2], &zr)?)?;
        spi = fadd(b, &spi, &fmul(b, &wk[4], &zrho)?)?;
        for k in 0..EQS_PER_LIMB {
            let j = EQS_PER_LIMB * i + k;
            points[5 + j] = ys[k];
            scalars[5 + j] = fneg(b, &fmul(b, &wk[k], &e)?)?;
            points[5 + n_eq + j] = pr.a[i][k];
            scalars[5 + n_eq + j] = fneg(b, &wk[k])?;
        }
    }
    scalars[0] = sg;
    scalars[1] = sh;
    scalars[2] = sps;
    scalars[3] = spr;
    scalars[4] = spi;
    let r = b.msm(&points, &scalars)?;
    if r.is_identity() {
        Ok(())
    } else {
        Err(CryptoError::ProofInvalid)
    }
}

/// Public inputs of the key proof of knowledge: knowledge of `u` with `key = u*H`
/// (`u = s^{-1}`, CRYPTO-SPEC.md 6.3).
#[derive(Clone, Copy, Debug)]
pub struct KeyPokStatement<'a> {
    /// Registration context hash (op REGISTER; binds contract, network, account and key).
    pub context_hash: &'a [u8; 32],
    /// The holder key being registered.
    pub key: &'a G1Point,
}

impl Statement for KeyPokStatement<'_> {
    const FIELDS: &'static [&'static str] = &["context_hash", "generator_h", "key"];
    fn absorb(&self, t: &mut dyn Transcript) {
        t.begin(DomainTag::KeyPok, SIGMA_VERSION);
        t.append_bytes("context_hash", self.context_hash);
        t.append_point("generator_h", &GEN_H);
        t.append_point("key", self.key);
    }
}

/// Challenge of a key PoK for commitment bytes `a`.
pub fn key_pok_challenge<B: Backend>(
    b: &B,
    st: &KeyPokStatement<'_>,
    a: &G1Point,
) -> Result<Scalar, CryptoError> {
    let mut t = Sha256Transcript::new(b);
    st.absorb(&mut t);
    t.append_point("pok_commitment", a);
    t.challenge_scalar("e")
}

/// Verify a Schnorr proof of knowledge `A || z` with `z*H == A + e*key`.
pub fn verify_key_pok<B: Backend>(
    b: &B,
    st: &KeyPokStatement<'_>,
    proof: &[u8],
) -> Result<(), CryptoError> {
    if proof.len() != KEY_POK_LEN {
        return Err(CryptoError::BadLength);
    }
    let a = G1Point::from_slice_wellformed(&proof[..G1_LEN])?;
    let z = Scalar::from_slice_canonical(&proof[G1_LEN..])?;
    check_point(b, st.key)?;
    check_point(b, &a)?;
    let e = key_pok_challenge(b, st, &a)?;
    let points = [GEN_H, a, *st.key];
    let scalars = [z, fneg(b, &Scalar::ONE)?, fneg(b, &e)?];
    if b.msm(&points, &scalars)?.is_identity() {
        Ok(())
    } else {
        Err(CryptoError::ProofInvalid)
    }
}

/// Client-side prover interface. Never runs on-chain; never runs remotely by default (witness
/// contains amounts and randomness; see THREAT-MODEL.md "remote proving"). Implemented by
/// `sik-ce-client::prover::NativeProver`.
pub trait TransferProver {
    /// Produce ciphertexts for a transfer of `amount` and write the proof into `proof_out`;
    /// returns the ciphertexts and the proof length. The context hash covers the ciphertexts,
    /// so implementations build the ciphertexts first and take a closure that computes the
    /// context hash from the canonical bundle bytes.
    fn prove_transfer(
        &self,
        context_for_bundle: &dyn Fn(&[u8]) -> [u8; 32],
        sender_key: &G1Point,
        receiver_key: &G1Point,
        issuer_key: &G1Point,
        amount: u64,
        proof_out: &mut [u8],
    ) -> Result<(TransferCiphertexts, usize), CryptoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::UnwiredBackend;
    use crate::transcript::TranscriptRecorder;
    use crate::types::ElGamalCt;

    fn zero_cts() -> TransferCiphertexts {
        let z = G1Point::IDENTITY;
        TransferCiphertexts {
            commitments: [z; 4],
            sender_handles: [z; 4],
            receiver_handles: [z; 4],
            issuer: [ElGamalCt { e1: z, e2: z }; 4],
            auditor: None,
        }
    }

    #[test]
    fn statement_coverage() {
        let z = G1Point::IDENTITY;
        let cts = zero_cts();
        let ctx = [0u8; 32];
        let st = TransferValidityStatement {
            context: TransferContext {
                context_hash: &ctx,
                sender_key: &z,
                receiver_key: &z,
                issuer_key: &z,
                auditor_key: None,
            },
            ciphertexts: &cts,
        };
        let mut r = TranscriptRecorder::default();
        st.absorb(&mut r);
        assert_eq!(r.assert_covers::<TransferValidityStatement>(), Ok(()));
        let k = KeyPokStatement {
            context_hash: &ctx,
            key: &z,
        };
        let mut r = TranscriptRecorder::default();
        k.absorb(&mut r);
        assert_eq!(r.assert_covers::<KeyPokStatement>(), Ok(()));
    }

    #[test]
    fn proof_wire_lengths_and_rejections() {
        assert_eq!(TRANSFER_PROOF_LEN, 1664);
        assert_eq!(TRANSFER_MSM_POINTS, 45);
        assert_eq!(
            TransferProof::from_wire(&[0u8; 10]),
            Err(CryptoError::BadLength)
        );
        let mut buf = [0u8; TRANSFER_PROOF_LEN];
        let p = TransferProof::from_wire(&buf).unwrap();
        assert_eq!(p.to_wire(), buf);
        // a scalar >= r is rejected (rule T8)
        buf[TRANSFER_PROOF_A_LEN] = 0xff;
        assert_eq!(
            TransferProof::from_wire(&buf),
            Err(CryptoError::NonCanonicalScalar)
        );
    }

    #[test]
    fn verifier_rejects_auditor_and_fails_closed_without_backend() {
        let z = G1Point::IDENTITY;
        let mut cts = zero_cts();
        let ctx = [0u8; 32];
        let mk = |cts: &TransferCiphertexts| {
            verify_transfer_validity(
                &UnwiredBackend,
                &TransferValidityStatement {
                    context: TransferContext {
                        context_hash: &ctx,
                        sender_key: &GEN_H,
                        receiver_key: &GEN_H,
                        issuer_key: &GEN_H,
                        auditor_key: None,
                    },
                    ciphertexts: cts,
                },
                &[0u8; TRANSFER_PROOF_LEN],
            )
        };
        assert_eq!(mk(&cts), Err(CryptoError::BackendUnavailable));
        cts.auditor = Some([ElGamalCt { e1: z, e2: z }; 4]);
        assert_eq!(mk(&cts), Err(CryptoError::FeatureUnsupported));
    }
}
