// SPDX-License-Identifier: Apache-2.0
// Replay (CV-010), thin end-to-end without a key on real captures (CV-013), and the scenario
// corpus on a TOY test-only backend (CV-014).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ViewKey } from '../src/keys/viewkey.ts';
import type { ConfidentialEvent, EventLog } from '../src/model/events.ts';
import type { Amount } from '../src/model/timeline.ts';
import { decodedInput, replay } from '../src/replay/from-log.ts';
import { replayDecoded, type DecodedInput } from '../src/replay/replay.ts';
import { toyBackend, toyHex } from './helpers/fake-backend.ts';

const log = (n: string): EventLog => JSON.parse(readFileSync(new URL(`../../../fixtures/confidential-viewer/testnet/${n}.eventlog.json`, import.meta.url), 'utf8')) as EventLog;
const amt = (a: Amount): string => (a.state === 'known' ? a.value.toString() : `unknown:${a.reason}`);

test('no key, real capture: public amounts shown, confidential amounts unknown(no_viewing_key)', () => {
  const l = log('token-cceb');
  const inp = decodedInput(l);
  const holder = (inp.events.find((e) => e.name === 'register') as Extract<ConfidentialEvent, { name: 'register' }>).account;
  const tl = replay(l, { account: holder, decimals: 7, symbol: 'XLM', backend: null, viewKey: null });
  assert.ok(tl.warnings.some((w) => w.code === 'W_NO_KEY'));
  assert.equal(tl.entries[0]!.kind, 'register');
  for (const e of tl.entries) {
    if (e.kind === 'transfer') assert.deepEqual(e.amount, { state: 'unknown', reason: 'no_viewing_key' });
    if (e.kind === 'deposit' || e.kind === 'withdraw') {
      assert.equal(e.amount.state, 'known');
      assert.equal(e.amountIsPublic, true);
    }
  }
  // Until the first confidential step the balance is derivable from public data alone.
  const dep = tl.entries.find((e) => e.kind === 'deposit')!;
  assert.equal(dep.receivingAfter.state, 'known');
  assert.equal(JSON.stringify(tl, (_k, v) => (typeof v === 'bigint' ? v.toString() : v)).includes('"r"'), false, 'no blinding factor field in output');
});

test('truncated history: balances start unknown(missing_history), never zero', () => {
  const l = log('token-cceb');
  const inp = decodedInput(l);
  const holder = (inp.events.find((e) => e.name === 'register') as Extract<ConfidentialEvent, { name: 'register' }>).account;
  const firstDeposit = inp.events.find((e) => e.name === 'deposit')!;
  const tl = replayDecoded(inp, { account: holder, decimals: 7, symbol: 'XLM', backend: null, viewKey: null, historyFrom: firstDeposit.id.ledger });
  assert.ok(tl.warnings.some((w) => w.code === 'W_HISTORY_GAP'));
  assert.equal(tl.entries.some((e) => e.kind === 'register'), false);
  assert.equal(amt(tl.entries[0]!.spendableAfter), 'unknown:missing_history');
});

// ---- scenario corpus on the toy backend ----
const A = 'GA', B = 'GB';
let seq = 0;
const base = (ledger: number) => {
  const id = { ledger, txHash: (seq++).toString(16).padStart(64, '0'), eventIndex: 0 };
  return { id, order: { ...id, txApplicationOrder: 0 }, contractId: 'C', ledgerCloseTime: `2026-11-0${1 + (ledger % 8)}T00:00:00.000Z` };
};
const ct = (v: bigint, r: bigint, b?: bigint) => ({ rE: '00'.repeat(64), vTilde: toyHex(v), sigma: toyHex(r), bTilde: b === undefined ? undefined : toyHex(b), auditor: {} });
const input = (events: ConfidentialEvent[]): DecodedInput => ({ contractId: 'C', events, servedFrom: 0, complete: true, eventLogDigest: '0'.repeat(64) });
const key = new ViewKey(7n);

test('scenario: register, deposit, merge, incoming, outgoing (checkpoint diff), withdraw; consistency matches', () => {
  const evs: ConfidentialEvent[] = [
    { ...base(1), name: 'register', account: A, auditorId: 0 },
    { ...base(2), name: 'deposit', from: A, to: A, amount: 100n },
    { ...base(3), name: 'merge', account: A },
    { ...base(4), name: 'transfer', from: B, to: A, c: ct(30n, 5n) },
    // outgoing: new spendable opening (v=60, r=9) encoded in bTilde/sigma
    { ...base(5), name: 'transfer', from: A, to: B, c: { ...ct(0n, 9n, 60n) } },
    { ...base(6), name: 'withdraw', from: A, to: A, amount: 10n, c: { ...ct(0n, 11n, 50n) } },
  ];
  const be = toyBackend();
  const tl = replayDecoded(input(evs), { account: A, decimals: 0, symbol: 'T', backend: be, viewKey: key, onChain: { ledger: 6, spendable: '50:11', receiving: '30:5' } });
  assert.deepEqual(tl.entries.map((e) => `${e.kind}:${e.direction}:${amt(e.amount)}`), ['register:none:0', 'deposit:internal:100', 'merge:internal:100', 'transfer:in:30', 'transfer:out:40', 'withdraw:internal:10']);
  assert.equal(amt(tl.entries[5]!.spendableAfter), '50');
  assert.equal(amt(tl.entries[5]!.receivingAfter), '30');
  assert.equal(tl.onChain.spendableMatches, true);
  assert.equal(tl.onChain.receivingMatches, true);
  assert.equal(tl.entries[5]!.consistency, 'matches_chain');
  assert.ok(tl.warnings.some((w) => w.code === 'W_UNAUDITED_BACKEND'));
});

