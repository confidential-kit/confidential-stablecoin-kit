// SPDX-License-Identifier: Apache-2.0
//! Drives the pinned `nargo` and `bb` binaries and inspects the read-only checkout of OZ's
//! circuits. Command lines are built by pure functions so they are unit-tested without the
//! binaries (which are not installed on every machine; `scripts/zk-diff-harness/zk-toolchain.sh` installs them).

pub mod circuits;
pub mod commands;
pub mod proofgen;
pub mod toolchain;
pub mod witness;
