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
//! E1_A,i   = sigma_i*G ; E2_A,i = v_i*G + sigma_i*P_auditor   only when the payment names an
//!                                                            auditor (SPEC.md section 14)
//! ```
//!
//! Verification (one MSM of 45 points, 62 with an auditor): with challenge `e` and batching weights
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
use crate::types::{ElGamalCt, TransferCiphertexts};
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
/// Equations per limb with an auditor channel (SPEC.md 14.3).
pub const EQS_PER_LIMB_AUDITED: usize = 7;
/// Responses per limb with an auditor channel (`z_v, z_r, z_rho, z_sig`).
pub const RESPONSES_PER_LIMB_AUDITED: usize = 4;
/// Bytes of the commitment part of a transfer proof with an auditor channel: 1,792 B.
pub const TRANSFER_PROOF_A_LEN_AUDITED: usize = AMOUNT_LIMBS * EQS_PER_LIMB_AUDITED * G1_LEN;
/// Wire length of a transfer proof with an auditor channel (SPEC.md 14.3): 2,304 B.
pub const TRANSFER_PROOF_LEN_AUDITED: usize =
    TRANSFER_PROOF_A_LEN_AUDITED + AMOUNT_LIMBS * RESPONSES_PER_LIMB_AUDITED * SCALAR_LEN;
/// MSM points with an auditor channel: 6 bases + 28 statement points + 28 `A_j`.
pub const TRANSFER_MSM_POINTS_AUDITED: usize = 6 + 2 * AMOUNT_LIMBS * EQS_PER_LIMB_AUDITED;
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
    /// Key of the auditor this payment names, if any (SPEC.md section 14).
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

/// Parsed transfer proof with `E` equations and `R` responses per limb (SPEC.md 3.3 wire order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapedProof<const E: usize, const R: usize> {
    /// Per limb: `[A_C, A_Ds, A_Dr, A_E1I, A_E2I]`, then `A_E1A, A_E2A` with an auditor.
    pub a: [[G1Point; E]; AMOUNT_LIMBS],
    /// Per limb: `[z_v, z_r, z_rho]`, then `z_sig` with an auditor.
    pub z: [[Scalar; R]; AMOUNT_LIMBS],
}

/// Proof of a transfer without an auditor.
pub type TransferProof = ShapedProof<EQS_PER_LIMB, RESPONSES_PER_LIMB>;

