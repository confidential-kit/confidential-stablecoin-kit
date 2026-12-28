// SPDX-License-Identifier: Apache-2.0
// CSK-010: the local API of the live session, over real HTTP on 127.0.0.1 with a fake session.
// No testnet. DEMO-ONLY. The module under test is imported inside each test, so that each test
// fails by itself. Requests use node:http, which can set Host, Origin and Sec-Fetch-Site.
import assert from 'node:assert/strict';
import { Agent, request, type IncomingHttpHeaders } from 'node:http';
import { connect } from 'node:net';
import { networkInterfaces } from 'node:os';
import { test, type TestContext } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import type { LiveSession } from '../live/server.ts';

const serverModule = () => import('../live/server.ts');

type LiveState = Awaited<ReturnType<LiveSession['state']>>;
type PayResult = Awaited<ReturnType<LiveSession['pay']>>;
type AuditorResult = Awaited<ReturnType<LiveSession['setAuditor']>>;

const PAGE = 4173; // the page's port. Nothing listens there: the server only compares it.
const PAGE_HOST = `127.0.0.1:${PAGE}`;
const PAGE_ORIGIN = `http://${PAGE_HOST}`;
const MARK = 'THIS-STANDS-FOR-A-SECRET-KEY'; // not a key: the fake check looks for this text

// ---- What the fake session answers. Addresses and hashes are placeholders. ----
const PAYMENT = { tx: 'a1'.repeat(32), ledger: 101, time: '2026-12-28T10:00:00Z', from: 'GALICE', to: 'GBOB', auditor: 'GAUDITOR1', ciphertexts: 'Y2lwaGVy', eventXdr: 'ZXZlbnQ=', amount: '12.5' };
const REFUSED = { tx: 'b2'.repeat(32), ledger: 102, time: '2026-12-28T10:01:00Z', from: 'GALICE', to: 'GBOB', auditor: 'GAUDITOR2', code: '#602' };
const STATE: LiveState = {
  contract: 'CCONTRACT',
  asset: 'DUSD',
  balance: '554.25',
  auditors: [{ id: 1, address: 'GAUDITOR1', allowed: true }, { id: 2, address: 'GAUDITOR2', allowed: false }],
  payments: [PAYMENT],
  refused: [REFUSED],
  stopped: null,
};
const PAID: PayResult = { outcome: 'accepted', payment: PAYMENT, balance: '541.75' };
const SET: AuditorResult = { auditor: 1, allowed: true, tx: 'c3'.repeat(32) };

const PAY_BODY = '{"amount":"12.5","auditor":1}';
const SET_BODY = '{"auditor":1,"allowed":true}';
const ACTIONS = [['/api/pay', PAY_BODY], ['/api/auditor', SET_BODY]] as const;

interface Reply { status: number; headers: IncomingHttpHeaders; text: string; json: unknown }
interface Ask { method?: string; body?: string; headers?: Record<string, string | undefined>; chunked?: boolean; agent?: Agent; signal?: AbortSignal }

/** One request as the page would send it, except for what `ask` changes. Every reply is checked for the rules that hold for all of them. */
function send(port: number, path: string, ask: Ask = {}): Promise<Reply> {
  const { method = ask.body === undefined ? 'GET' : 'POST', body, chunked = false } = ask;
  const all: Record<string, string | undefined> = { host: PAGE_HOST, ...(body === undefined ? {} : { 'content-type': 'application/json' }), ...(body === undefined || chunked ? {} : { 'content-length': String(Buffer.byteLength(body)) }), ...ask.headers };
  const headers = Object.fromEntries(Object.entries(all).filter((h): h is [string, string] => h[1] !== undefined));
  return new Promise((resolve, reject) => {
    const req = request({ host: '127.0.0.1', port, path, method, headers, agent: ask.agent ?? false, timeout: 3000, ...(ask.signal ? { signal: ask.signal } : {}) }, (res) => {
      const parts: Buffer[] = [];
      res.on('data', (d: Buffer) => parts.push(d));
      res.on('error', reject);
      res.on('end', () => {
        try {
          const text = Buffer.concat(parts).toString('utf8');
          const label = `${method} ${path} -> ${res.statusCode}`;
          assert.equal(res.headers['cache-control'], 'no-store', `${label}: Cache-Control`);
          assert.match(res.headers['content-type'] ?? '', /^application\/json\b/, `${label}: Content-Type`);
          assert.deepEqual(Object.keys(res.headers).filter((h) => h.startsWith('access-control-')), [], `${label}: CORS headers`);
          resolve({ status: res.statusCode!, headers: res.headers, text, json: JSON.parse(text) });
        } catch (e) {
          reject(e);
        }
      });
    });
    req.on('timeout', () => req.destroy(new Error(`no answer to ${method} ${path}`)));
    req.on('error', reject);
    if (body !== undefined && chunked) {
      req.write(body.slice(0, 10));
      req.end(body.slice(10));
    } else {
      req.end(body);
    }
  });
}

