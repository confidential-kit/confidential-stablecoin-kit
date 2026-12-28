// SPDX-License-Identifier: Apache-2.0
//! Domain-separation tags (CRYPTO-SPEC.md section 7, rule T2).
//!
//! Every transcript, hash-to-scalar, hash-to-curve and KDF starts with exactly one of these
//! tags. Tags are ASCII, unique, and prefix-free so that no tag is a prefix of another (tested).
//! `v1` = stage 1, `v2` = statements that only exist from stage 2 (range proofs, equality).

/// Domain tags. Add a variant here AND in [`DomainTag::ALL`]; the tests enforce the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainTag {
    /// Derivation of the Pedersen generator `H` (try-and-increment label), CE-005.
    GeneratorH,
    /// Schnorr proof of knowledge for key registration.
    KeyPok,
    /// Transfer ciphertext validity and cross-channel plaintext equality (stage 1).
    TransferValidity,
    /// Holder key rotation (old-to-new re-encryption equality).
    KeyRotation,
    /// Issuer attestation context hash (what the issuer co-signs).
    AttestationContext,
    /// Rolling hash chain over published ciphertext envelopes.
    LogChain,
    /// Holder encryption-key derivation from a wallet signature (CE-012).
    HolderKeyKdf,
    /// Per-transfer disclosure proof.
    DisclosureTransfer,
    /// Balance-at-ledger disclosure proof.
    DisclosureBalance,
    /// Threshold partial-decryption DLEQ proof.
    PartialDecryptDleq,
    /// Stage 2: ciphertext-to-commitment equality for the new balance.
    BalanceEquality,
    /// Stage 2: range proof over a limb or balance commitment.
    RangeProof,
    /// Schnorr proof of knowledge for auditor key registration (SPEC.md 14.2).
    AuditorKeyPok,
}

impl DomainTag {
    /// All tags, for uniqueness tests.
    pub const ALL: [DomainTag; 13] = [
        DomainTag::GeneratorH,
        DomainTag::KeyPok,
        DomainTag::TransferValidity,
        DomainTag::KeyRotation,
        DomainTag::AttestationContext,
        DomainTag::LogChain,
        DomainTag::HolderKeyKdf,
        DomainTag::DisclosureTransfer,
        DomainTag::DisclosureBalance,
        DomainTag::PartialDecryptDleq,
        DomainTag::BalanceEquality,
        DomainTag::RangeProof,
        DomainTag::AuditorKeyPok,
    ];

    /// The ASCII tag bytes.
    pub const fn as_str(&self) -> &'static str {
        match self {
            DomainTag::GeneratorH => "SIK-CE/v1/gen/H",
            DomainTag::KeyPok => "SIK-CE/v1/sigma/key-pok",
            DomainTag::TransferValidity => "SIK-CE/v1/sigma/transfer-validity",
            DomainTag::KeyRotation => "SIK-CE/v1/sigma/key-rotation",
            DomainTag::AttestationContext => "SIK-CE/v1/attest/context",
            DomainTag::LogChain => "SIK-CE/v1/log-chain",
            DomainTag::HolderKeyKdf => "SIK-CE/v1/kdf/holder-key",
            DomainTag::DisclosureTransfer => "SIK-CE/v1/disclosure/transfer",
            DomainTag::DisclosureBalance => "SIK-CE/v1/disclosure/balance",
            DomainTag::PartialDecryptDleq => "SIK-CE/v1/threshold/partial-decrypt-dleq",
            DomainTag::BalanceEquality => "SIK-CE/v2/sigma/ct-commitment-equality",
            DomainTag::RangeProof => "SIK-CE/v2/range/proof",
            DomainTag::AuditorKeyPok => "SIK-CE/v1/sigma/auditor-key-pok",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_ascii_prefix_free() {
        for (i, a) in DomainTag::ALL.iter().enumerate() {
            let sa = a.as_str();
            assert!(sa.is_ascii() && sa.starts_with("SIK-CE/v"));
            for b in DomainTag::ALL.iter().skip(i + 1) {
                let sb = b.as_str();
                assert_ne!(sa, sb);
                assert!(!sa.starts_with(sb) && !sb.starts_with(sa), "{sa} vs {sb}");
            }
        }
    }
}
