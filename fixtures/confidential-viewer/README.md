# fixtures

Captured by script, never by hand (docs/CONVENTIONS.md). Each fixture has a sibling `<name>.provenance.json` (format below). Mainnet is not used. No keys; throwaway testnet keys only, generated at runtime, never committed unless the user decides otherwise (CV-015).

| Directory | Content | Status |
|---|---|---|
| `oz-primitive-vectors/` | `MANIFEST.json`: names, sizes and SHA-256 of OZ's 18 cross-language primitive vectors at v0.8.0. **Reference only: the files are not copied**; `scripts/verify-oz-vectors.ts --download` caches them in `.cache/` | done |
| `testnet/` | EventLog captures from real testnet confidential tokens (`scripts/capture-testnet-events.ts`, CV-004). RPC keeps about 7 days: capture and commit promptly | four captures, 2026-11-08 |
| `books/` | golden exports for synthetic timelines (CV-020) | empty |

See `PROVENANCE-FORMAT.md`.