/** The status, and a body that is one plain sentence: no stack, no file, no error class. */
function assertError(r: Reply, status: number, label = '') {
  assert.equal(r.status, status, `${label} ${r.text}`);
  assert.deepEqual(Object.keys(r.json as object), ['error'], label);
  const { error } = r.json as { error: unknown };
  assert.ok(typeof error === 'string' && error.trim().length > 0, label);
  assert.doesNotMatch(error, /\n|\bat .*:\d+|node:|\.ts\b|\w*Error:|\[object/, label);
}

interface Fake extends LiveSession { calls: [string, unknown][]; reads: number }

/** A running server with a fake session that notes its calls. It is closed after the test. */
async function start(t: TestContext, over: Partial<LiveSession> = {}) {
  const { startLive } = await serverModule();
  const session: Fake = {
    calls: [],
    reads: 0,
    state() { this.reads++; return over.state ? over.state() : Promise.resolve(structuredClone(STATE)); },
    pay(p) { this.calls.push(['pay', p]); return over.pay ? over.pay(p) : Promise.resolve(PAID); },
    setAuditor(p) { this.calls.push(['setAuditor', p]); return over.setAuditor ? over.setAuditor(p) : Promise.resolve(SET); },
  };
  const live = await startLive({ port: 0, pagePort: PAGE, session, check: { foundIn: (text) => text.includes(MARK) } });
  let closed = false;
  const close = async () => { if (!closed) { closed = true; await live.close(); } };
  t.after(close);
  /** Send a request that must be refused before the session hears of it. */
  const refuse = async (status: number, path: string, ask: Ask, label: string) => {
    const before = [session.calls.length, session.reads];
    assertError(await send(live.port, path, ask), status, label);
    assert.deepEqual([session.calls.length, session.reads], before, `${label}: the session was called`);
  };
  return { port: live.port, session, close, refuse, send: (path: string, ask?: Ask) => send(live.port, path, ask) };
}

function deferred<T>() {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((a, b) => { resolve = a; reject = b; });
  promise.catch(() => {});
  return { promise, resolve, reject };
}

/** A session whose first action waits for `finish`. A second one that gets through answers at once. */
function slowSession() {
  const entered = deferred<void>();
  const finish = deferred<PayResult>();
  let n = 0;
  const wait = () => (n++ === 0 ? (entered.resolve(), finish.promise) : Promise.resolve(PAID));
  const over: Partial<LiveSession> = { pay: wait, setAuditor: async () => { await wait(); return SET; } };
  /** Wait until the session has the action; fail if it was answered without. */
  const running = (first: Promise<Reply>) => Promise.race([entered.promise, first.then((r) => assert.fail(`answered ${r.status} without the session`))]);
  return { over, finish, running };
}

// ---- The good path. ----

test('GET /api/session gives the state as it is', async (t) => {
  const s = await start(t);
  const r = await s.send('/api/session');
  assert.equal(r.status, 200);
  assert.deepEqual(r.json, STATE);
  assert.equal(s.session.reads, 1);
  assert.deepEqual(s.session.calls, []);
});

test('POST /api/pay passes stroops and the auditor to the session, once', async (t) => {
  const s = await start(t);
  const cases: [string, bigint, 1 | 2 | null][] = [['0.0000001', 1n, null], ['1000000', 10_000_000_000_000n, 2], ['12.5', 125_000_000n, 1], ['4.35', 43_500_000n, null]];
  for (const [amount, stroops, auditor] of cases) {
    s.session.calls.length = 0;
    const r = await s.send('/api/pay', { body: JSON.stringify({ amount, auditor }) });
    assert.equal(r.status, 200, r.text);
    assert.deepEqual(r.json, PAID);
    assert.deepEqual(s.session.calls, [['pay', { amount: stroops, auditor }]]);
  }
});

test('POST /api/pay: a refusal by the contract or by the issuer is an answer, not an error', async (t) => {
  const results: PayResult[] = [
    { outcome: 'refused-by-contract', refused: REFUSED, balance: '554.25' },
    { outcome: 'refused-by-issuer', reason: 'over-balance', balance: '554.25' },
    { outcome: 'refused-by-issuer', reason: 'other', balance: '554.25' },
  ];
  let next = 0;
  const s = await start(t, { pay: async () => results[next++]! });
  for (const expected of results) {
    const r = await s.send('/api/pay', { body: PAY_BODY });
    assert.equal(r.status, 200, r.text);
    assert.deepEqual(r.json, expected);
  }
});

test('POST /api/auditor passes the auditor and the choice to the session, once', async (t) => {
  let result: AuditorResult = SET;
  const s = await start(t, { setAuditor: async () => result });
  for (const auditor of [1, 2] as const) {
    for (const allowed of [true, false]) {
      result = { auditor, allowed, tx: allowed ? 'd4'.repeat(32) : null };
      s.session.calls.length = 0;
      const r = await s.send('/api/auditor', { body: JSON.stringify({ auditor, allowed }) });
      assert.equal(r.status, 200, r.text);
      assert.deepEqual(r.json, result);
      assert.deepEqual(s.session.calls, [['setAuditor', { auditor, allowed }]]);
    }
  }
});

test("the page's own requests are accepted: its Origin, no Origin, and the API's own Host", async (t) => {
  const s = await start(t);
  const own: Record<string, string>[] = [
    {},
    { origin: PAGE_ORIGIN, 'sec-fetch-site': 'same-origin' },
    { 'sec-fetch-site': 'same-origin' },
    { host: `127.0.0.1:${s.port}` },
  ];
  for (const headers of own) {
    assert.equal((await s.send('/api/session', { headers })).status, 200, JSON.stringify(headers));
    for (const [path, body] of ACTIONS) assert.equal((await s.send(path, { body, headers })).status, 200, `${path} ${JSON.stringify(headers)}`);
  }
});

// ---- Requests that are refused. The session hears nothing of them. ----

test('400: an amount that is empty, zero, negative, not a number, too precise, an exponent, too large or not a string', async (t) => {
  const s = await start(t);
  for (const amount of ['""', '"0"', '"0.0000000"', '"-1"', '"ten"', '"1.12345678"', '"1e3"', '"1000000.0000001"', '"1000001"', '5', 'null', '["1"]']) {
    await s.refuse(400, '/api/pay', { body: `{"amount":${amount},"auditor":null}` }, `amount ${amount}`);
  }
  await s.refuse(400, '/api/pay', { body: '{"auditor":null}' }, 'no amount');
});

test('400: an unknown auditor, an unknown field, or a choice that is not true or false', async (t) => {
  const s = await start(t);
  for (const body of ['{"amount":"1","auditor":3}', '{"amount":"1","auditor":"1"}', '{"amount":"1"}', '{"amount":"1","auditor":null,"to":"GOTHER"}']) await s.refuse(400, '/api/pay', { body }, body);
  for (const body of ['{"auditor":3,"allowed":true}', '{"auditor":null,"allowed":true}', '{"auditor":1,"allowed":"true"}', '{"auditor":1}', '{"auditor":1,"allowed":true,"address":"GOTHER"}']) await s.refuse(400, '/api/auditor', { body }, body);
});

test('400: a body that is not JSON, or not an object', async (t) => {
  const s = await start(t);
  for (const [path] of ACTIONS) for (const body of ['', '{', 'amount=1&auditor=1', "{'amount':'1'}", 'null', '[]', '"1"', '7']) await s.refuse(400, path, { body }, `${path} ${body}`);
});

test('413: a body over 1 KiB, counted in bytes, with or without Content-Length', async (t) => {
  const s = await start(t);
  for (const [path, body] of ACTIONS) {
    for (const chunked of [false, true]) {
      const label = `${path} chunked ${chunked}`;
      assert.equal((await s.send(path, { body: body.padEnd(1024), chunked })).status, 200, `${label}: 1024 bytes`);
      await s.refuse(413, path, { body: body.padEnd(1025), chunked }, `${label}: 1025 bytes`);
    }
    const wide = `${body.slice(0, -1)},"note":"${'\u00e9'.repeat(600)}"}`; // under 1024 characters, over 1024 bytes
    assert.ok(wide.length < 1024);
    await s.refuse(413, path, { body: wide }, `${path}: two-byte characters`);
  }
});

test('415: a content type other than JSON, or none', async (t) => {
  const s = await start(t);
  for (const [path, body] of ACTIONS) {
    for (const type of ['text/plain', 'application/x-www-form-urlencoded', 'multipart/form-data; boundary=x', 'text/plain; x=application/json', 'application/jsonx', undefined]) {
      await s.refuse(415, path, { body, headers: { 'content-type': type } }, `${path} ${type}`);
    }
  }
});

test('403: a Host other than the page or the API on 127.0.0.1', async (t) => {
  const s = await start(t);
  const other = s.port === 65535 ? 65534 : s.port + 1;
  const hosts = ['example.com', `example.com:${PAGE}`, `localhost:${PAGE}`, `localhost:${s.port}`, '127.0.0.1', `127.0.0.1:${other}`, `127.0.0.1.example.com:${PAGE}`, `${PAGE_HOST}.example.com`, `[::1]:${s.port}`, `0.0.0.0:${s.port}`];
  for (const host of hosts) {
    await s.refuse(403, '/api/session', { headers: { host } }, `read, ${host}`);
    for (const [path, body] of ACTIONS) await s.refuse(403, path, { body, headers: { host } }, `${path}, ${host}`);
  }
});

test('403: a request without Host', async (t) => {
  const s = await start(t);
  const answer = await new Promise<string>((resolve, reject) => {
    const socket = connect(s.port, '127.0.0.1', () => socket.write('GET /api/session HTTP/1.0\r\n\r\n')); // HTTP/1.1 without Host is refused by Node itself
    let text = '';
    socket.setTimeout(3000, () => socket.destroy(new Error('no answer')));
    socket.on('data', (d) => (text += d));
    socket.on('end', () => { socket.end(); resolve(text); });
    socket.on('error', reject);
  });
  assert.match(answer, /^HTTP\/1\.[01] 403 /);
  assert.equal(s.session.reads, 0);
});

test('403: an Origin other than the page', async (t) => {
  const s = await start(t);
  const origins = ['https://example.com', 'null', `https://${PAGE_HOST}`, `http://localhost:${PAGE}`, 'http://127.0.0.1', `http://127.0.0.1:${s.port}`, `${PAGE_ORIGIN}0`, `${PAGE_ORIGIN}.example.com`, `http://example.com/${PAGE_ORIGIN}`];
  for (const origin of origins) {
    await s.refuse(403, '/api/session', { headers: { origin } }, `read, ${origin}`);
    for (const [path, body] of ACTIONS) await s.refuse(403, path, { body, headers: { origin } }, `${path}, ${origin}`);
  }
});

test('403: Sec-Fetch-Site: cross-site, also with the right Host and Origin', async (t) => {
  const s = await start(t);
  for (const headers of [{ 'sec-fetch-site': 'cross-site' }, { 'sec-fetch-site': 'cross-site', origin: PAGE_ORIGIN }]) {
    await s.refuse(403, '/api/session', { headers }, 'read');
    for (const [path, body] of ACTIONS) await s.refuse(403, path, { body, headers }, path);
  }
});

test('405: GET on an action, POST on a read, and other methods', async (t) => {
  const s = await start(t);
  for (const [path] of ACTIONS) await s.refuse(405, path, { method: 'GET' }, `GET ${path}`);
  for (const body of ['{}', PAY_BODY]) await s.refuse(405, '/api/session', { body }, 'POST /api/session');
  for (const method of ['PUT', 'PATCH', 'DELETE']) for (const [path, body] of [...ACTIONS, ['/api/session', '{}'] as const]) await s.refuse(405, path, { method, body }, `${method} ${path}`);
});

test('404: an unknown path', async (t) => {
  const s = await start(t);
  for (const path of ['/', '/api', '/api/', '/api/keys', '/api/pay/1', '/session', '/index.html']) {
    await s.refuse(404, path, { method: 'GET' }, `GET ${path}`);
    await s.refuse(404, path, { body: PAY_BODY }, `POST ${path}`);
  }
});

test('OPTIONS: no preflight is granted, to the page or to another site', async (t) => {
  const s = await start(t);
  for (const origin of [PAGE_ORIGIN, 'https://example.com']) {
    for (const path of ['/api/session', '/api/pay', '/api/auditor', '/api/keys']) {
      const r = await s.send(path, { method: 'OPTIONS', headers: { origin, 'access-control-request-method': 'POST', 'access-control-request-headers': 'content-type' } }); // send() checks that there is no CORS header
      assert.ok(r.status >= 400 && r.status < 500, `${path} ${origin}: ${r.status}`);
    }
  }
  assert.deepEqual([s.session.calls, s.session.reads], [[], 0]);
});

test('a refused request does not block the next one', async (t) => {
  const s = await start(t);
  const refused: [number, Ask][] = [
    [400, { body: '{' }],
    [400, { body: '{"amount":"0","auditor":null}' }],
    [413, { body: PAY_BODY.padEnd(1025) }],
    [415, { body: PAY_BODY, headers: { 'content-type': 'text/plain' } }],
    [403, { body: PAY_BODY, headers: { origin: 'https://example.com' } }],
    [405, { method: 'GET' }],
  ];
  for (const [status, ask] of refused) {
    await s.refuse(status, '/api/pay', ask, String(status));
    assert.equal((await s.send('/api/pay', { body: PAY_BODY })).status, 200, `after ${status}`);
  }
});

// ---- One action at a time. ----

test('409: a second action while one is running. Reads still work and the first is unaffected', async (t) => {
  for (const [path, body] of ACTIONS) {
    const slow = slowSession();
    const s = await start(t, slow.over);
    const first = s.send(path, { body });
    try {
      await slow.running(first);
      for (const [other, otherBody] of ACTIONS) assertError(await s.send(other, { body: otherBody }), 409, `${other} during ${path}`);
      const read = await s.send('/api/session');
      assert.equal(read.status, 200);
      assert.deepEqual(read.json, STATE);
      assert.equal(s.session.calls.length, 1);
    } finally {
      slow.finish.resolve(PAID);
    }
    const r = await first;
    assert.equal(r.status, 200, r.text);
    assert.deepEqual(r.json, path === '/api/pay' ? PAID : SET);
    assert.equal((await s.send(path, { body })).status, 200, 'the next action');
  }
});

test('two actions at the same moment: one 200 and one 409', async (t) => {
  const pairs = [[ACTIONS[0], ACTIONS[0]], [ACTIONS[0], ACTIONS[1]], [ACTIONS[1], ACTIONS[0]], [ACTIONS[1], ACTIONS[1]]];
  for (const pair of pairs) {
    const slow = slowSession();
    const s = await start(t, slow.over);
    const both = pair.map(([path, body]) => s.send(path, { body }));
    await Promise.race([...both, sleep(500, undefined, { ref: false })]); // the refusal comes first; a server that queues is let go
    slow.finish.resolve(PAID);
    const replies = await Promise.all(both);
    assert.deepEqual(replies.map((r) => r.status).sort(), [200, 409], pair.map((p) => p[0]).join(' and '));
    assert.equal(s.session.calls.length, 1);
  }
});

test('an action goes on when its page goes away, and still counts as running', async (t) => {
  const slow = slowSession();
  const s = await start(t, slow.over);
  const leave = new AbortController();
  const first = s.send('/api/pay', { body: PAY_BODY, signal: leave.signal });
  try {
    await slow.running(first);
    leave.abort();
    await assert.rejects(first);
    await sleep(20); // the server hears of the closed connection
    assertError(await s.send('/api/pay', { body: PAY_BODY }), 409);
    assert.equal(s.session.calls.length, 1);
  } finally {
    slow.finish.resolve(PAID);
  }
  await sleep(5);
  assert.equal((await s.send('/api/pay', { body: PAY_BODY })).status, 200);
});

// ---- When the session fails. ----

test('500: a session error is answered without its text, its stack or the input, and the next action is accepted', async (t) => {
  let fail = true;
  const failing = <T>(result: T) => async () => { if (fail) throw new Error('horizon said tx_bad_seq for 4321.0987 at 10.1.2.3'); return result; };
  const s = await start(t, { state: failing(STATE), pay: failing(PAID), setAuditor: failing(SET) });
  const asks: [string, Ask][] = [['/api/session', {}], ['/api/pay', { body: '{"amount":"4321.0987","auditor":1}' }], ['/api/auditor', { body: SET_BODY }]];
  for (const [path, ask] of asks) {
    fail = true;
    const r = await s.send(path, ask);
    assertError(r, 500, path);
    for (const part of ['horizon', 'tx_bad_seq', '4321', '10.1.2.3', 'live-server', 'stack']) assert.ok(!r.text.includes(part), `${path}: ${part}`);
    fail = false;
    assert.equal((await s.send(path, ask)).status, 200, `${path}: the next one`);
  }
});

test('500: an answer with a secret in it is not sent', async (t) => {
  const s = await start(t, {
    state: async () => ({ ...STATE, payments: [{ ...PAYMENT, eventXdr: `AAAA${MARK}AAAA` }] }),
    pay: async () => ({ outcome: 'accepted', payment: { ...PAYMENT, ciphertexts: MARK }, balance: '1' }),
    setAuditor: async () => ({ auditor: 1, allowed: true, tx: MARK }),
  });
  for (const [path, ask] of [['/api/session', {}], ...ACTIONS.map(([p, body]) => [p, { body }] as const)] as [string, Ask][]) {
    const r = await s.send(path, ask);
    assertError(r, 500, path);
    assert.ok(!r.text.includes(MARK), path);
    assert.ok(!JSON.stringify(r.headers).includes(MARK), path);
  }
});

test('a secret in a session error is neither answered nor printed', async (t) => {
  const printed: string[] = [];
  const note = (...args: unknown[]) => { printed.push(args.map((a) => (a instanceof Error ? `${a.message} ${a.stack}` : String(a))).join(' ')); return true; };
  for (const name of ['log', 'info', 'warn', 'error', 'debug'] as const) t.mock.method(console, name, note);
  t.mock.method(process.stderr, 'write', note);
  const { UnknownOutcome } = await serverModule();
  let error: Error = new Error(`bad key ${MARK}`);
  const s = await start(t, { state: async () => { throw error; }, pay: async () => { throw error; } });
  const replies = [await s.send('/api/session'), await s.send('/api/pay', { body: PAY_BODY })];
  error = new UnknownOutcome(`no answer for ${MARK}`);
  replies.push(await s.send('/api/pay', { body: PAY_BODY }));
  for (const r of replies) assert.ok(r.status >= 500 && !r.text.includes(MARK), r.text);
  assert.ok(!printed.join('\n').includes(MARK));
});

test('after an unknown outcome every action is refused with 503, and the session says why', async (t) => {
  const { UnknownOutcome } = await serverModule();
  for (const [failing, failingBody] of ACTIONS) {
    const lost = async () => { throw new UnknownOutcome('no answer for tx 77aa'); };
    const s = await start(t, failing === '/api/pay' ? { pay: lost } : { setAuditor: lost });
    const first = await s.send(failing, { body: failingBody });
    assert.ok(first.status === 500 || first.status === 503, `${failing}: ${first.status}`); // the contract does not fix this one
    assertError(first, first.status, failing);
    assert.match(first.text, /restart/i);
    assert.ok(!first.text.includes('77aa'));

    for (const [path, body] of [...ACTIONS, ...ACTIONS]) {
      const r = await s.send(path, { body });
      assertError(r, 503, `${path} after ${failing}`);
      assert.match(r.text, /restart/i);
    }
    assert.equal(s.session.calls.length, 1, 'the session was asked again');

    const read = await s.send('/api/session');
    assert.equal(read.status, 200, read.text);
    const { stopped, ...rest } = read.json as LiveState;
    const { stopped: _, ...expected } = STATE;
    assert.deepEqual(rest, expected);
    assert.ok(typeof stopped === 'string');
    assert.match(stopped, /restart/i);
    assert.ok(!stopped.includes('77aa'));
  }
});

test('an unknown outcome that arrives after its page went away still stops the session', async (t) => {
  const { UnknownOutcome } = await serverModule();
  const slow = slowSession();
  const s = await start(t, slow.over);
  const leave = new AbortController();
  const first = s.send('/api/pay', { body: PAY_BODY, signal: leave.signal });
  await slow.running(first).finally(() => leave.abort());
  await assert.rejects(first);
  await sleep(20);
  slow.finish.reject(new UnknownOutcome('no answer'));
  await sleep(5);
  assertError(await s.send('/api/pay', { body: PAY_BODY }), 503);
  assert.equal(s.session.calls.length, 1);
});

// ---- Where it listens, and the end. ----

/** Whether something accepts a connection there. */
const accepts = (host: string, port: number) =>
  new Promise<boolean>((resolve) => {
    const socket = connect({ host, port });
    const done = (open: boolean) => { socket.destroy(); resolve(open); };
    socket.setTimeout(500, () => done(false));
    socket.on('connect', () => done(true));
    socket.on('error', () => done(false));
  });

test('it listens on 127.0.0.1 and on no other address of this computer', async (t) => {
  const s = await start(t);
  assert.equal(await accepts('127.0.0.1', s.port), true);
  const others = Object.values(networkInterfaces()).flatMap((i) => i ?? []).map((i) => (i.scopeid ? null : i.address)).filter((a): a is string => a !== null && a !== '127.0.0.1');
  for (const host of new Set(['127.0.0.2', '::1', ...others])) assert.equal(await accepts(host, s.port), false, host);
});

test('port 0 picks a free port; a given port is used; a port in use is an error', async (t) => {
  const { startLive } = await serverModule();
  const a = await start(t);
  assert.ok(Number.isInteger(a.port) && a.port > 0);
  const b = await start(t);
  assert.notEqual(a.port, b.port);
  const options = { pagePort: PAGE, session: a.session, check: { foundIn: () => false } };
  await assert.rejects(startLive({ ...options, port: b.port }));
  await b.close();
  const again = await startLive({ ...options, port: b.port });
  t.after(() => again.close());
  assert.equal(again.port, b.port);
  assert.equal((await send(b.port, '/api/session')).status, 200);
});

test('close() ends it, also when the page kept its connection open', async (t) => {
  const s = await start(t);
  const agent = new Agent({ keepAlive: true });
  t.after(() => agent.destroy());
  assert.equal((await s.send('/api/session', { agent })).status, 200);
  const closed = await Promise.race([s.close().then(() => true), sleep(2000, false, { ref: false })]);
  assert.equal(closed, true, 'close() did not end');
  assert.equal(await accepts('127.0.0.1', s.port), false);
});
