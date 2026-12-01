#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Candidate derivation of the Pedersen generator H on BN254 G1 (CE-005 will ratify or replace).

Procedure (try-and-increment, nothing-up-my-sleeve):
  for ctr = 0, 1, 2, ...:
      x = int.from_bytes(SHA256(TAG || 0x00 || ctr as u32 big-endian), 'big') mod p
      rhs = x^3 + 3 mod p
      if rhs is a quadratic residue: y = rhs^((p+1)/4) mod p (p = 3 mod 4);
          take the root with even y; return (x, y)
G1 has cofactor 1, so every on-curve point other than infinity generates the prime-order group.
Pure Python big-int arithmetic; not constant time; public data only.

This is a CANDIDATE. It is not used by any code until CE-005 has (a) reproduced it in a second
language, (b) checked on-curve with the Soroban host (`bn254_g1_is_on_curve`), and (c) recorded
the decision. Run:  python3 -I reference/confidential-engine/derive_generator_h.py
"""
import hashlib

P = 21888242871839275222246405745257275088696311157297823662689037894645226208583
TAG = b"SIK-CE/v1/gen/H"


def derive():
    ctr = 0
    while True:
        h = hashlib.sha256(TAG + b"\x00" + ctr.to_bytes(4, "big")).digest()
        x = int.from_bytes(h, "big") % P
        rhs = (pow(x, 3, P) + 3) % P
        if pow(rhs, (P - 1) // 2, P) == 1:
            y = pow(rhs, (P + 1) // 4, P)
            if y % 2 == 1:
                y = P - y
            assert (y * y - rhs) % P == 0
            return ctr, x, y
        ctr += 1


if __name__ == "__main__":
    ctr, x, y = derive()
    print("counter :", ctr)
    print("x (hex) :", x.to_bytes(32, "big").hex())
    print("y (hex) :", y.to_bytes(32, "big").hex())
    print("encoding:", (x.to_bytes(32, "big") + y.to_bytes(32, "big")).hex())
    assert (y * y - (x**3 + 3)) % P == 0, "not on curve"
    assert (x, y) != (1, 2), "must differ from G"
