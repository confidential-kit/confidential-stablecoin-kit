// SPDX-License-Identifier: Apache-2.0
//! Baby-step giant-step recovery of a small `v` from `v*G` (CRYPTO-SPEC.md 4.3).
//!
//! A search algorithm over public group elements, not a cryptographic primitive: all group
//! operations are arkworks calls. Used for 16-bit transfer limbs and pending limbs below 2^24.

use std::collections::HashMap;

use ark_bn254::{G1Affine, G1Projective};
use ark_ec::{AffineRepr, CurveGroup};
use ark_ff::Zero;

/// Precomputed table for values in `[0, 2^bits)`.
pub struct Bsgs {
    m: u64,
    giants: u64,
    table: HashMap<G1Affine, u64>,
    step: G1Projective,
}

impl Bsgs {
    /// Build a table for `[0, 2^bits)`, `bits <= 40`.
    pub fn new(bits: u32) -> Self {
        let bits = bits.clamp(1, 40);
        let m = 1u64 << bits.div_ceil(2);
        let giants = (1u64 << bits).div_ceil(m);
        let g = G1Affine::generator();
        let mut acc = G1Projective::zero();
        let mut proj = Vec::with_capacity(m as usize);
        for _ in 0..m {
            proj.push(acc);
            acc += g;
        }
        let affine = G1Projective::normalize_batch(&proj);
        let table = affine
            .into_iter()
            .enumerate()
            .map(|(j, p)| (p, j as u64))
            .collect();
        Self {
            m,
            giants,
            table,
            step: -(G1Affine::generator() * ark_bn254::Fr::from(m)),
        }
    }

    /// Find `v` with `target = v*G`, or `None` if `v` is outside the table's range.
    pub fn solve(&self, target: &G1Projective) -> Option<u64> {
        let mut cur = *target;
        for i in 0..self.giants {
            if let Some(j) = self.table.get(&cur.into_affine()) {
                return Some(i * self.m + j);
            }
            cur += self.step;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_in_range_and_rejects_out_of_range() {
        let t = Bsgs::new(16);
        let g = G1Affine::generator();
        for v in [0u64, 1, 255, 256, 40_000, 65_535] {
            assert_eq!(t.solve(&(g * ark_bn254::Fr::from(v))), Some(v));
        }
        assert_eq!(t.solve(&(g * ark_bn254::Fr::from(65_536u64))), None);
        assert_eq!(t.solve(&(-(g * ark_bn254::Fr::from(1u64)))), None);
    }
}
