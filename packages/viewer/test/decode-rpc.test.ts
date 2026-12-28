// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { Address, Keypair, nativeToScVal, xdr } from '@stellar/stellar-sdk';
import { decodeAll, decodeEvent } from '../src/decode/decode.ts';
import { ViewerError } from '../src/errors.ts';
import type { EventLog, RawChainEvent } from '../src/model/events.ts';
import { ledgerOfCursor, RpcEventSource, toRawChainEvent, type RpcEvent } from '../src/sources/rpc.ts';

const FIX = new URL('../../../fixtures/confidential-viewer/testnet/', import.meta.url);
const load = (n: string): EventLog => JSON.parse(readFileSync(new URL(n, FIX), 'utf8')) as EventLog;

test('every captured testnet event decodes with the strict v0.8.0 layout (CV-004)', () => {
  const files = readdirSync(FIX).filter((f) => f.endsWith('.eventlog.json'));
  assert.ok(files.length >= 4);
  for (const f of files) {
    const log = load(f);
    const { events, skipped } = decodeAll(log.events);
    const balanceSymbols = log.events.length - Object.values(skipped).reduce((a, b) => a + b, 0);
    assert.equal(events.length, balanceSymbols, f);
    for (const k of Object.keys(skipped)) assert.match(k, /_set$|config_changed$/, `${f}: only config events may be skipped`);
  }
});

test('a captured deposit decodes to its public amount and topics', () => {
  const log = load('token-ccw2.eventlog.json');
  const raw = log.events.find((e) => e.txHash.startsWith('7498959b6c14'))!;
  const { event } = decodeEvent(raw);
  assert.equal(event?.name, 'deposit');
  if (event?.name !== 'deposit') return;
  assert.equal(event.amount, 100_000_000n);
  assert.equal(event.from, event.to);
  assert.equal(raw.txApplicationOrder, 3);
});

test('transfers carry 64-byte R_e and 32-byte ciphertexts, auditor fields archived separately', () => {
  const { events } = decodeAll(load('token-cceb.eventlog.json').events);
  const t = events.find((e) => e.name === 'transfer');
  assert.ok(t && t.name === 'transfer');
  if (t?.name !== 'transfer') return;
  assert.equal(t.c.rE.length, 128);
  assert.equal(t.c.vTilde?.length, 64);
  assert.equal(t.c.bTilde?.length, 64);
  assert.deepEqual(Object.keys(t.c.auditor).sort(), ['b_tilde_aud_s', 'r_tilde_aud_s', 'r_tilde_aud_r', 'v_tilde_aud_r', 'v_tilde_aud_s'].sort());
});

const raw = (topics: xdr.ScVal[], data: xdr.ScVal): RawChainEvent => ({
  ledger: 1, txHash: 'aa'.repeat(32), eventIndex: 0, txApplicationOrder: 1, contractId: 'C', ledgerCloseTime: '2026-11-08T00:00:00.000Z',
  topicsXdr: topics.map((t) => t.toXDR('base64')), dataXdr: data.toXDR('base64'), source: 'file',
});
const G = Keypair.random().publicKey();

test('unknown symbols are reported as skipped, never dropped', () => {
  const d = decodeEvent(raw([xdr.ScVal.scvSymbol('mint')], nativeToScVal({})));
  assert.equal(d.event, null);
  assert.deepEqual(d.skipped, { symbol: 'mint', reason: 'unknown_symbol' });
});

test('layout drift fails closed with E_DECODE', () => {
  const extra = raw([xdr.ScVal.scvSymbol('deposit'), new Address(G).toScVal(), new Address(G).toScVal()], nativeToScVal({ amount: nativeToScVal(5n, { type: 'i128' }), extra: 1 }));
  assert.throws(() => decodeEvent(extra), (e: unknown) => e instanceof ViewerError && e.code === 'E_DECODE' && /unexpected data field/.test(e.message));
  const missing = raw([xdr.ScVal.scvSymbol('deposit'), new Address(G).toScVal(), new Address(G).toScVal()], nativeToScVal({}));
  assert.throws(() => decodeEvent(missing), /lacks data field "amount"/);
  const topics = raw([xdr.ScVal.scvSymbol('deposit'), new Address(G).toScVal()], nativeToScVal({}));
  assert.throws(() => decodeEvent(topics), /expects 3 topics/);
  const bad = { ...topics, dataXdr: '!!notxdr' };
  assert.throws(() => decodeEvent(bad), (e: unknown) => e instanceof ViewerError && e.code === 'E_DECODE');
});

