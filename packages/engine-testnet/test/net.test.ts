// SPDX-License-Identifier: Apache-2.0
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { test } from 'node:test';
import { isTransient, land, retrying, rpcClient, withRetry } from '../net.ts';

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

test("the RPC's own failures are transient, a request that it calls wrong is not", () => {
  for (const code of [-32603, -32000]) assert.equal(isTransient({ code, message: 'x' }), true, String(code));
  for (const e of [{ code: -32600, message: 'startLedger must be within the ledger range' }, { code: -32601, message: 'x' }, { code: -32602, message: 'x' }, { message: 'x' }, {}]) assert.equal(isTransient(e), false, JSON.stringify(e));
});

test('the RPC client: no answer in time and an RPC error are asked again, with the same bytes', async (t) => {
  const bodies: string[] = [];
  const server = createServer((req, res) => {
    let body = '';
    req.on('data', (d) => (body += d)).on('end', () => {
      bodies.push(body);
      if (bodies.length === 1) return; // never answered
      const failed = bodies.length === 2;
      res.setHeader('content-type', 'application/json').end(JSON.stringify({ jsonrpc: '2.0', id: 1, ...(failed ? { error: { code: -32603, message: 'internal' } } : { result: { status: 'healthy' } }) }));
    });
  });
  await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
  t.after(() => { server.closeAllConnections(); server.close(); });
  const client = rpcClient(`http://127.0.0.1:${(server.address() as AddressInfo).port}`, { allowHttp: true, timeout: 100 });
  assert.deepEqual(await client.getHealth(), { status: 'healthy' });
  assert.equal(bodies.length, 3);
  assert.equal(new Set(bodies).size, 1);
});

test('refused because an earlier copy has landed, whose answer was lost: found, not refused', async () => {
  assert.equal(await land({ send: async () => 1, refused: () => 'bad sequence', find: async () => 'landed' }, fast), 'landed');
});

test('the RPC client: an answer that is cut off, empty or not JSON-RPC is asked again', async (t) => {
  let n = 0;
  const server = createServer((req, res) => {
    req.resume().on('end', () => {
      n++;
      res.setHeader('content-type', 'application/json');
      if (n === 1) {
        res.setHeader('content-length', '500').write('{"jsonrpc":"2.0"');
        setTimeout(() => res.destroy(), 20); // the connection drops in the middle of the answer
      } else if (n === 2) res.end();
      else if (n === 3) res.end('null');
      else if (n === 4) res.end('<html>');
      else res.end(JSON.stringify({ jsonrpc: '2.0', id: 1, result: { status: 'healthy' } }));
    });
  });
  await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
  t.after(() => { server.closeAllConnections(); server.close(); });
  const client = rpcClient(`http://127.0.0.1:${(server.address() as AddressInfo).port}`, { allowHttp: true, timeout: 1000 });
  assert.deepEqual(await client.getHealth(), { status: 'healthy' });
  assert.equal(n, 5);
});
