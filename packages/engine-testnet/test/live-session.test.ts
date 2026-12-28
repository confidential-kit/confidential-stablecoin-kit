// SPDX-License-Identifier: Apache-2.0
// CSK-010: the order of the steps of a live payment and what counts as done, with fake steps.
// No network, no keys. DEMO-ONLY. The real steps are covered by the testnet run only.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NOT_GRANTED, afterLanding, liveSession, settle, type SessionSteps } from '../live/session.ts';
import { UnknownOutcome } from '../live/server.ts';

const B = { ct: 'c1', from_version: 4 };
const TX = { hash: 'ab'.repeat(32), ledger: 7, created_at: '2026-12-28T10:00:00.000Z' };

/** A session over fake steps, 100 units for Alice; `log` holds what was done, `granted` the contract's grants. */
async function start(over: Partial<SessionSteps<typeof B>> = {}) {
  const f = { log: [] as string[], problems: [] as string[], balance: 1_000_000_000n, granted: new Set(['A2']) };
  let wanted = 0n;
  let named: string | null = null;
  const steps: SessionSteps<typeof B> = {
    contract: 'C', from: 'ALICE', to: 'BOB', auditors: { 1: 'A1', 2: 'A2' },
    balance: () => f.balance,
    record: (a) => { f.log.push('record'); f.balance -= a; },
    isAllowed: async (a) => f.granted.has(a),
    build: async (a, who) => { f.log.push('build'); wanted = a; named = who; return B; },
    check: async () => ({ approve: wanted <= f.balance, sufficient: wanted <= f.balance, amount: String(wanted), hash: 'h' }),
    refusal: async () => (named && !f.granted.has(named) ? 'HostError: Error(Contract, #602)' : null),
    send: async () => { f.log.push('send'); return TX; },
    sendRefused: async () => { f.log.push('sendRefused'); return TX; },
    event: async () => ({ ciphertexts: B.ct, auditor: named, value_xdr: 'AAAA' }),
    holds: async (version, b) => version === B.from_version + f.log.filter((x) => x === 'send').length && b === f.balance,
    setAllowed: async (a, on) => { f.log.push('set'); if (on) f.granted.add(a); else f.granted.delete(a); return TX; },
    report: (e) => f.problems.push(String(e)),
    ...over,
  };
  return { f, s: await liveSession(steps, 1) };
}
const pay = { amount: 125_000_000n, auditor: null } as const;

test('an accepted payment: sent once, then recorded, with the bytes of the event', async () => {
  const { f, s } = await start();
  const r = await s.pay({ ...pay, auditor: 2 });
  const payment = { tx: TX.hash, ledger: 7, time: TX.created_at, from: 'ALICE', to: 'BOB', auditor: 'A2', ciphertexts: 'c1', eventXdr: 'AAAA', amount: '12.5' };
  assert.deepEqual(r, { outcome: 'accepted', payment, balance: '87.5' });
  assert.deepEqual(f.log, ['build', 'send', 'record']);
  assert.deepEqual((await s.state()).payments, [payment]);
});

test('over balance, also when it names an auditor who is not allowed: nothing is sent', async () => {
  const { f, s } = await start();
  for (const auditor of [null, 1] as const) assert.deepEqual(await s.pay({ amount: 1_000_000_001n, auditor }), { outcome: 'refused-by-issuer', reason: 'over-balance', balance: '100' });
  assert.deepEqual(f.log, ['build', 'build']);
});

test('an auditor who is not allowed: the ledger refuses, the balance stays', async () => {
  const { f, s } = await start();
  const r = await s.pay({ ...pay, auditor: 1 });
  assert.equal(r.outcome, 'refused-by-contract');
  assert.equal(r.outcome === 'refused-by-contract' && r.refused.code, NOT_GRANTED);
  assert.deepEqual(f.log, ['build', 'sendRefused']);
  assert.equal((await s.state()).balance, '100');
});

test('a limit of the contract, such as 255 waiting payments, is a refusal and nothing is sent', async () => {
  const { f, s } = await start({ refusal: async () => 'HostError: Error(Contract, #302)' });
  for (const auditor of [null, 1, 2] as const) assert.deepEqual(await s.pay({ ...pay, auditor }), { outcome: 'refused-by-issuer', reason: 'other', balance: '100' });
  assert.deepEqual(f.log, ['build', 'build', 'build']);
});

