// SPDX-License-Identifier: Apache-2.0
// A stand-in for the program behind "Send a payment" (work/CSK-010/API.md), for the browser test.
// It has the same answers and the same checks on Host, Origin and body, and no keys: the caller
// gives it the ciphertexts. It never contacts testnet.
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';

const units = (s) => {
  const [whole, fraction = ''] = s.split('.');
  return BigInt(whole) * 10_000_000n + BigInt(fraction.padEnd(7, '0'));
};
const decimal = (v) => `${v / 10_000_000n}.${String(v % 10_000_000n).padStart(7, '0')}`;

/** `encrypt(units, auditor)` gives the ciphertexts of a payment; `run` is the recorded run file. */
export async function startMock({ run, pagePort, encrypt }) {
  const address = (name) => run.parties[name].account;
  const eventXdr = run.events.find((e) => e.value.auditor).value_xdr;
  const state = {
    contract: run.contract,
    asset: 'DUSD',
    balance: '554.2500000',
    auditors: [1, 2].map((id) => ({ id, address: address(`auditor_${id}`), allowed: id === 1 })),
    payments: [],
    refused: [],
    stopped: null,
  };
  const mock = {
    state,
    /** Actions asked for, as received. */
    asked: [],
    /** Text of an error with which reads are answered too. */
    unreadable: null,
    /** A payment or a change that did not come from the page under test. */
    act: (path, body) => actions[path](body),
    /** Milliseconds that an action takes. */
    delay: 0,
    /**
     * For the next action: `{ status, error, done, stop }` (`done`: it happened all the same; `stop`:
     * the session takes no more), `{ answer }`, a function to call instead of the action before the
     * answer is lost, or 'drop-before' or 'drop-after' it happened.
     */
    next: null,
  };
  let running = false;
  let n = 0;
  const onLedger = (auditor) => ({
    tx: createHash('sha256').update(`mock ${++n}`).digest('hex'),
    ledger: 6_480_000 + n * 7,
    time: new Date(Date.UTC(2026, 11, 28, 9, 0, n * 35)).toISOString(),
    from: address('alice'),
    to: address('bob'),
    auditor: auditor && address(`auditor_${auditor}`),
  });
  const actions = {
    '/api/pay': ({ amount, auditor }) => {
      const v = units(amount);
      const { balance } = state;
      if (v > units(balance)) return { outcome: 'refused-by-issuer', reason: 'over-balance', balance };
      if (auditor && !state.auditors[auditor - 1].allowed) {
        const refused = { ...onLedger(auditor), code: 'Error(Contract, #602) AuditorNotGranted' };
        state.refused.unshift(refused);
        return { outcome: 'refused-by-contract', refused, balance };
      }
      const payment = { ...onLedger(auditor), ciphertexts: encrypt(v, auditor), eventXdr, amount: decimal(v) };
      state.payments.unshift(payment);
      state.balance = decimal(units(balance) - v);
      return { outcome: 'accepted', payment, balance: state.balance };
    },
    '/api/auditor': ({ auditor, allowed }) => {
      const a = state.auditors[auditor - 1];
      const tx = a.allowed === allowed ? null : onLedger(null).tx;
      a.allowed = allowed;
      return { auditor, allowed, tx };
    },
  };

  const server = createServer(async (req, res) => {
    const answer = (status, body) => res.writeHead(status, { 'content-type': 'application/json', 'cache-control': 'no-store' }).end(JSON.stringify(body));
    const { host, origin } = req.headers;
    if (host !== `127.0.0.1:${pagePort}` || (origin !== undefined && origin !== `http://127.0.0.1:${pagePort}`) || req.headers['sec-fetch-site'] === 'cross-site') return answer(403, { error: `Not for ${host} ${origin}.` });
    if (req.url === '/api/session' && req.method === 'GET') return mock.unreadable ? answer(500, { error: mock.unreadable }) : answer(200, state);
    const act = actions[req.url];
    if (!act) return answer(404, { error: 'There is nothing here.' });
    if (req.method !== 'POST') return answer(405, { error: 'Use POST.' });
    if (req.headers['content-type'] !== 'application/json') return answer(415, { error: 'Send JSON.' });
    let text = '';
    for await (const chunk of req) text += chunk;
    const body = JSON.parse(text);
    if (running) return answer(409, { error: 'Another action is running.' });
    mock.asked.push([req.url, body]);
    const { next } = mock;
    mock.next = null;
    running = true;
    await new Promise((r) => setTimeout(r, mock.delay));
    running = false;
    if (next === 'drop-before') return req.socket.destroy();
    if (typeof next === 'function') {
      next();
      return req.socket.destroy();
    }
    if (next?.answer) return answer(200, next.answer);
    if (next?.status) {
      if (next.done) act(body);
      if (next.stop) state.stopped = next.error;
      return answer(next.status, { error: next.error });
    }
    const result = act(body);
    return next === 'drop-after' ? req.socket.destroy() : answer(200, result);
  });
  mock.listen = (port) => new Promise((done, fail) => server.once('error', fail).listen(port, '127.0.0.1', () => done(server.address().port)));
  mock.close = () =>
    new Promise((done) => {
      server.close(done);
      server.closeAllConnections();
    });
  return mock;
}
