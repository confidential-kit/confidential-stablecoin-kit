# confidential-viewer: later-phase deploy checklist

> Written for the separate project on 2026-11-08. Its web app and screenshots are not in this kit. The command line tool is now in `packages/viewer`, its fixtures in `fixtures/confidential-viewer`.

<!-- SPDX-License-Identifier: Apache-2.0 -->

Nothing here has been done. Hosting and publishing are later-phase work and need the user's go-ahead. **Nothing goes to mainnet:** G-VALUE, and the upstream token is testnet-only. G-ZK wording stays on every surface.

## 1. Static web app (`web/`)

- Build: `pnpm install && pnpm demo:data && cd web && pnpm install && pnpm build`. The output is `web/dist/` (static, `base: './'`, so it works from any path).
- Host: any static host (GitHub Pages, Cloudflare Pages, Netlify, S3+CloudFront). No server, no env vars, no secrets.
- Network from the page: one optional `getHealth` POST to `https://soroban-testnet.stellar.org` (button on Evidence). If you add a CSP, allow `connect-src https://soroban-testnet.stellar.org`.
- Size: about 1.4 MB JS (about 0.48 MB gzip), mostly the committed demo data. The fonts are bundled.
- Before publishing: re-run `pnpm demo:data` if captures change, and check light and dark themes at 375 px and at desktop width.

## 2. CLI package (`@sik/confidential-viewer`, bin `cvw`)

- Currently `private: true`, and runs TypeScript by Node type stripping (Node >= 22.18).
- To publish: (1) finish CV-005, so the package declares the pinned backend dependency (git dependency on `brozorec/stellar-confidential-token-sdk#aad17069…`, or a vendored copy with NOTICE/THIRD_PARTY rows per G-LICENCE); (2) add a `tsc` emit step or keep type stripping with `engines.node >= 22.18`; (3) set `private: false`, `files: ["src", "schemas", "fixtures/oz-primitive-vectors"]`; (4) keep the DEMO-ONLY and TESTNET-ONLY description; (5) `npm publish --access public` from the user's account only.
- Do not publish while `loadOzSdkBackend` throws, unless the README states plainly that decryption is unavailable.

## 3. Testnet contracts

- None deployed by this project. The demo uses four third-party testnet tokens (contract ids in `fixtures/testnet/README.md`).
- CV-015 (later): deploy the OZ v0.8.0 verifier, auditor and factory, then the allowlist and token, with **throwaway keys generated at runtime** and funded by friendbot. Record the contract ids in `fixtures/testnet/` provenance. Never commit keys (`.demo-keys/` is git-ignored, mode 0600).

## 4. GitHub Action (optional)

- `pnpm install --frozen-lockfile && pnpm run check && pnpm run fixtures:check && pnpm demo:data && pnpm --dir web install --frozen-lockfile && pnpm --dir web build`.
- No secrets. No network beyond package install. Do not schedule `capture-testnet-events.ts` in CI without rate limits (at most 2 req/s) and review of what it commits.

## 5. Must not ship

- Any mainnet path (`assertTestnet` guards inputs; keep it).
- A hosted variant that receives keys or decrypted data (G-LEGAL).
- The test-only toy backend (`test/helpers/fake-backend.ts`) reachable from `src/`.
- Any copy that says "private", "hidden" or "zero-knowledge" about balances without the G-ZK qualifier.