test('the issuer read another amount, or testnet contradicts itself about the auditor: an error, nothing is sent', async () => {
  const other = await start({ check: async () => ({ approve: true, sufficient: true, amount: '1', hash: 'h' }) });
  await assert.rejects(other.s.pay(pay), /another amount/);
  const stale = await start({ refusal: async () => null });
  await assert.rejects(stale.s.pay({ ...pay, auditor: 1 }), /two different answers/);
  for (const { f } of [other, stale]) assert.deepEqual(f.log, ['build']);
});

test('sending fails: the record does not change, and the kind of error is kept', async () => {
  for (const error of [new Error('expired'), new UnknownOutcome('no answer')]) {
    const { f, s } = await start({ send: async () => { throw error; } });
    await assert.rejects(s.pay(pay), (e) => e === error);
    assert.equal(f.balance, 1_000_000_000n);
    assert.equal(f.problems.length, 1);
  }
});

test('a payment on the ledger that cannot be checked is recorded, and never looks like one to try again', async () => {
  const cases: Partial<SessionSteps<typeof B>>[] = [
    { event: async () => { throw new Error('no event'); } },
    { event: async () => ({ ciphertexts: 'c2', auditor: null, value_xdr: '' }) },
    { event: async () => ({ ciphertexts: 'c1', auditor: 'A2', value_xdr: '' }) },
    { holds: async (version) => version === B.from_version }, // right before the payment, wrong after it
  ];
  for (const over of cases) {
    const { s } = await start(over);
    await assert.rejects(s.pay(pay), (e) => e instanceof UnknownOutcome && e.tx === TX.hash);
    assert.equal((await s.state()).balance, '87.5');
  }
});

test('allow and remove an auditor; already so gives no transaction', async () => {
  const { f, s } = await start();
  assert.deepEqual(await s.setAuditor({ auditor: 2, allowed: true }), { auditor: 2, allowed: true, tx: null });
  assert.deepEqual(await s.setAuditor({ auditor: 1, allowed: true }), { auditor: 1, allowed: true, tx: TX.hash });
  assert.deepEqual(await s.setAuditor({ auditor: 2, allowed: false }), { auditor: 2, allowed: false, tx: TX.hash });
  assert.deepEqual(f.log, ['set', 'set']);
  assert.deepEqual((await s.state()).auditors.map((a) => a.allowed), [true, false]);
});

const now = () => Math.floor(Date.now() / 1000);
const fast = { pollMs: 1, graceMs: 20 };

test('settle: found late is found', async () => {
  let n = 0;
  assert.equal(await settle(async () => ({ found: ++n === 3 ? 'tx' : null, closeTime: now() }), now() + 5, 'x', fast), 'tx');
});

test('settle: not found in a ledger after the time bound is certain, so an ordinary error', async () => {
  const until = now();
  await assert.rejects(settle(async () => ({ found: null, closeTime: until + 1 }), until, 'x', fast), (e) => !(e instanceof UnknownOutcome));
});

test('settle: no answer, or only up to the time bound, is an unknown outcome', async () => {
  const until = now();
  await assert.rejects(settle(async () => { throw new Error('fetch failed'); }, until, 'x', fast), UnknownOutcome);
  await assert.rejects(settle(async () => ({ found: null, closeTime: until }), until, 'x', fast), UnknownOutcome);
});

test('settle: a look that never answers does not hold it past the deadline', async () => {
  const t = Date.now();
  await assert.rejects(settle(() => new Promise(() => {}), now() - 1, 'x', { ...fast, leastMs: 50 }), UnknownOutcome);
  assert.ok(Date.now() - t < 1000);
});

test('settle: it looks at least once, also when the deadline has passed', async () => {
  assert.equal(await settle(async () => ({ found: 'tx', closeTime: 0 }), now() - 500, 'x', fast), 'tx');
});

test('an earlier payment that was missed: the contract holds less than the record, so nothing is signed', async () => {
  const { f, s } = await start({ holds: async () => false });
  await assert.rejects(s.pay(pay), (e) => e instanceof UnknownOutcome && e.tx === undefined);
  assert.deepEqual(f.log, ['build']);
});

test('an exception after the transaction was found is an unknown outcome; the hash is given if it succeeded', () => {
  const bad = () => { throw new Error('odd answer'); };
  assert.equal(afterLanding(TX.hash, true, () => 7), 7);
  assert.throws(() => afterLanding(TX.hash, true, bad), (e) => e instanceof UnknownOutcome && e.tx === TX.hash);
  assert.throws(() => afterLanding(TX.hash, false, bad), (e) => e instanceof UnknownOutcome && e.tx === undefined);
});
