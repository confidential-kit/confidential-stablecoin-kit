// SPDX-License-Identifier: Apache-2.0
// Event decoder (CV-004). Wire format confirmed against real testnet events on 2026-11-08 [P]:
// topic[0] is the snake_case event-name Symbol, `#[topic]` fields follow as topics in declaration
// order, and the data is an ScMap keyed by the Rust field name (soroban-sdk 28 `#[contractevent]`
// map format). An `Option` field that is None is left out of the map. See docs/event-layout.md.
// XDR parsing uses @stellar/stellar-sdk; this module does no cryptography.
import { scValToNative, xdr } from '@stellar/stellar-sdk';
import { ViewerError } from '../errors.ts';
import type { Ciphertexts, ConfidentialEvent, EventName, RawChainEvent } from '../model/events.ts';
import { CONFIG_EVENT_NAMES } from '../model/events.ts';
import { balanceEventName, EVENT_SPECS, type FieldSpec } from './specs.ts';

export interface DecodeResult {
  event: ConfidentialEvent | null;
  /** Non-null when the event is not one the viewer decodes (config events or unknown symbols). */
  skipped: { symbol: string; reason: 'config_event' | 'unknown_symbol' } | null;
}

type FieldValue = string | number | bigint | boolean | null;

function parseScVal(b64: string, where: string): xdr.ScVal {
  try {
    return xdr.ScVal.fromXDR(b64, 'base64');
  } catch (e) {
    throw new ViewerError('E_DECODE', `${where}: malformed XDR (${(e as Error).message})`);
  }
}

function toHex(bytes: Uint8Array): string {
  let s = '';
  for (const b of bytes) s += b.toString(16).padStart(2, '0');
  return s;
}

function convert(spec: FieldSpec, native: unknown, where: string): FieldValue {
  const bad = (): never => {
    throw new ViewerError('E_DECODE', `${where}.${spec.rust}: expected ${spec.type}`);
  };
  switch (spec.type) {
    case 'address':
      return typeof native === 'string' && /^[GCM][A-Z2-7]{55,}$/.test(native) ? native : bad();
    case 'option_address':
      if (native === null || native === undefined) return null;
      return typeof native === 'string' && /^[GCM][A-Z2-7]{55,}$/.test(native) ? native : bad();
    case 'u32':
      return typeof native === 'number' && Number.isInteger(native) && native >= 0 ? native : bad();
    case 'i128':
      return typeof native === 'bigint' ? native : bad();
    case 'bool':
      return typeof native === 'boolean' ? native : bad();
    case 'bytes32':
    case 'bytes64': {
      const n = spec.type === 'bytes32' ? 32 : 64;
      return native instanceof Uint8Array && native.length === n ? toHex(native) : bad();
    }
  }
}

/** Decode one raw event. Total: malformed XDR or a layout that does not match `EVENT_SPECS`
 * throws ViewerError('E_DECODE'); an unknown symbol is reported in `skipped`, never dropped. */
export function decodeEvent(raw: RawChainEvent): DecodeResult {
  const where = `event ${raw.ledger}:${raw.txHash.slice(0, 12)}:${raw.eventIndex}`;
  if (raw.topicsXdr.length === 0) throw new ViewerError('E_DECODE', `${where}: no topics`);
  const t0 = scValToNative(parseScVal(raw.topicsXdr[0]!, where)) as unknown;
  const symbol = typeof t0 === 'string' ? t0 : String(t0);
  const name = balanceEventName(symbol);
  if (name === null) {
    const isConfig = (CONFIG_EVENT_NAMES as readonly string[]).includes(symbol);
    return { event: null, skipped: { symbol, reason: isConfig ? 'config_event' : 'unknown_symbol' } };
  }
  const spec = EVENT_SPECS[name];
  if (raw.topicsXdr.length !== spec.topics.length + 1) {
    throw new ViewerError('E_DECODE', `${where}: ${name} expects ${spec.topics.length + 1} topics, got ${raw.topicsXdr.length}`);
  }
  const f: Record<string, FieldValue> = {};
  spec.topics.forEach((s, i) => {
    f[s.rust] = convert(s, scValToNative(parseScVal(raw.topicsXdr[i + 1]!, where)), where);
  });
  const data = parseScVal(raw.dataXdr, where);
  if (data.type !== 'scvMap') throw new ViewerError('E_DECODE', `${where}: data is ${data.type}, expected an ScMap`);
  const map = (scValToNative(data) ?? {}) as Record<string, unknown>;
  const known = new Set(spec.data.map((s) => s.rust));
  for (const k of Object.keys(map)) {
    if (!known.has(k)) throw new ViewerError('E_DECODE', `${where}: unexpected data field "${k}" in ${name} (layout drift?)`);
  }
  for (const s of spec.data) {
    if (!(s.rust in map) && s.type !== 'option_address') throw new ViewerError('E_DECODE', `${where}: ${name} lacks data field "${s.rust}"`);
    f[s.rust] = convert(s, map[s.rust], where);
  }
  return { event: build(name, f, raw), skipped: null };
}

