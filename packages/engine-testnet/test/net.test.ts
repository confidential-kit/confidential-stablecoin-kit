// SPDX-License-Identifier: Apache-2.0
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isTransient, retrying, withRetry } from '../net.ts';

const dropped = () => new TypeError('fetch failed', { cause: Object.assign(new Error('read'), { code: 'ECONNRESET' }) });

test('only connection problems and busy answers are transient', () => {
  for (const e of [dropped(), new Error('Request failed with status code 503'), new Error('Request failed with status code 429'), Object.assign(new Error('x'), { code: 'ETIMEDOUT' })]) assert.equal(isTransient(e), true, String(e));
  for (const e of [new Error('Account not found: G...'), new Error('Request failed with status code 400'), new Error('Error(Contract, #602)'), 'fetch failed', null]) assert.equal(isTransient(e), false, String(e));
});

test('a dropped request is repeated; another error is not', async () => {
  let n = 0;
  assert.equal(await withRetry(async () => { if (++n < 3) throw dropped(); return 'ok'; }, 5, 1), 'ok');
  assert.equal(n, 3);
  n = 0;
  await assert.rejects(withRetry(async () => { n++; throw new Error('refused'); }, 5, 1), /refused/);
  assert.equal(n, 1);
  n = 0;
  await assert.rejects(withRetry(async () => { n++; throw dropped(); }, 3, 1), /fetch failed/);
  assert.equal(n, 3);
});

test('the wrapped client keeps its state, arguments and plain methods', async () => {
  class Client {
    url = 'u';
    calls: number[] = [];
    async get(x: number) { this.calls.push(x); return `${this.url}${x}`; }
    plain() { return this.url; }
  }
  const c = new Client();
  const r = retrying(c);
  assert.equal(await r.get(7), 'u7');
  assert.deepEqual(c.calls, [7]);
  assert.equal(r.plain(), 'u');
  assert.equal(r.url, 'u');
});
