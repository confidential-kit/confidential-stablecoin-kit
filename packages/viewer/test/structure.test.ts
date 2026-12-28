// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import type { ConfidentialEvent, EventOrderKey } from '../src/model/events.ts';
import { compareOrder, eventsForAccount, findRecoveryWindow, involvedAccounts, isCheckpointFor, orderAmbiguousLedgers, sortAndDedupe } from '../src/replay/structure.ts';

const ME = 'GME';
const OTHER = 'GOTHER';
const C = { rE: '', auditor: {} };
let n = 0;
function base(name: ConfidentialEvent['name'], ledger: number, order: number | null = 0) {
  n += 1;
  const id = { ledger, txHash: n.toString(16).padStart(64, '0'), eventIndex: 0 };
  return { id, order: { ...id, txApplicationOrder: order }, contractId: 'C', ledgerCloseTime: '2026-10-31T00:00:00Z', name };
}
const register = (ledger: number): ConfidentialEvent => ({ ...base('register', ledger), name: 'register', account: ME, auditorId: 1 });
const deposit = (ledger: number): ConfidentialEvent => ({ ...base('deposit', ledger), name: 'deposit', from: OTHER, to: ME, amount: 5n });
const merge = (ledger: number): ConfidentialEvent => ({ ...base('merge', ledger), name: 'merge', account: ME });
const transferIn = (ledger: number): ConfidentialEvent => ({ ...base('transfer', ledger), name: 'transfer', from: OTHER, to: ME, c: C });
const transferOut = (ledger: number): ConfidentialEvent => ({ ...base('transfer', ledger), name: 'transfer', from: ME, to: OTHER, c: C });
const withdraw = (ledger: number): ConfidentialEvent => ({ ...base('withdraw', ledger), name: 'withdraw', from: ME, to: ME, amount: 1n, c: C });
const clawback = (ledger: number): ConfidentialEvent => ({ ...base('clawback', ledger), name: 'clawback', account: ME, amount: 1n, destination: null });

test('total order is (ledger, tx order, event index) and duplicates collapse', () => {
  const a: EventOrderKey = { ledger: 5, txHash: 'aa', eventIndex: 0, txApplicationOrder: 2 };
  const b: EventOrderKey = { ledger: 5, txHash: 'bb', eventIndex: 0, txApplicationOrder: 1 };
  const c: EventOrderKey = { ledger: 4, txHash: 'cc', eventIndex: 3, txApplicationOrder: 9 };
  assert.ok(compareOrder(c, b) < 0 && compareOrder(b, a) < 0);
  const out = sortAndDedupe([a, b, c, { ...a }]);
  assert.deepEqual(out.map((e) => e.txHash), ['cc', 'bb', 'aa']);
});

test('unknown tx order sorts last within a ledger and is flagged when transactions interleave', () => {
  const known: EventOrderKey = { ledger: 7, txHash: 'k', eventIndex: 0, txApplicationOrder: 4 };
  const unknown: EventOrderKey = { ledger: 7, txHash: 'u', eventIndex: 0, txApplicationOrder: null };
  assert.ok(compareOrder(known, unknown) < 0);
  assert.deepEqual(orderAmbiguousLedgers([known, unknown]), [7]);
  assert.deepEqual(orderAmbiguousLedgers([unknown, { ...unknown, eventIndex: 1 }]), []);
});

test('attribution comes from topics', () => {
  assert.deepEqual(involvedAccounts(transferIn(1)).sort(), [ME, OTHER].sort());
  const st: ConfidentialEvent = { ...base('spender_transfer', 2), name: 'spender_transfer', spender: 'GSP', from: ME, to: OTHER, c: C };
  assert.deepEqual(involvedAccounts(st).sort(), ['GSP', ME, OTHER].sort());
  assert.equal(eventsForAccount([transferIn(1), { ...base('merge', 2), name: 'merge', account: OTHER }], ME).length, 1);
});

test('checkpoint events: withdraw/transfer only count for the sender; set_spender for the owner', () => {
  assert.ok(isCheckpointFor(transferOut(1), ME));
  assert.ok(!isCheckpointFor(transferIn(1), ME));
  assert.ok(isCheckpointFor(withdraw(1), ME));
  const ss: ConfidentialEvent = { ...base('set_spender', 3), name: 'set_spender', account: ME, spender: 'GSP', liveUntilLedger: 99, c: C };
  assert.ok(isCheckpointFor(ss, ME));
  assert.ok(!isCheckpointFor(merge(1), ME));
});

test('recovery window: latest checkpoint, T0 = last merge/clawback at or before it', () => {
  const evs = [register(1), deposit(2), merge(3), transferIn(4), transferOut(5), clawback(6), withdraw(7), transferIn(8)];
  const w = findRecoveryWindow(evs, ME);
  assert.equal(w.checkpoint, 6); // withdraw at index 6
  assert.equal(w.t0, 5); // clawback at index 5, before the checkpoint
  assert.equal(w.missingRegister, false);
});

test('recovery window without a checkpoint falls back to the last anchor, then to register', () => {
  const a = findRecoveryWindow([register(1), deposit(2), merge(3), transferIn(4)], ME);
  assert.equal(a.checkpoint, -1);
  assert.equal(a.t0, 2);
  const b = findRecoveryWindow([register(1), deposit(2)], ME);
  assert.deepEqual([b.checkpoint, b.t0], [-1, 0]);
});

test('missing register is reported, not hidden', () => {
  const w = findRecoveryWindow([deposit(2), transferIn(3)], ME);
  assert.equal(w.missingRegister, true);
  assert.equal(w.t0, -1);
});

test('self-transfer is both a checkpoint and an incoming transfer for the account', () => {
  const self: ConfidentialEvent = { ...base('transfer', 9), name: 'transfer', from: ME, to: ME, c: C };
  assert.ok(isCheckpointFor(self, ME));
  assert.ok(involvedAccounts(self).length === 1);
});
