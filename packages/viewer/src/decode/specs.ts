// SPDX-License-Identifier: Apache-2.0
// Event wire specification: which Rust fields are topics and which are data, with types.
// Source [P]: OpenZeppelin/stellar-contracts @ ddc327eb92d63709436da3a8455f641c2d5476c5,
// packages/confidential/src/lib.rs (#[contractevent] structs) and src/compliance/mod.rs, read 2026-10-31.
// topic[0] is the event-name Symbol; `#[topic]` fields follow in declaration order; remaining
// fields are the data payload. Whether the data is a ScMap keyed by field name (the
// #[contractevent] default) or a vector is [U] until a real testnet event is decoded (CV-004).
import type { ConfigEventName, EventName } from '../model/events.ts';

export type FieldType = 'address' | 'u32' | 'i128' | 'bool' | 'bytes32' | 'bytes64' | 'option_address';

export interface FieldSpec {
  /** Rust field name (snake_case) as it appears on chain. */
  rust: string;
  type: FieldType;
}

export interface EventSpec {
  /** Topic fields after the name Symbol, in order. */
  topics: FieldSpec[];
  /** Data fields, in declaration order. */
  data: FieldSpec[];
}

const A = (rust: string): FieldSpec => ({ rust, type: 'address' });
const B32 = (rust: string): FieldSpec => ({ rust, type: 'bytes32' });
const B64 = (rust: string): FieldSpec => ({ rust, type: 'bytes64' });
const I128 = (rust: string): FieldSpec => ({ rust, type: 'i128' });
const U32 = (rust: string): FieldSpec => ({ rust, type: 'u32' });

export const EVENT_SPECS: Record<EventName | ConfigEventName, EventSpec> = {
  register: { topics: [A('account')], data: [U32('auditor_id')] },
  deposit: { topics: [A('from'), A('to')], data: [I128('amount')] },
  merge: { topics: [A('account')], data: [] },
  withdraw: {
    topics: [A('from'), A('to')],
    data: [I128('amount'), B64('r_e_point'), B32('sigma'), B32('b_tilde'), B32('b_tilde_aud_s'), B32('r_tilde_aud_s')],
  },
  transfer: {
    topics: [A('from'), A('to')],
    data: [B64('r_e_point'), B32('v_tilde'), B32('sigma'), B32('b_tilde'), B32('v_tilde_aud_r'), B32('r_tilde_aud_r'), B32('v_tilde_aud_s'), B32('b_tilde_aud_s'), B32('r_tilde_aud_s')],
  },
  spender_transfer: {
    topics: [A('spender'), A('from'), A('to')],
    data: [B64('r_e_point'), B32('v_tilde'), B32('sigma_a_new'), B32('v_tilde_aud_r'), B32('r_tilde_aud_r'), B32('v_tilde_aud_s'), B32('a_tilde_aud_s'), B32('r_tilde_aud_s')],
  },
  set_spender: {
    topics: [A('account'), A('spender')],
    data: [U32('live_until_ledger'), B64('r_e_point'), B32('sigma'), B32('b_tilde'), B32('v_tilde_aud_s'), B32('b_tilde_aud_s'), B32('r_tilde_aud_s'), B32('r_a_tilde_aud_s')],
  },
  revoke_spender: { topics: [A('account'), A('spender')], data: [B32('a_tilde'), B32('allowance_salt')] },
  clawback: { topics: [A('account')], data: [I128('amount'), { rust: 'destination', type: 'option_address' }] },
  // Configuration and compliance events: archived, not used for balances.
  underlying_asset_set: { topics: [], data: [A('underlying_asset')] },
  verifier_set: { topics: [], data: [A('verifier')] },
  auditor_set: { topics: [], data: [A('auditor')] },
  address_as_field_set: { topics: [], data: [] }, // fields not read at scaffold time [U]; CV-004
  frozen: { topics: [A('account')], data: [] },
  unfrozen: { topics: [A('account')], data: [] },
  compliance_config_changed: { topics: [], data: [{ rust: 'policy', type: 'option_address' }, { rust: 'sac_passthrough', type: 'bool' }] },
};

const BALANCE_EVENTS: ReadonlySet<string> = new Set(['register', 'deposit', 'merge', 'withdraw', 'transfer', 'spender_transfer', 'set_spender', 'revoke_spender', 'clawback']);

/** Map a topic[0] Symbol to a known event name, or null (config/unknown). */
export function balanceEventName(symbol: string): EventName | null {
  return BALANCE_EVENTS.has(symbol) ? (symbol as EventName) : null;
}

export function isKnownEventSymbol(symbol: string): boolean {
  return Object.hasOwn(EVENT_SPECS, symbol);
}

/** Event roles for recovery (indexer.md "Events in scope" table, wallet-state.md Recovery). */
export const CHECKPOINT_EVENTS: readonly EventName[] = ['withdraw', 'transfer', 'set_spender'];
export const ANCHOR_EVENTS: readonly EventName[] = ['merge', 'clawback'];