const str = (v: FieldValue): string => v as string;
const big = (v: FieldValue): bigint => v as bigint;

function cipher(f: Record<string, FieldValue>): Ciphertexts {
  const c: Ciphertexts = { rE: str(f['r_e_point'] ?? null), auditor: {} };
  if (f['v_tilde'] != null) c.vTilde = str(f['v_tilde']);
  if (f['sigma'] != null) c.sigma = str(f['sigma']);
  if (f['sigma_a_new'] != null) c.sigmaANew = str(f['sigma_a_new']);
  if (f['b_tilde'] != null) c.bTilde = str(f['b_tilde']);
  for (const [k, v] of Object.entries(f)) if (k.includes('_aud_') && v != null) c.auditor[k] = str(v);
  return c;
}

function build(name: EventName, f: Record<string, FieldValue>, raw: RawChainEvent): ConfidentialEvent {
  const base = {
    id: { ledger: raw.ledger, txHash: raw.txHash, eventIndex: raw.eventIndex },
    order: { ledger: raw.ledger, txHash: raw.txHash, eventIndex: raw.eventIndex, txApplicationOrder: raw.txApplicationOrder },
    contractId: raw.contractId,
    ledgerCloseTime: raw.ledgerCloseTime,
  };
  switch (name) {
    case 'register':
      return { ...base, name, account: str(f['account']!), auditorId: f['auditor_id'] as number };
    case 'deposit':
      return { ...base, name, from: str(f['from']!), to: str(f['to']!), amount: big(f['amount']!) };
    case 'merge':
      return { ...base, name, account: str(f['account']!) };
    case 'withdraw':
      return { ...base, name, from: str(f['from']!), to: str(f['to']!), amount: big(f['amount']!), c: cipher(f) };
    case 'transfer':
      return { ...base, name, from: str(f['from']!), to: str(f['to']!), c: cipher(f) };
    case 'spender_transfer':
      return { ...base, name, spender: str(f['spender']!), from: str(f['from']!), to: str(f['to']!), c: cipher(f) };
    case 'set_spender':
      return { ...base, name, account: str(f['account']!), spender: str(f['spender']!), liveUntilLedger: f['live_until_ledger'] as number, c: cipher(f) };
    case 'revoke_spender':
      return { ...base, name, account: str(f['account']!), spender: str(f['spender']!), aTilde: str(f['a_tilde']!), allowanceSalt: str(f['allowance_salt']!) };
    case 'clawback':
      return { ...base, name, account: str(f['account']!), amount: big(f['amount']!), destination: (f['destination'] ?? null) as string | null };
  }
}

/** Decode every event of a log; returns decoded events plus a tally of skipped symbols. */
export function decodeAll(raws: readonly RawChainEvent[]): { events: ConfidentialEvent[]; skipped: Record<string, number> } {
  const events: ConfidentialEvent[] = [];
  const skipped: Record<string, number> = {};
  for (const r of raws) {
    const d = decodeEvent(r);
    if (d.event) events.push(d.event);
    else if (d.skipped) skipped[d.skipped.symbol] = (skipped[d.skipped.symbol] ?? 0) + 1;
  }
  return { events, skipped };
}
