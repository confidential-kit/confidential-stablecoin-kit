#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Independent generator for the NON-CRYPTO test vectors (limb split, canonical encodings,
domain tags). Pure Python integer arithmetic; shares no code with the Rust crates.

This is not cryptography. It exists to establish the vector FORMAT and the habit of
independent cross-checking required by gate G-CRYPTO (an independent implementation).

Usage (from the repo root):  python3 -I reference/confidential-engine/gen_noncrypto_vectors.py
Writes vectors/confidential-engine/noncrypto-v1.json and vectors/confidential-engine/noncrypto-v1.provenance.json
"""
import datetime
import json
import platform
import sys
from pathlib import Path

# Decimal constants copied from the Ethereum/EIP-196 BN254 parameters (same curve as CAP-74).
R = 21888242871839275222246405745257275088548364400416034343698204186575808495617
P = 21888242871839275222246405745257275088696311157297823662689037894645226208583

DOMAIN_TAGS = [
    "SIK-CE/v1/gen/H",
    "SIK-CE/v1/sigma/key-pok",
    "SIK-CE/v1/sigma/transfer-validity",
    "SIK-CE/v1/sigma/key-rotation",
    "SIK-CE/v1/attest/context",
    "SIK-CE/v1/log-chain",
    "SIK-CE/v1/kdf/holder-key",
    "SIK-CE/v1/disclosure/transfer",
    "SIK-CE/v1/disclosure/balance",
    "SIK-CE/v1/threshold/partial-decrypt-dleq",
    "SIK-CE/v2/sigma/ct-commitment-equality",
    "SIK-CE/v2/range/proof",
    "SIK-CE/v1/sigma/auditor-key-pok",
]


def hx32(n: int) -> str:
    return n.to_bytes(32, "big").hex()


def limb_vectors():
    out = []
    cases = [0, 1, 65535, 65536, 0xDEADBEEFCAFEF00D, 2**64 - 1, 2**64, -1, 2**127 - 1]
    for i, a in enumerate(cases):
        if 0 <= a < 2**64:
            exp = {"limbs": [(a >> (16 * k)) & 0xFFFF for k in range(4)]}
        else:
            exp = {"error": "AmountOutOfRange"}
        out.append({"id": f"limb_split/{i:02d}", "kind": "limb_split",
                    "input": {"amount": str(a)}, "expected": exp})
    return out


def scalar_vectors():
    cases = [("zero", 0), ("one", 1), ("r_minus_1", R - 1), ("r", R), ("r_plus_1", R + 1),
             ("p", P), ("max_u256", 2**256 - 1)]
    return [{"id": f"scalar_canonical/{n}", "kind": "scalar_canonical",
             "input": {"hex": hx32(v)}, "expected": {"accept": v < R}} for n, v in cases]


def point_vectors():
    def enc(x, y, flags=0):
        b = bytearray(x.to_bytes(32, "big") + y.to_bytes(32, "big"))
        b[0] |= flags
        return bytes(b).hex()

    def exp(x, y, flags):
        if flags:
            return {"result": "BadPointFlags"}
        if x >= P or y >= P:
            return {"result": "NonCanonicalFieldElement"}
        return {"result": "ok"}

    cases = [("infinity", 0, 0, 0), ("generator", 1, 2, 0), ("flag_sign", 1, 2, 0x80),
             ("flag_inf", 0, 0, 0x40), ("x_eq_p", P, 2, 0), ("y_eq_p", 1, P, 0),
             ("x_p_minus_1", P - 1, 2, 0), ("y_p_minus_1", 1, P - 1, 0),
             ("x_max", 2**256 - 1, 0, 0)]
    out = []
    for n, x, y, f in cases:
        # Flags are OR-ed into byte 0; recompute expectation on the final bytes.
        h = enc(x, y, f)
        b = bytes.fromhex(h)
        flags = b[0] & 0xC0
        xx = int.from_bytes(b[:32], "big") & ((1 << 254) - 1) if flags else int.from_bytes(b[:32], "big")
        out.append({"id": f"point_syntax/{n}", "kind": "point_syntax", "input": {"hex": h},
                    "expected": exp(xx, y, flags)})
    return out


def main():
    root = Path(__file__).resolve().parent.parent.parent
    vectors = limb_vectors() + scalar_vectors() + point_vectors()
    vectors.append({"id": "domain_tags/all", "kind": "domain_tag_list", "input": {},
                    "expected": {"tags": DOMAIN_TAGS}})
    doc = {
        "format_version": 1,
        "suite": "noncrypto-v1",
        "description": "Limb layout, canonical scalar/point syntax, domain tag list. Not cryptographic.",
        "vectors": vectors,
    }
    (root / "vectors" / "confidential-engine").mkdir(exist_ok=True)
    (root / "vectors" / "confidential-engine" / "noncrypto-v1.json").write_text(json.dumps(doc, indent=2) + "\n")
    prov = {
        "file": "noncrypto-v1.json",
        "generator": "reference/confidential-engine/gen_noncrypto_vectors.py",
        "generator_language": "python",
        "python_version": platform.python_version(),
        "generated_on": datetime.date.today().isoformat(),
        "source_of_constants": "BN254 p and r from EIP-196/EIP-197 parameters (same curve as CAP-74); "
                               "p cross-checked against cap-0074.md on 2026-10-31",
        "independent_of": ["crates/ce-crypto (Rust)"],
        "contains_secrets": False,
        "command": " ".join(sys.argv),
    }
    (root / "vectors" / "confidential-engine" / "noncrypto-v1.provenance.json").write_text(json.dumps(prov, indent=2) + "\n")
    print(f"wrote {len(vectors)} vectors")


if __name__ == "__main__":
    main()
