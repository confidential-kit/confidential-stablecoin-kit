<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-010 interface (fixed before code)

## Runner: `packages/engine-testnet/live/`
`live/requests.ts` (pure)
- `class RequestError extends Error { status: number }`
- `parseAmount(value: unknown): bigint` stroops; decimal string such as `"12.5"`, 1 stroop to 1,000,000 units
- `parsePay(body: unknown): { amount: bigint; auditor: 1 | 2 | null }` from `{ amount: string, auditor: 1 | 2 | null }`, exact keys
- `parseSetAuditor(body: unknown): { auditor: 1 | 2; allowed: boolean }`, exact keys

`live/server.ts`
- `interface LiveSession { state(): Promise<LiveState>; pay(p: { amount: bigint; auditor: 1 | 2 | null }): Promise<PayResult>; setAuditor(p: { auditor: 1 | 2; allowed: boolean }): Promise<AuditorResult> }`
- `class UnknownOutcome extends Error`: thrown by a session when it cannot tell whether an action happened
- `startLive(o: { port: number; pagePort: number; session: LiveSession; check: { foundIn(text: string): boolean } }): Promise<{ port: number; close(): Promise<void> }>`; `port: 0` picks a free one. Allowed `Host`: `127.0.0.1:<pagePort>` and `127.0.0.1:<port>`. A present `Origin` must be `http://127.0.0.1:<pagePort>`.

`options.ts`: `RunOptions.live?: { port: number; pagePort: number }`, left out without a live session (so no locked test changes), from `--live <port> --page-port <port>`, both or neither, each 1024 to 65535 and different; needs `--demo-keys`.

## HTTP (JSON; `Cache-Control: no-store`; POST needs `content-type: application/json`)
- `GET /api/session` -> 200 `LiveState`
- `POST /api/pay` -> 200 `PayResult`
- `POST /api/auditor` -> 200 `AuditorResult`
- Errors: `{ "error": "<plain sentence>" }` with the status from CONTRACT

```ts
interface LiveState {
  contract: string; asset: 'DUSD';
  balance: string;                       // Alice's, decimal, e.g. "554.25"
  auditors: { id: 1 | 2; address: string; allowed: boolean }[];
  payments: LivePayment[];               // accepted, newest first
  refused: LiveRefused[];                // refused on the ledger, newest first
  stopped: string | null;                // why no more actions are taken
}
interface LivePayment { tx: string; ledger: number; time: string; from: string; to: string; auditor: string | null; ciphertexts: string; eventXdr: string; amount: string }
interface LiveRefused { tx: string; ledger: number; time: string; from: string; to: string; auditor: string | null; code: string }
type PayResult =
  | { outcome: 'accepted'; payment: LivePayment; balance: string }
  | { outcome: 'refused-by-contract'; refused: LiveRefused; balance: string }
  | { outcome: 'refused-by-issuer'; reason: 'over-balance' | 'other'; balance: string };   // nothing signed or sent
type AuditorResult = { auditor: 1 | 2; allowed: boolean; tx: string | null };              // tx null: already so
```

## Page
`vite.config.ts` reads `SIK_LIVE_PORT` in `vite preview` (proxy `/api` to `http://127.0.0.1:<port>`, `changeOrigin: false`) and `SIK_LIVE=1` at build time (`virtual:run` data gains `live: boolean`). No other origin is contacted.
`scripts/demo.mjs`: picks both ports, starts the runner with `--live`/`--page-port`, waits for the line `live session ready`, builds the page, serves it; Ctrl+C ends both; if the runner ends early the demo says so and stops.

## Lead decisions after RED (2026-12-28)
- Amounts are digits with an optional point and 1 to 7 digits after it: `1.`, `.5`, `007` and spaces are refused.
- `application/json` may carry `; charset=utf-8`. Query strings are refused with 404. An empty `Origin` is refused.
- `Sec-Fetch-Site`, when present, must be `same-origin` or `none` on every route, reads included.
- When an answer is held back because it holds a secret, the session also stops taking actions.
- Limit to state in the README: another program running as the same user on this computer can call the session. It holds throwaway testnet accounts only.

## Lead decisions after the reviews (2026-12-28)
- `refused-by-issuer` with `reason: 'other'` means "stopped before signing": the issuer's check, or the contract's answer in a simulation. The page must not blame the issuer for it. Nothing was signed or sent.
- `UnknownOutcome` may carry `tx` (64 hex) when the payment is known to be on the ledger. The 503 answer and `stopped` then say so and give the hash. Other error texts of a session stay out of answers.
- An answer held back because of a secret says that what was asked for may have been done.
- Before the issuer signs, the contract must hold the balance of the issuer's record at the version the payment was built on. If not, an earlier payment was missed: `UnknownOutcome`.
- RPC calls have a timeout. Reads are tried again a few times; a transaction is only ever sent again as the same signed bytes.
- The page and its server refuse to be shown in a frame.
- The page sends only if the session is still the one it was built for (`contract`).
- Accepted: an answer held back gives 500 for later actions too (locked test). If RPC returns no diagnostic events, the error code comes from the simulation. A killed demo script leaves the page server, which holds no key.
