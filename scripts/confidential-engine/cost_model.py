#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Static CPU/memory model for confidential-engine operations. DEMO-ONLY.

Inputs : fixtures/confidential-engine/mainnet-cost-params-2026-10-31.json (live mainnet cost parameters + limits).
Output : a table of MODELLED costs. Every figure is [I] (inference from the parameter table and
         the formulas in SOROBAN-COST-MODEL.md). None is measured on a contract. Spikes CE-001 /
         CE-002 replace each row with a measurement and CE-037 turns the measurements into a
         regression gate.

Usage: python3 -I scripts/confidential-engine/cost_model.py [--json]
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
P = json.loads((ROOT / "fixtures" / "confidential-engine" / "mainnet-cost-params-2026-10-31.json").read_text())
C = P["cost_params"]
LIM = P["limits"]
TX_CPU = int(LIM["contract_compute_v0"]["tx_max_instructions"])
LEDGER_CPU = int(LIM["contract_compute_v0"]["ledger_max_instructions"])
TX_MEM = int(LIM["contract_compute_v0"]["tx_memory_limit"])


def lin(name, n, mem=False):
    e = C[name]
    pre = "mem" if mem else "cpu"
    return e[f"{pre}_const"] + e[f"{pre}_linear_per_128"] * n / 128.0


# --- primitive host-call models (CPU) -------------------------------------------------------
def g1_add():
    # decode 2 points (2 Fp each) + on-curve check each, add, proj->affine, encode (2 Fp)
    return (4 * lin("Bn254DecodeFp", 1) + 2 * lin("Bn254G1CheckPointOnCurve", 1)
            + lin("Bn254G1Add", 1) + lin("Bn254G1ProjectiveToAffine", 1)
            + 2 * lin("Bn254EncodeFp", 1))


def g1_mul():
    return (2 * lin("Bn254DecodeFp", 1) + lin("Bn254G1CheckPointOnCurve", 1)
            + lin("Bn254FrFromU256", 1) + lin("Bn254G1Mul", 1)
            + lin("Bn254G1ProjectiveToAffine", 1) + 2 * lin("Bn254EncodeFp", 1))


def g1_msm(npts):
    # CAP-80 says the cost includes decoding the vector; the per-point linear term is assumed to
    # cover per-point decode + scalar conversion + MSM work. [U] until CE-001.
    return lin("Bn254G1Msm", npts) + 2 * lin("Bn254EncodeFp", 1) + lin("Bn254G1ProjectiveToAffine", 1)


def fr_op(kind="mul"):
    name = {"mul": "Bn254FrMul", "add": "Bn254FrAddSub"}[kind]
    return 2 * lin("Bn254FrFromU256", 1) + lin(name, 1) + lin("Bn254FrToU256", 1)


def sha256(nbytes):
    return lin("ComputeSha256Hash", nbytes)


def ed25519_auth():
    return lin("VerifyEd25519Sig", 32)  # payload is a 32-byte hash [I]


# --- operation models ------------------------------------------------------------------------
def sigma_points(limbs=4, auditor=True):
    eq_per_limb = 7 if auditor else 5
    bases = 6 if auditor else 5          # G, H, Ps, Pr, PI (+PA)
    eqs = eq_per_limb * limbs
    return bases + 2 * eqs, eqs          # bases + statement points Y_j + commitments A_j


def transfer(auditor=True, limbs=4):
    pts, eqs = sigma_points(limbs, auditor)
    stmt_bytes = 1280 + (512 if auditor else 0) + 6 * 64 + 32
    proof_scalars = limbs * (4 if auditor else 3) * 32  # z_v, z_r, z_rho, (z_sigma) per limb
    proof_bytes = eqs * 64 + proof_scalars
    parts = {
        "sigma MSM (batched)": g1_msm(pts),
        "transcript SHA-256": sha256(stmt_bytes + proof_bytes) + 3 * sha256(96),
        "batch weights + challenge (Fr ops)": (eqs + 6) * fr_op("mul"),
        "sender balance update (2 MSM of 5 pts)": 2 * g1_msm(5),
        "receiver pending update (8 g1_add)": 8 * g1_add(),
        "sender auth (ed25519)": ed25519_auth(),
        "issuer auth (ed25519, single key)": ed25519_auth(),
        "log chain SHA-256": sha256(64 + 32),
    }
    return parts, proof_bytes


def simple_ops():
    return {
        "wrap (public credit, no EC ops; token transfer cost excluded)": {"EC": 0.0},
        "unwrap (1 g1_mul + 1 g1_add + auth x2)": {"EC": g1_mul() + g1_add() + 2 * ed25519_auth()},
        "merge (public part g1_mul + 2 MSM of 5 pts + auth)": {"EC": g1_mul() + 2 * g1_msm(5) + ed25519_auth()},
        "register_key (Schnorr PoK: 1 MSM of 3 pts + SHA-256 + auth)": {"EC": g1_msm(3) + sha256(300) + ed25519_auth()},
    }


def stage2_extra():
    # Bulletproofs-style IPA verify = one MSM of about 2n + 2 log2 n + c points [survey]; n bits total
    out = {}
    for label, bits in (("64-bit balance only", 64), ("4x16-bit limbs + 64-bit balance (128 bits aggregated)", 128)):
        import math
        pts = 2 * bits + 2 * int(math.log2(bits)) + 7
        out[label] = (pts, g1_msm(pts))
    return out


def main():
    as_json = "--json" in sys.argv
    rows = []
    for aud in (False, True):
        parts, pb = transfer(aud)
        tot = sum(parts.values())
        rows.append({"op": f"confidential_transfer stage 1, auditor={'on' if aud else 'off'}",
                     "cpu": tot, "proof_bytes_est": pb, "parts": parts})
    for k, v in simple_ops().items():
        rows.append({"op": k, "cpu": v["EC"], "parts": v})
    for k, (pts, c) in stage2_extra().items():
        rows.append({"op": f"stage 2 range proof MSM, {k} ({pts} pts)", "cpu": c, "parts": {}})
    if as_json:
        print(json.dumps(rows, indent=1))
        return
    print(f"limits: tx CPU {TX_CPU:,}  ledger CPU {LEDGER_CPU:,}  tx mem {TX_MEM:,}\n")
    print(f"{'operation':<78}{'CPU (M) [I]':>12}{'% of tx':>9}{'tx/ledger':>11}")
    for r in rows:
        c = r["cpu"]
        print(f"{r['op']:<78}{c/1e6:>12.2f}{100*c/TX_CPU:>8.1f}%{LEDGER_CPU//max(c,1):>11}")
    print("\nprimitive models (CPU instr):")
    for n, v in (("g1_add", g1_add()), ("g1_mul", g1_mul()), ("fr_mul (with conversions)", fr_op()),
                 ("msm(1)", g1_msm(1)), ("msm(45)", g1_msm(45)), ("msm(62)", g1_msm(62)),
                 ("msm(276)", g1_msm(276)), ("sha256(4 KiB)", sha256(4096)), ("ed25519 verify", ed25519_auth())):
        print(f"  {n:<28}{v:>14,.0f}")
    print("\nbreakdown, transfer with auditor:")
    for k, v in rows[1]["parts"].items():
        print(f"  {k:<44}{v:>14,.0f}")
    print("\nAll numbers are MODELLED [I]. tx/ledger ignores every other transaction on the network.")


if __name__ == "__main__":
    main()
