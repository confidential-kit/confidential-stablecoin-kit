// SPDX-License-Identifier: Apache-2.0
// CSK-010, after the reviews: what the page is told when the session stops. Real HTTP on 127.0.0.1,
// fake session, no testnet. DEMO-ONLY.
import assert from 'node:assert/strict';
import { test, type TestContext } from 'node:test';
import { UnknownOutcome, startLive, type LiveSession, type PayResult } from '../live/server.ts';

const TX = 'ab'.repeat(32);
const SECRET = 'cd'.repeat(32); // stands for a key: the fake check looks for it

async function start(t: TestContext, pay: LiveSession['pay']) {
  const session: LiveSession = {
    state: async () => ({ contract: 'C', asset: 'DUSD', balance: '1', auditors: [], payments: [], refused: [], stopped: null }),
    pay,
    setAuditor: async () => assert.fail('not asked for'),
  };
  const live = await startLive({ port: 0, pagePort: 4173, session, check: { foundIn: (text) => text.includes(SECRET) } });
  t.after(() => live.close());
  const url = `http://127.0.0.1:${live.port}/api`;
  const send = async () => {
    const r = await fetch(`${url}/pay`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: '{"amount":"1","auditor":null}' });
    return { status: r.status, error: ((await r.json()) as { error: string }).error };
  };
  const stopped = async () => ((await (await fetch(`${url}/session`)).json()) as { stopped: string }).stopped;
  return { send, stopped };
}

test('a payment that is on the ledger but could not be checked: 503 and stopped give its hash, and no other text', async (t) => {
  const s = await start(t, async () => { throw new UnknownOutcome('rpc said 10.1.2.3', { tx: TX }); });
  for (const { status, error } of [await s.send(), await s.send()]) {
    assert.equal(status, 503);
    assert.ok(error.includes(TX) && /on the ledger/.test(error) && /restarted\.$/.test(error), error);
    assert.ok(!error.includes('10.1.2.3'), error);
    assert.equal(await s.stopped(), error);
  }
});

test('a tx that is not 64 lowercase hex, or is a key, is not given', async (t) => {
  for (const tx of ['odd text', TX.toUpperCase(), `${TX}\n`, `${TX}00`, SECRET]) {
    const s = await start(t, async () => { throw new UnknownOutcome('x', { tx }); });
    const { status, error } = await s.send();
    assert.equal(status, 503);
    assert.match(error, /^It is not certain what the last action did/);
    assert.ok(!error.includes(tx), error);
  }
});

test('an answer held back says that what was asked for may have been done', async (t) => {
  const s = await start(t, async () => ({ outcome: 'accepted', balance: SECRET }) as unknown as PayResult);
  const { status, error } = await s.send();
  assert.equal(status, 500);
  assert.match(error, /may have been done/);
  assert.match(error, /restarted\.$/);
  assert.equal(await s.stopped(), error);
});
