// SPDX-License-Identifier: Apache-2.0
// The local HTTP API of the live session (work/CSK-010/API.md). DEMO-ONLY, TESTNET-ONLY.
// It listens on 127.0.0.1 only, answers only the page's own address, takes one action at a time, and
// sends nothing in which `check` finds a secret key. It prints nothing: the session reports its own errors.
import { createServer, type IncomingMessage, type ServerResponse } from 'node:http';
import type { AddressInfo } from 'node:net';
import { RequestError, parsePay, parseSetAuditor } from './requests.ts';

export interface LivePayment {
  tx: string;
  ledger: number;
  time: string;
  from: string;
  to: string;
  auditor: string | null;
  /** Hex, from the contract's event. */
  ciphertexts: string;
  /** The event value, base64 XDR. */
  eventXdr: string;
  amount: string;
}
/** Refused by the contract: the failed transaction is on the ledger. */
export interface LiveRefused {
  tx: string;
  ledger: number;
  time: string;
  from: string;
  to: string;
  auditor: string | null;
  code: string;
}
export interface LiveState {
  contract: string;
  asset: 'DUSD';
  /** Alice's, a decimal string. */
  balance: string;
  auditors: { id: 1 | 2; address: string; allowed: boolean }[];
  /** Newest first, as is `refused`. */
  payments: LivePayment[];
  refused: LiveRefused[];
  /** Why no more actions are taken. */
  stopped: string | null;
}
export type PayResult =
  | { outcome: 'accepted'; payment: LivePayment; balance: string }
  | { outcome: 'refused-by-contract'; refused: LiveRefused; balance: string }
  | { outcome: 'refused-by-issuer'; reason: 'over-balance' | 'other'; balance: string }; // nothing signed or sent
/** `tx` is null when it was already so. */
export type AuditorResult = { auditor: 1 | 2; allowed: boolean; tx: string | null };

/** An action that throws anything but `UnknownOutcome` must have changed nothing on the ledger. */
export interface LiveSession {
  state(): Promise<LiveState>;
  pay(p: { amount: bigint; auditor: 1 | 2 | null }): Promise<PayResult>;
  setAuditor(p: { auditor: 1 | 2; allowed: boolean }): Promise<AuditorResult>;
}

/**
 * Thrown by a session when it cannot tell whether an action happened. `tx`: the hash, when the
 * action is known to be on the ledger but could not be checked. Only the hash reaches the page.
 */
export class UnknownOutcome extends Error {
  tx: string | undefined;
  constructor(message: string, { tx, ...options }: ErrorOptions & { tx?: string | undefined } = {}) {
    super(message, options);
    this.name = 'UnknownOutcome';
    this.tx = tx;
  }
}

const MAX_BODY = 1024; // bytes
const JSON_TYPE = /^application\/json(?:\s*;\s*charset=utf-8)?$/i;

/** Throws unless the request comes from the page, or from a program that uses the API's own address. */
function checkCaller(req: IncomingMessage, port: number, pagePort: number): void {
  const { host, origin } = req.headers;
  const site = req.headers['sec-fetch-site'];
  if (host !== `127.0.0.1:${pagePort}` && host !== `127.0.0.1:${port}`) throw new RequestError(403, 'This address is not answered. Open the page at its 127.0.0.1 address.');
  if (origin !== undefined && origin !== `http://127.0.0.1:${pagePort}`) throw new RequestError(403, 'Requests from other sites are refused.');
  if (site !== undefined && site !== 'same-origin' && site !== 'none') throw new RequestError(403, 'Requests from other sites are refused.');
}

async function readJson(req: IncomingMessage): Promise<unknown> {
  if (!JSON_TYPE.test(req.headers['content-type'] ?? '')) throw new RequestError(415, 'The content type must be application/json.');
  const parts: Buffer[] = [];
  let size = 0;
  // The rest of a body that is too large is read and dropped, so that the answer still arrives.
  for await (const part of req as AsyncIterable<Buffer>) if ((size += part.length) <= MAX_BODY) parts.push(part);
  if (size > MAX_BODY) throw new RequestError(413, 'The request is too large.');
  try {
    return JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(parts)));
  } catch {
    throw new RequestError(400, 'The request is not valid JSON.');
  }
}

export async function startLive(o: { port: number; pagePort: number; session: LiveSession; check: { foundIn(text: string): boolean } }): Promise<{ port: number; close(): Promise<void> }> {
  const { session } = o;
  let port = o.port;
  let busy = false;
  let stopped: { status: number; why: string } | null = null;
  const stop = (status: number, why: string) => (stopped ??= { status, why: `${why}, so no more actions are taken until the demo is restarted.` });

  /** One action at a time. It goes on when its page goes away, and keeps its place until it ends. */
  async function action<T>(run: () => Promise<T>): Promise<T> {
    if (stopped) throw new RequestError(stopped.status, stopped.why);
    if (busy) throw new RequestError(409, 'Another action is still running. Wait until it is done.');
    busy = true;
    try {
      return await run();
    } catch (e) {
      if (!(e instanceof UnknownOutcome)) throw new RequestError(500, 'That did not work, and nothing was changed. Try again.');
      const known = e.tx !== undefined && /^[0-9a-f]{64}$/.test(e.tx) && !o.check.foundIn(e.tx);
      const { status, why } = stop(503, known ? `The last action is on the ledger (transaction ${e.tx}), but it could not be checked` : 'It is not certain what the last action did');
      throw new RequestError(status, why);
    } finally {
      busy = false;
    }
  }

  const routes: Record<string, { method: 'GET' | 'POST'; answer(req: IncomingMessage): Promise<unknown> }> = {
    '/api/session': { method: 'GET', answer: async () => ({ ...(await session.state()), ...(stopped ? { stopped: stopped.why } : {}) }) },
    '/api/pay': { method: 'POST', answer: async (req) => { const p = parsePay(await readJson(req)); return action(() => session.pay(p)); } },
    '/api/auditor': { method: 'POST', answer: async (req) => { const p = parseSetAuditor(await readJson(req)); return action(() => session.setAuditor(p)); } },
  };

  async function answer(req: IncomingMessage): Promise<{ status: number; text: string }> {
    try {
      checkCaller(req, port, o.pagePort);
      const path = req.url ?? '';
      const route = Object.hasOwn(routes, path) ? routes[path]! : null; // the exact path: no query string
      if (!route) throw new RequestError(404, 'There is nothing at this address.');
      if (req.method !== route.method) throw new RequestError(405, `Use ${route.method} for this address.`);
      const text = JSON.stringify(await route.answer(req));
      if (!o.check.foundIn(text)) return { status: 200, text };
      const { why } = stop(500, 'What you asked for may have been done, but the answer was held back because it contained a secret key');
      return { status: 500, text: JSON.stringify({ error: why }) };
    } catch (e) {
      const { status, message } = e instanceof RequestError ? e : { status: 500, message: 'The session could not be read. Try again.' };
      return { status, text: JSON.stringify({ error: message }) };
    }
  }

  const server = createServer({ requestTimeout: 10_000, headersTimeout: 10_000 }, (req: IncomingMessage, res: ServerResponse) => {
    void answer(req).then(({ status, text }) => {
      res.writeHead(status, { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store', 'x-content-type-options': 'nosniff' });
      res.end(text);
    });
  });
  await new Promise<void>((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, '127.0.0.1', () => {
      server.off('error', reject);
      resolve();
    });
  });
  port = (server.address() as AddressInfo).port;
  return {
    port,
    close: () =>
      new Promise((resolve) => {
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}