impl<const E: usize, const R: usize> ShapedProof<E, R> {
    /// Parse the canonical wire form; exact length, canonical scalars, well-formed points.
    pub fn from_wire(buf: &[u8]) -> Result<Self, CryptoError> {
        if buf.len() != AMOUNT_LIMBS * (E * G1_LEN + R * SCALAR_LEN) {
            return Err(CryptoError::BadLength);
        }
        let mut a = [[G1Point::IDENTITY; E]; AMOUNT_LIMBS];
        let mut z = [[Scalar::ZERO; R]; AMOUNT_LIMBS];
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
}

impl TransferProof {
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
///
/// The statement decides the shape: with an auditor key and copy, seven equations and four
/// responses per limb; with neither, five and three. A key without a copy, or the reverse, is
/// `FeatureUnsupported`; a proof of another length is `BadLength`.
pub fn verify_transfer_validity<B: Backend>(
    b: &B,
    st: &TransferValidityStatement<'_>,
    proof: &[u8],
) -> Result<(), CryptoError> {
    match (st.context.auditor_key, &st.ciphertexts.auditor) {
        (None, None) => verify_shape::<B, EQS_PER_LIMB, RESPONSES_PER_LIMB>(b, st, None, proof),
        (Some(key), Some(copy)) => verify_shape::<
            B,
            EQS_PER_LIMB_AUDITED,
            RESPONSES_PER_LIMB_AUDITED,
        >(b, st, Some((key, copy)), proof),
        _ => Err(CryptoError::FeatureUnsupported),
    }
}

/// The verifier for both shapes. `auditor` is present exactly when `E` is
/// [`EQS_PER_LIMB_AUDITED`] and `R` is [`RESPONSES_PER_LIMB_AUDITED`]. Its terms come after the
/// others within each limb, so without it the points, weights and transcript are those of
/// interface version 1.
fn verify_shape<B: Backend, const E: usize, const R: usize>(
    b: &B,
    st: &TransferValidityStatement<'_>,
    auditor: Option<(&G1Point, &[ElGamalCt; AMOUNT_LIMBS])>,
    proof: &[u8],
) -> Result<(), CryptoError> {
    let c = st.ciphertexts;
    let pr = ShapedProof::<E, R>::from_wire(proof)?;

    // MSM layout: bases (the auditor key last), then `Y_j`, then `A_j`.
    let n_base = if auditor.is_some() { 6 } else { 5 };
    let n_eq = AMOUNT_LIMBS * E;
    let n = n_base + 2 * n_eq;
    let mut points = [G1Point::IDENTITY; TRANSFER_MSM_POINTS_AUDITED];
    let mut scalars = [Scalar::ZERO; TRANSFER_MSM_POINTS_AUDITED];
    points[..5].copy_from_slice(&[
        GEN_G,
        GEN_H,
        *st.context.sender_key,
        *st.context.receiver_key,
        *st.context.issuer_key,
    ]);
    if let Some((key, _)) = auditor {
        points[5] = *key;
    }
    for p in &points[2..n_base] {
        check_point(b, p)?;
    }
    for i in 0..AMOUNT_LIMBS {
        // The statement points `Y_j` of this limb, in equation order.
        let ys = &mut points[n_base + E * i..n_base + E * (i + 1)];
        ys[..5].copy_from_slice(&[
            c.commitments[i],
            c.sender_handles[i],
            c.receiver_handles[i],
            c.issuer[i].e1,
            c.issuer[i].e2,
        ]);
        if let Some((_, copy)) = auditor {
            ys[5] = copy[i].e1;
            ys[6] = copy[i].e2;
        }
        for p in ys.iter().chain(&pr.a[i]) {
            check_point(b, p)?;
        }
    }

    let (proof_a, proof_z) = proof.split_at(n_eq * G1_LEN);
    let (e, omega) = transfer_challenges(b, st, proof_a, Some(proof_z))?;
    let omega = omega.ok_or(CryptoError::TranscriptIncomplete)?;

    // Coefficients of `G, H, P_s, P_r, P_I, P_A`.
    let [mut sg, mut sh, mut sps, mut spr, mut spi, mut spa] = [Scalar::ZERO; 6];
    let mut w = Scalar::ONE;
    for i in 0..AMOUNT_LIMBS {
        let z = &pr.z[i];
        let (zv, zr, zrho) = (z[0], z[1], z[2]);
        let mut wk = [Scalar::ZERO; E];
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
        if auditor.is_some() {
            // G: E1A (z_sig), E2A (z_v); P_A: E2A (z_sig)
            let zsig = z[3];
            sg = fadd(b, &sg, &fmul(b, &wk[5], &zsig)?)?;
            sg = fadd(b, &sg, &fmul(b, &wk[6], &zv)?)?;
            spa = fadd(b, &spa, &fmul(b, &wk[6], &zsig)?)?;
        }
        for (k, wj) in wk.iter().enumerate() {
            let j = n_base + E * i + k;
            scalars[j] = fneg(b, &fmul(b, wj, &e)?)?;
            points[n_eq + j] = pr.a[i][k];
            scalars[n_eq + j] = fneg(b, wj)?;
        }
    }
    scalars[0] = sg;
    scalars[1] = sh;
    scalars[2] = sps;
    scalars[3] = spr;
    scalars[4] = spi;
    if auditor.is_some() {
        scalars[5] = spa;
    }
    let r = b.msm(&points[..n], &scalars[..n])?;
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
    pok_challenge(b, st, a)
}

fn pok_challenge<B: Backend, S: Statement>(
    b: &B,
    st: &S,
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
    verify_pok(b, st, &GEN_H, st.key, proof)
}

/// `z*base == A + e*key`, with `e` from the transcript of `st`.
fn verify_pok<B: Backend, S: Statement>(
    b: &B,
    st: &S,
    base: &G1Point,
    key: &G1Point,
    proof: &[u8],
) -> Result<(), CryptoError> {
    if proof.len() != KEY_POK_LEN {
        return Err(CryptoError::BadLength);
    }
    let a = G1Point::from_slice_wellformed(&proof[..G1_LEN])?;
    let z = Scalar::from_slice_canonical(&proof[G1_LEN..])?;
    check_point(b, key)?;
    check_point(b, &a)?;
    let e = pok_challenge(b, st, &a)?;
    let points = [*base, a, *key];
    let scalars = [z, fneg(b, &Scalar::ONE)?, fneg(b, &e)?];
    if b.msm(&points, &scalars)?.is_identity() {
        Ok(())
    } else {
        Err(CryptoError::ProofInvalid)
    }
}

/// Public inputs of the auditor key proof of knowledge: knowledge of `x` with `key = x*G`
/// (SPEC.md 14.2).
#[derive(Clone, Copy, Debug)]
pub struct AuditorKeyPokStatement<'a> {
    /// Registration context hash (op AUDITOR_REGISTER; binds contract, network, account and key).
    pub context_hash: &'a [u8; 32],
    /// The auditor key being registered.
    pub key: &'a G1Point,
}

impl Statement for AuditorKeyPokStatement<'_> {
    const FIELDS: &'static [&'static str] = &["context_hash", "generator_g", "key"];
    fn absorb(&self, t: &mut dyn Transcript) {
        t.begin(DomainTag::AuditorKeyPok, SIGMA_VERSION);
        t.append_bytes("context_hash", self.context_hash);
        t.append_point("generator_g", &GEN_G);
        t.append_point("key", self.key);
    }
}

/// Challenge of an auditor key PoK for commitment `a`.
pub fn auditor_key_pok_challenge<B: Backend>(
    b: &B,
    st: &AuditorKeyPokStatement<'_>,
    a: &G1Point,
) -> Result<Scalar, CryptoError> {
    pok_challenge(b, st, a)
}

/// Verify a Schnorr proof of knowledge `A || z` with `z*G == A + e*key`.
pub fn verify_auditor_key_pok<B: Backend>(
    b: &B,
    st: &AuditorKeyPokStatement<'_>,
    proof: &[u8],
) -> Result<(), CryptoError> {
    verify_pok(b, st, &GEN_G, st.key, proof)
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
