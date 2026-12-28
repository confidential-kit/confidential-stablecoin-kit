#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Independent generator for the issuer context-hash vectors, with and without an auditor.
Written from docs/confidential-engine/SPEC.md sections 7, 14.2 and 14.4 with the Python standard
library only (hashlib SHA-256); shares no code with the Rust crates.

The first vector takes its public inputs from the recorded testnet run of 2026-11-08 and the
script stops if the recomputed hash is not the recorded one.

Usage (from the repo root):  python3 -I reference/confidential-engine/gen_context_hash_vectors.py
Writes vectors/confidential-engine/context-hash-v1.json and vectors/confidential-engine/context-hash-v1.provenance.json
"""
import base64
import datetime
import hashlib
import json
import platform
import sys
from pathlib import Path

RECORDED_RUN = "fixtures/confidential-engine/testnet-run/run-2026-11-08.json"
CONTEXT_TAG = "SIK-CE/v1/attest/context"


def field(name: str, data: bytes) -> bytes:
    """field(name, bytes) = u8(len(name)) || name || u32(len(bytes)) || bytes"""
    n = name.encode("ascii")
    return bytes([len(n)]) + n + len(data).to_bytes(4, "big") + data


def address_xdr(strkey: str) -> bytes:
    """XDR(ScVal::Address) of a G... (account) or C... (contract) address."""
    raw = base64.b32decode(strkey + "=" * (-len(strkey) % 8))
    version, payload = raw[0], raw[1:33]
    scv_address = (18).to_bytes(4, "big")
    if version == 6 << 3:  # G: SC_ADDRESS_TYPE_ACCOUNT, then PUBLIC_KEY_TYPE_ED25519
        return scv_address + bytes(4) + bytes(4) + payload
    if version == 2 << 3:  # C: SC_ADDRESS_TYPE_CONTRACT
        return scv_address + (1).to_bytes(4, "big") + payload
    raise ValueError(f"unsupported strkey version {version}")


def placeholder_payload(label: str) -> bytes:
    """32 public bytes standing in for an account or contract id. No key exists for it."""
    return hashlib.sha256(("csk-006 vector placeholder: " + label).encode("ascii")).digest()


def context_hash(c: dict) -> str:
    """SPEC.md section 7; the last field only when an auditor is named (14.4)."""
    def u32(k):
        return c[k].to_bytes(4, "big")

    def h(k):
        return bytes.fromhex(c[k])

    msg = (field("tag", CONTEXT_TAG.encode("ascii"))
           + field("contract", h("contract"))
           + field("network", h("network_id"))
           + field("op", bytes([c["op"]]))
           + field("from", h("from"))
           + field("to", h("to"))
           + field("operator", h("operator"))
           + field("from_version", u32("from_version"))
           + field("issuer_epoch", u32("issuer_epoch"))
           + field("auditor_epoch", u32("auditor_epoch"))
           + field("range_mode", bytes([c["range_mode"]]))
           + field("valid_until", u32("valid_until"))
           + field("ct_hash", h("ct_hash"))
           + field("amount", int(c["amount"]).to_bytes(16, "big", signed=True)))
    if c["auditor"]:
        msg += field("auditor", h("auditor"))
    return hashlib.sha256(msg).hexdigest()


def context_hash_vectors(root: Path):
    run = json.loads((root / RECORDED_RUN).read_text())
    t = run["transfers"][0]
    # A real interface-version-1 payment: the chain accepted an issuer signature over this hash.
    v1 = {
        "contract": address_xdr(run["contract"]).hex(),
        "network_id": hashlib.sha256(run["provenance"]["network_passphrase"].encode()).hexdigest(),
        "op": 1,
        "from": address_xdr(t["from"]).hex(),
        "to": address_xdr(t["to"]).hex(),
        "operator": "",
        "from_version": t["from_version"],
        "issuer_epoch": 1,
        "auditor_epoch": 0,
        "range_mode": 0,
        "valid_until": t["valid_until_ledger"],
        "ct_hash": hashlib.sha256(bytes.fromhex(t["ciphertexts"])).hexdigest(),
        "amount": "0",
        "auditor": "",
    }
    if context_hash(v1) != t["context_hash"]:
        raise SystemExit("context hash differs from the one recorded on testnet on 2026-11-08")

    scv_account = (18).to_bytes(4, "big") + bytes(8)
    scv_contract = (18).to_bytes(4, "big") + (1).to_bytes(4, "big")
    account_auditor = (scv_account + placeholder_payload("auditor account")).hex()
    contract_auditor = (scv_contract + placeholder_payload("auditor contract")).hex()
    with_account = {**v1, "auditor_epoch": 1, "auditor": account_auditor}
    with_contract = {**v1, "auditor_epoch": 1, "auditor": contract_auditor}
    # SPEC.md 14.2: op 7, from = auditor, to = "", versions, epochs and valid_until 0,
    # ct_hash = SHA-256(key). The auditor is `from` here, so there is no `auditor` field.
    register = {**v1, "op": 7, "from": account_auditor, "to": "", "from_version": 0,
                "issuer_epoch": 0, "auditor_epoch": 0, "valid_until": 0,
                "ct_hash": placeholder_payload("sha-256 of an auditor key").hex()}

    def ok(name, c):
        return {"id": f"context_hash/{name}", "kind": "context_hash", "input": c,
                "expected": {"context_hash": context_hash(c)}}

    def refused(name, c, base):
        return {"id": f"context_hash/{name}", "kind": "context_hash", "input": c,
                "expected": {"error": "FeatureUnsupported"}, "negative": True,
                "mutation_of": f"context_hash/{base}"}

    return [
        ok("v1_testnet_transfer", v1),
        ok("transfer_account_auditor", with_account),
        ok("transfer_contract_auditor", with_contract),
        ok("auditor_register", register),
        refused("auditor_without_epoch", {**with_account, "auditor_epoch": 0},
                "transfer_account_auditor"),
        refused("epoch_without_auditor", {**with_account, "auditor": ""},
                "transfer_account_auditor"),
    ]


def main():
    root = Path(__file__).resolve().parent.parent.parent
    vectors = context_hash_vectors(root)
    doc = {
        "format_version": 1,
        "suite": "context-hash-v1",
        "description": "Issuer context hash (SHA-256 over framed fields), with and without an auditor.",
        "vectors": vectors,
    }
    out = root / "vectors" / "confidential-engine"
    (out / "context-hash-v1.json").write_text(json.dumps(doc, indent=2) + "\n")
    prov = {
        "file": "context-hash-v1.json",
        "generator": "reference/confidential-engine/gen_context_hash_vectors.py",
        "generator_language": "python",
        "python_version": platform.python_version(),
        "generated_on": datetime.date.today().isoformat(),
        "source": "docs/confidential-engine/SPEC.md sections 7, 14.2 and 14.4; public inputs of "
                  "context_hash/v1_testnet_transfer from " + RECORDED_RUN + "; auditor addresses "
                  "are placeholders with no key",
        "independent_of": ["crates/ce-crypto (Rust)"],
        "contains_secrets": False,
        "command": " ".join(sys.argv),
    }
    (out / "context-hash-v1.provenance.json").write_text(json.dumps(prov, indent=2) + "\n")
    print(f"wrote {len(vectors)} vectors")


if __name__ == "__main__":
    main()
