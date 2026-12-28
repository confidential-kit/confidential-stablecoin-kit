// SPDX-License-Identifier: Apache-2.0
// Retries for the public testnet services, which drop connections now and then. DEMO-ONLY.

const TRANSIENT = /fetch failed|network error|socket hang up|timed? ?out|ECONNRESET|ECONNREFUSED|ETIMEDOUT|EAI_AGAIN|UND_ERR|status(?: code)? (?:429|50[234])\b/i;

/** True when the request may not have reached the service: worth asking again. */
export function isTransient(e: unknown): boolean {
  for (let x = e, depth = 0; x instanceof Error && depth < 4; x = x.cause, depth++) {
    const code = (x as { code?: unknown }).code;
    if (TRANSIENT.test(x.message) || TRANSIENT.test(x.name) || (typeof code === 'string' && TRANSIENT.test(code))) return true;
  }
  return false;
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
