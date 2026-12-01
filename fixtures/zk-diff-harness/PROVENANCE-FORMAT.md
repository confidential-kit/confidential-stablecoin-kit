# Fixture provenance format (`<name>.provenance.json`)

Every fixture file or directory has a sibling provenance file. Required keys:

```json
{
  "schema": "zkd-fixture-provenance/1",
  "captured_on": "2026-10-31",
  "script": "scripts/capture-register.sh",
  "script_sha256": "<hex>",
  "toolchain": { "profile": "oz", "nargo": "1.0.0-beta.11", "bb": "0.87.0" },
  "sources": [
    { "what": "OZ circuits", "repo": "https://github.com/OpenZeppelin/stellar-contracts", "commit": "ddc327eb92d63709436da3a8455f641c2d5476c5" }
  ],
  "commands": ["nargo execute --package circuit_register w0", "bb prove -s ultra_honk --oracle_hash keccak -b ... -w ... -o ..."],
  "files": [ { "path": "proof_non_zk.bin", "bytes": 14592, "sha256": "<hex>" } ],
  "synthetic": true,
  "contains_secrets": false,
  "machine": "linux-x86_64"
}
```

Rules: `synthetic` MUST be true and `contains_secrets` false (G-SECRETS); every file listed with size and SHA-256; commands are the exact argument lists (`sik_zkd_driver::commands` output); no absolute home-directory paths.
