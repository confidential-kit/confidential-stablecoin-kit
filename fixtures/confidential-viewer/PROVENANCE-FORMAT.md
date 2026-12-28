# Fixture provenance (`<name>.provenance.json`)

```json
{
  "schema": "cvw-fixture-provenance/1",
  "captured_on": "2026-10-31",
  "script": "scripts/capture-testnet-events.ts",
  "script_sha256": "<hex>",
  "source": { "kind": "rpc", "url": "https://soroban-testnet.stellar.org", "network": "testnet" },
  "contract_id": "C...",
  "ledger_range": { "from": 0, "to": 0 },
  "health": { "oldestLedger": 0, "latestLedger": 0, "ledgerRetentionWindow": 120960 },
  "tool": { "name": "@sik/confidential-viewer", "version": "0.0.0" },
  "files": [ { "path": "name.eventlog.json", "bytes": 0, "sha256": "<hex>" } ],
  "contains_secrets": false,
  "synthetic": false,
  "notes": ""
}
```
Rules: `contains_secrets` MUST be false; every file listed with size and SHA-256; no absolute home-directory paths; read-only capture (no transaction sent or signed by the capture script).