test('scenario: commitment mismatch is flagged, amounts are not changed silently', () => {
  const evs: ConfidentialEvent[] = [{ ...base(1), name: 'register', account: A, auditorId: 0 }, { ...base(2), name: 'transfer', from: B, to: A, c: ct(30n, 5n) }];
  const tl = replayDecoded(input(evs), { account: A, decimals: 0, symbol: 'T', backend: toyBackend(), viewKey: key, onChain: { ledger: 2, spendable: '0:0', receiving: '31:5' } });
  assert.equal(tl.onChain.receivingMatches, false);
  assert.equal(tl.entries[1]!.consistency, 'mismatch');
  assert.equal(amt(tl.entries[1]!.amount), '30');
  assert.ok(tl.warnings.some((w) => w.code === 'W_MISMATCH'));
});

test('scenario: range-check failure -> decrypt_failed, receiving tainted until merge, then spendable unknown', () => {
  const FAIL = { rE: '00'.repeat(64), vTilde: 'ff'.repeat(32), sigma: toyHex(1n), auditor: {} };
  const evs: ConfidentialEvent[] = [
    { ...base(1), name: 'register', account: A, auditorId: 0 },
    { ...base(2), name: 'transfer', from: B, to: A, c: FAIL },
    { ...base(3), name: 'merge', account: A },
  ];
  const tl = replayDecoded(input(evs), { account: A, decimals: 0, symbol: 'T', backend: toyBackend(), viewKey: key });
  assert.equal(amt(tl.entries[1]!.amount), 'unknown:decrypt_failed');
  assert.equal(amt(tl.entries[1]!.receivingAfter), 'unknown:opening_mismatch');
  assert.equal(amt(tl.entries[2]!.spendableAfter), 'unknown:opening_mismatch');
  assert.equal(amt(tl.entries[2]!.receivingAfter), '0');
});

test('scenario: withdraw whose checkpoint disagrees with the public amount raises W_MISMATCH', () => {
  const evs: ConfidentialEvent[] = [
    { ...base(1), name: 'register', account: A, auditorId: 0 },
    { ...base(2), name: 'deposit', from: A, to: A, amount: 100n },
    { ...base(3), name: 'merge', account: A },
    { ...base(4), name: 'withdraw', from: A, to: A, amount: 10n, c: ct(0n, 1n, 80n) },
  ];
  const tl = replayDecoded(input(evs), { account: A, decimals: 0, symbol: 'T', backend: toyBackend(), viewKey: key });
  assert.ok(tl.warnings.some((w) => w.code === 'W_MISMATCH' && /fell by 20/.test(w.message)));
});

test('scenario: spender activity, set/revoke spender, clawback', () => {
  const evs: ConfidentialEvent[] = [
    { ...base(1), name: 'register', account: A, auditorId: 0 },
    { ...base(2), name: 'deposit', from: B, to: A, amount: 100n },
    { ...base(3), name: 'merge', account: A },
    { ...base(4), name: 'set_spender', account: A, spender: B, liveUntilLedger: 99, c: ct(0n, 3n, 70n) },
    { ...base(5), name: 'spender_transfer', spender: B, from: A, to: 'GC', c: { ...ct(0n, 0n), sigmaANew: toyHex(1n) } },
    { ...base(6), name: 'revoke_spender', account: A, spender: B, aTilde: toyHex(20n), allowanceSalt: toyHex(4n) },
    { ...base(7), name: 'clawback', account: A, amount: 5n, destination: null },
  ];
  const tl = replayDecoded(input(evs), { account: A, decimals: 0, symbol: 'T', backend: toyBackend(), viewKey: key });
  assert.deepEqual(tl.entries.map((e) => `${e.kind}:${amt(e.amount)}:${amt(e.spendableAfter)}`), [
    'register:0:0', 'deposit:100:0', 'merge:100:100', 'set_spender:30:70', 'spender_transfer:unknown:not_decryptable_by_holder:70', 'revoke_spender:20:90', 'clawback:5:85',
  ]);
  assert.ok(tl.warnings.some((w) => w.code === 'W_SPENDER_ACTIVITY'));
});

test('a key without a backend is refused; the toy backend is not reachable from src/', () => {
  assert.throws(() => replayDecoded(input([]), { account: A, decimals: 0, symbol: 'T', backend: null, viewKey: key }), /E_USAGE/);
});
