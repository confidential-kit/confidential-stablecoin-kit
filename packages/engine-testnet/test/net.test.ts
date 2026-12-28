// SPDX-License-Identifier: Apache-2.0
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isTransient, land, retrying, withRetry } from '../net.ts';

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

const fast = { pollMs: 1, resendMs: 5, giveUpMs: 200 };
const taken = () => null;

test('a transaction that testnet drops is sent again until it lands', async () => {
  let sends = 0;
  const r = await land({ send: async () => ++sends, refused: taken, find: async () => (sends >= 3 ? 'landed' : null) }, fast);
  assert.equal(r, 'landed');
  assert.equal(sends, 3);
});

test('a transaction that lands is sent once', async () => {
  let sends = 0;
  assert.equal(await land({ send: async () => ++sends, refused: taken, find: async () => 'landed' }, fast), 'landed');
  assert.equal(sends, 1);
});

test('a refused transaction stops at once; a refused repeat does not', async () => {
  let sends = 0;
  await assert.rejects(land({ send: async () => ++sends, refused: () => 'send error X', find: async () => null }, fast), /send error X/);
  assert.equal(sends, 1);
  sends = 0;
  const late = land({ send: async () => ++sends, refused: (n) => (n > 1 ? 'bad sequence' : null), find: async () => (sends > 1 ? 'landed' : null) }, fast);
  assert.equal(await late, 'landed');
});

test('a transaction that never lands ends with a plain error', async () => {
  await assert.rejects(land({ send: async () => 1, refused: taken, find: async () => null }, fast), /did not include the transaction in time/);
});
