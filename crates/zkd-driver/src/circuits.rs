// SPDX-License-Identifier: Apache-2.0
//! Inspect the read-only checkout of `OpenZeppelin/stellar-contracts` made by
//! `scripts/zk-diff-harness/fetch-circuits.sh`, and check that its committed VKs are the ones we pinned.

use sha2::{Digest, Sha256};
use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::error::Result;
use sik_zkd_core::flavour::VK_BYTES;
use std::path::{Path, PathBuf};

/// Where the Nargo workspace lives inside a checkout.
pub const CIRCUITS_SUBDIR: &str = "packages/confidential/circuits";

/// `<checkout>/packages/confidential/circuits`.
pub fn circuits_dir(checkout: &Path) -> PathBuf {
    checkout.join(CIRCUITS_SUBDIR)
}

/// `<checkout>/.../vks/<stem>.vk.bin`.
pub fn vk_path(checkout: &Path, circuit: CircuitId) -> PathBuf {
    circuits_dir(checkout)
        .join("vks")
        .join(format!("{}.vk.bin", circuit.stem()))
}

/// Outcome of checking one committed VK against the pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VkCheck {
    /// Circuit.
    pub circuit: CircuitId,
    /// File found?
    pub present: bool,
    /// Length matched [`VK_BYTES`]?
    pub length_ok: bool,
    /// SHA-256 matched the pin?
    pub hash_ok: bool,
    /// Header `public_inputs_size` matched the pin?
    pub header_ok: bool,
}

impl VkCheck {
    /// All four checks passed.
    pub fn ok(&self) -> bool {
        self.present && self.length_ok && self.hash_ok && self.header_ok
    }
}

/// Read the four big-endian u64 header words (`circuit_size, log_circuit_size,
/// public_inputs_size, pub_inputs_offset`) [P: OZ `vks/README.md`].
pub fn vk_header(vk: &[u8]) -> Option<[u64; 4]> {
    if vk.len() < 32 {
        return None;
    }
    let mut out = [0u64; 4];
    for (i, w) in out.iter_mut().enumerate() {
        *w = u64::from_be_bytes(vk[i * 8..i * 8 + 8].try_into().ok()?);
    }
    Some(out)
}

/// Check one VK blob against the static spec.
pub fn check_vk_bytes(circuit: CircuitId, bytes: Option<&[u8]>) -> VkCheck {
    let spec = circuit.spec();
    let Some(b) = bytes else {
        return VkCheck {
            circuit,
            present: false,
            length_ok: false,
            hash_ok: false,
            header_ok: false,
        };
    };
    let hash = hex::encode(Sha256::digest(b));
    let header_ok = vk_header(b).is_some_and(|h| {
        h[0] == spec.circuit_size
            && h[1] == spec.log_circuit_size
            && h[2] == spec.vk_public_inputs_size
    });
    VkCheck {
        circuit,
        present: true,
        length_ok: b.len() == VK_BYTES,
        hash_ok: hash == spec.vk_sha256,
        header_ok,
    }
}

/// Check all six VKs in a checkout.
pub fn check_checkout(checkout: &Path) -> Result<Vec<VkCheck>> {
    CircuitId::ALL
        .into_iter()
        .map(|c| {
            let bytes = std::fs::read(vk_path(checkout, c)).ok();
            Ok(check_vk_bytes(c, bytes.as_deref()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_fails_every_check() {
        let c = check_vk_bytes(CircuitId::Register, None);
        assert!(!c.ok() && !c.present);
    }

    #[test]
    fn wrong_bytes_fail_hash_and_header() {
        let c = check_vk_bytes(CircuitId::Register, Some(&[0u8; VK_BYTES]));
        assert!(c.present && c.length_ok && !c.hash_ok && !c.header_ok && !c.ok());
    }

    #[test]
    fn header_parses_big_endian_words() {
        let mut b = vec![0u8; 32];
        b[7] = 1; // circuit_size = 1
        b[15] = 2;
        b[23] = 3;
        b[31] = 4;
        assert_eq!(vk_header(&b), Some([1, 2, 3, 4]));
        assert_eq!(vk_header(&b[..31]), None);
    }

    #[test]
    fn empty_checkout_reports_six_missing() {
        let dir = std::env::temp_dir().join("zkd-no-such-checkout");
        let checks = check_checkout(&dir).unwrap();
        assert_eq!(checks.len(), 6);
        assert!(checks.iter().all(|c| !c.present));
    }
}