// ---- RPC source (CV-006) with a fake fetch ----
const ev = (ledger: number, i: number): RpcEvent => ({
  type: 'contract', ledger, ledgerClosedAt: '2026-11-02T15:21:30Z', contractId: 'C', id: `${(BigInt(ledger) << 32n).toString().padStart(19, '0')}-${String(i).padStart(10, '0')}`,
  txHash: 'ab'.repeat(32), transactionIndex: 2, operationIndex: 0, topic: ['AAAADwAAAAVtZXJnZQAAAA=='], value: 'AAAAEQAAAAEAAAAA',
});
const cursorAt = (ledger: number): string => `${(BigInt(ledger) << 32n).toString().padStart(19, '0')}-0000000000`;

function fakeRpc(pages: { events: RpcEvent[]; cursor: string }[], health = { status: 'healthy', latestLedger: 1000, oldestLedger: 500, ledgerRetentionWindow: 500 }, faults: number[] = []) {
  const calls: { method: string; params: unknown }[] = [];
  let n = 0;
  let page = 0;
  const impl = (async (_url: string, init: { body: string }) => {
    const body = JSON.parse(init.body) as { method: string; params?: unknown };
    calls.push({ method: body.method, params: body.params });
    const k = n++;
    if (faults.includes(k)) return new Response('busy', { status: k % 2 ? 503 : 429 });
    if (body.method === 'getHealth') return Response.json({ jsonrpc: '2.0', id: 1, result: health });
    const p = pages[page++] ?? { events: [], cursor: cursorAt(health.latestLedger) };
    return Response.json({ jsonrpc: '2.0', id: 1, result: { ...p, latestLedger: health.latestLedger } });
  }) as unknown as typeof fetch;
  return { impl, calls };
}
const opts = (impl: typeof fetch) => ({ fetchImpl: impl, minIntervalMs: 0, backoffMs: 0, sleep: async () => {}, pageLimit: 2 });

test('getEvents pages by cursor through empty pages until the end ledger', async () => {
  const { impl, calls } = fakeRpc([
    { events: [ev(600, 0), ev(600, 1)], cursor: cursorAt(600) },
    { events: [], cursor: cursorAt(700) },
    { events: [ev(800, 0)], cursor: cursorAt(800) },
    { events: [], cursor: cursorAt(1000) },
  ]);
  const r = await new RpcEventSource('http://rpc', opts(impl)).fetch({ contractId: 'C', account: null, range: { from: 600, to: 1000 } });
  assert.equal(r.events.length, 3);
  assert.deepEqual(r.gaps, []);
  assert.equal(r.events[0]!.txApplicationOrder, 2);
  const ge = calls.filter((c) => c.method === 'getEvents');
  assert.equal(ge.length, 4);
  assert.ok(!('startLedger' in (ge[1]!.params as object)), 'cursor pages carry no ledger range');
});

test('a range below the retention window is reported as a gap, not truncated silently', async () => {
  const { impl, calls } = fakeRpc([{ events: [ev(900, 0)], cursor: cursorAt(1000) }]);
  const r = await new RpcEventSource('http://rpc', opts(impl)).fetch({ contractId: 'C', account: null, range: { from: 100, to: 1000 } });
  assert.deepEqual(r.gaps, [{ from: 100, to: 529 }]);
  assert.deepEqual(r.served, [{ from: 530, to: 1000 }]);
  assert.equal((calls[1]!.params as { startLedger: number }).startLedger, 530);
});

test('429 and 5xx are retried; RPC errors are not', async () => {
  const { impl } = fakeRpc([{ events: [], cursor: cursorAt(1000) }], undefined, [0, 1]);
  const r = await new RpcEventSource('http://rpc', opts(impl)).fetch({ contractId: 'C', account: null, range: { from: 600, to: 1000 } });
  assert.equal(r.events.length, 0);
  const err = (async () => Response.json({ jsonrpc: '2.0', id: 1, error: { code: -32600, message: 'startLedger must be within the ledger range' } })) as unknown as typeof fetch;
  await assert.rejects(new RpcEventSource('http://rpc', opts(err)).health(), /E_SOURCE_UNAVAILABLE.*-32600/);
  const junk = (async () => new Response('<html>')) as unknown as typeof fetch;
  await assert.rejects(new RpcEventSource('http://rpc', { ...opts(junk), maxRetries: 1 }).health(), /malformed JSON/);
});

test('cursor and id parsing', () => {
  assert.equal(ledgerOfCursor('0023716165163446272-0000000000'), 5521850);
  const r = toRawChainEvent(ev(5521850, 7));
  assert.equal(r.eventIndex, 7);
  assert.equal(r.ledgerCloseTime, '2026-11-02T15:21:30.000Z');
  assert.throws(() => toRawChainEvent({ ...ev(1, 0), id: 'x' }), /malformed/);
});
