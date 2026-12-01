// SPDX-License-Identifier: Apache-2.0
//! The test logic. Everything here is pure or takes a [`sik_zkd_verifiers::VerifierUnderTest`],
//! so it is unit-tested with fakes and needs neither `nargo`, `bb` nor Soroban.

pub mod budget;
pub mod differential;
pub mod negative;
pub mod run;
pub mod stats;
