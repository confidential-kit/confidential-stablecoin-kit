// SPDX-License-Identifier: Apache-2.0
// Retries for the public testnet services, which drop connections now and then. DEMO-ONLY.
import { rpc } from '@stellar/stellar-sdk';

const TRANSIENT = /fetch failed|network error|socket hang up|timed? ?out|ECONNRESET|ECONNREFUSED|ETIMEDOUT|EAI_AGAIN|UND_ERR|status(?: code)? (?:429|50[234])\b/i;

/** JSON-RPC codes for a request that is wrong in itself: asking again gives the same answer. */
const WRONG_REQUEST = [-32700, -32600, -32601, -32602];

/** True when the request may not have reached the service, or failed inside it: worth asking again. */
export function isTransient(e: unknown): boolean {
  if (typeof e === 'object' && e !== null && !(e instanceof Error)) {
    const { code } = e as { code?: unknown }; // the SDK throws the RPC's errors as plain objects
    return typeof code === 'number' && !WRONG_REQUEST.includes(code);
  }
  for (let x = e, depth = 0; x instanceof Error && depth < 4; x = x.cause, depth++) {
    const code = (x as { code?: unknown }).code;
    if (TRANSIENT.test(x.message) || TRANSIENT.test(x.name) || (typeof code === 'string' && TRANSIENT.test(code))) return true;
  }
  return false;
}

/** What went wrong, as text. The SDK throws the RPC's errors as plain objects: `{ code, message }`. */
export function errorMessage(e: unknown): string {
  return e instanceof Error ? e.message : typeof e === 'object' ? JSON.stringify(e) : String(e);
}

/** Run `call`; after a transient failure wait and try again, at most `tries` times in total. */
export async function withRetry<T>(call: () => Promise<T>, tries = 5, waitMs = 1500): Promise<T> {
  for (let i = 1; ; i++) {
    try {
      return await call();
    } catch (e) {
      if (i >= tries || !isTransient(e)) throw e;
      await new Promise((r) => setTimeout(r, waitMs * i));
    }
  }
}

/**
 * The same client, with every method retried. Sending again is safe: the network accepts a signed
 * transaction once, and a repeat is answered as a duplicate with the same hash.
 */
export function retrying<T extends object>(client: T): T {
  return new Proxy(client, {
    get(target, name) {
      const member = Reflect.get(target, name, target) as unknown;
      if (typeof member !== 'function') return member;
      return (...args: unknown[]) => {
        const first = (member as (...a: unknown[]) => unknown).apply(target, args);
        if (!(first instanceof Promise)) return first;
        let next: Promise<unknown> | null = first;
        return withRetry(() => {
          const p = next ?? ((member as (...a: unknown[]) => unknown).apply(target, args) as Promise<unknown>);
          next = null;
          return p;
        });
      };
    },
  });
}

/**
 * The RPC client of the runner. A request without an answer in 15 seconds counts as dropped, and so
 * does one whose answer is cut off: the SDK passes such an answer on without its contents.
 */
export function rpcClient(url: string, o: rpc.Server.Options = {}): rpc.Server {
  const client = new rpc.Server(url, { timeout: 15_000, ...o });
  client.httpClient.interceptors.response.use((response) => {
    const data: unknown = response.data;
    if (typeof data !== 'object' || data === null || !('result' in data || 'error' in data)) throw new Error('network error: the answer from testnet was cut off or empty');
    return response;
  });
  return retrying(client);
}

interface Landing<S, R> {
  send: () => Promise<S>;
  /** The outcome on the ledger, or null while the transaction is not there. */
  find: () => Promise<R | null>;
  /** Text of a refusal by the network's entry check, or null when it took the transaction. */
  refused: (sent: S) => string | null;
}

/**
 * Send one signed transaction and wait until it is on the ledger. A busy testnet may answer "try
 * again later" or drop a transaction, so the same bytes are sent again every `resendMs`. The
 * network applies them once at most (one sequence number, one hash). Only the first refusal counts:
 * a later one can mean that an earlier copy has just landed. Give up after `giveUpMs`, which must
 * be longer than the time bounds of the transaction.
 */
export async function land<S, R>(o: Landing<S, R>, { pollMs = 1000, resendMs = 10_000, giveUpMs = 130_000 } = {}): Promise<R> {
  const refused = o.refused(await o.send());
  if (refused !== null) {
    const landed = await o.find(); // an earlier copy, when the answer to it was lost
    if (landed !== null) return landed;
    throw new Error(refused);
  }
  const start = Date.now();
  for (let sentAt = start; Date.now() - start < giveUpMs; ) {
    const found = await o.find();
    if (found !== null) return found;
    await new Promise((r) => setTimeout(r, pollMs));
    if (Date.now() - sentAt >= resendMs) {
      sentAt = Date.now();
      await o.send();
    }
  }
  throw new Error('testnet did not include the transaction in time; run it again');
}
