// SPDX-License-Identifier: Apache-2.0
//! Probe contract: one entry point, `verify(vk, proof, public_inputs, flavour)`, that loads the VK and
//! verifies with the pinned verifier crate. `flavour`: 0 = let the verifier decide, 1 = non-ZK,
//! 2 = ZK. Error codes are shared with `adapters/shared/host.rs` (`code` module). No logic beyond
//! dispatch and error mapping lives here: the verifier is the code under test (ARCHITECTURE D1).
#![no_std]

use soroban_sdk::{Bytes, Env, contract, contracterror, contractimpl};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ProbeError {
    VkWrongLength = 1,
    VkInvalidParameters = 2,
    VkInvalidPoint = 3,
    InvalidInput = 4,
    SumcheckFailed = 5,
    ShplonkFailed = 6,
    UnsupportedFlavour = 7,
}

#[contract]
pub struct Probe;

fn map_verify(e: VerifyError) -> ProbeError {
    match e {
        VerifyError::InvalidInput => ProbeError::InvalidInput,
        VerifyError::SumcheckFailed => ProbeError::SumcheckFailed,
        VerifyError::ShplonkFailed => ProbeError::ShplonkFailed,
    }
}

use ultrahonk_soroban_verifier::{ProofFlavor, UltraHonkVerifier, VerifyError, VkLoadError};

fn map_vk(e: VkLoadError) -> ProbeError {
    match e {
        VkLoadError::WrongLength => ProbeError::VkWrongLength,
        VkLoadError::InvalidParameters => ProbeError::VkInvalidParameters,
        VkLoadError::InvalidPoint => ProbeError::VkInvalidPoint,
    }
}

#[contractimpl]
impl Probe {
    /// PR #38: flavour 0 calls `verify` (flavour inferred from proof length); 1 and 2 call
    /// `verify_with_flavor` with the required flavour.
    pub fn verify(
        env: Env,
        vk: Bytes,
        proof: Bytes,
        public_inputs: Bytes,
        flavour: u32,
    ) -> Result<(), ProbeError> {
        let v = UltraHonkVerifier::new(&env, &vk).map_err(map_vk)?;
        match flavour {
            0 => v.verify(&proof, &public_inputs),
            1 => v.verify_with_flavor(&proof, &public_inputs, ProofFlavor::UltraKeccak),
            2 => v.verify_with_flavor(&proof, &public_inputs, ProofFlavor::UltraKeccakZk),
            _ => return Err(ProbeError::UnsupportedFlavour),
        }
        .map_err(map_verify)
    }
}
