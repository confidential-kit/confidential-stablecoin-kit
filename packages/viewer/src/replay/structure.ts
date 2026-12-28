// SPDX-License-Identifier: Apache-2.0
// Structural (non-cryptographic) parts of wallet-state replay, from OZ wallet-state.md and
// indexer.md at v0.8.0: total order, de-duplication, per-account attribution from TOPICS, and the
// recovery anchors (latest checkpoint, T0). These are pure functions over decoded events.
import { ANCHOR_EVENTS, CHECKPOINT_EVENTS } from '../decode/specs.ts';
import type { ConfidentialEvent, EventOrderKey } from '../model/events.ts';

/** Total order (ledger, txApplicationOrder, eventIndex). A null txApplicationOrder sorts after any
 * known one in the same ledger and the caller is told the ledger is order-ambiguous. */
export function compareOrder(a: EventOrderKey, b: EventOrderKey): number {
  if (a.ledger !== b.ledger) return a.ledger - b.ledger;
  const ao = a.txApplicationOrder ?? Number.MAX_SAFE_INTEGER;
  const bo = b.txApplicationOrder ?? Number.MAX_SAFE_INTEGER;
  if (ao !== bo) return ao - bo;
  if (a.txHash !== b.txHash) return a.txHash < b.txHash ? -1 : 1;
  return a.eventIndex - b.eventIndex;
}

export function eventKey(k: { ledger: number; txHash: string; eventIndex: number }): string {
  return `${k.ledger}:${k.txHash}:${k.eventIndex}`;
}

/** Sort by the total order and drop duplicates by event id (at-least-once ingestion; RPC/archive seam). */
export function sortAndDedupe<T extends EventOrderKey>(events: readonly T[]): T[] {
  const seen = new Set<string>();
  const out: T[] = [];
  for (const e of [...events].sort(compareOrder)) {
    const k = eventKey(e);
    if (seen.has(k)) continue;
    seen.add(k);
    out.push(e);
  }
  return out;
}

/** Ledgers that contain events with an unknown tx application order together with other events
 * from different transactions: replay order inside them is not guaranteed (warning W_ORDER). */
export function orderAmbiguousLedgers(events: readonly EventOrderKey[]): number[] {
  const byLedger = new Map<number, { hashes: Set<string>; unknown: boolean }>();
  for (const e of events) {
    const s = byLedger.get(e.ledger) ?? { hashes: new Set(), unknown: false };
    s.hashes.add(e.txHash);
    if (e.txApplicationOrder === null) s.unknown = true;
    byLedger.set(e.ledger, s);
  }
  return [...byLedger.entries()].filter(([, s]) => s.unknown && s.hashes.size > 1).map(([l]) => l).sort((a, b) => a - b);
}

/** Accounts named in the event's topics (attribution MUST come from topics, never the tx source). */
export function involvedAccounts(e: ConfidentialEvent): string[] {
  switch (e.name) {
    case 'register':
    case 'merge':
    case 'clawback':
      return [e.account];
    case 'deposit':
    case 'withdraw':
    case 'transfer':
      return [...new Set([e.from, e.to])];
    case 'spender_transfer':
      return [...new Set([e.spender, e.from, e.to])];
    case 'set_spender':
    case 'revoke_spender':
      return [...new Set([e.account, e.spender])];
  }
}

export function eventsForAccount(events: readonly ConfidentialEvent[], account: string): ConfidentialEvent[] {
  return events.filter((e) => involvedAccounts(e).includes(account));
}

/** Is this event a spend-boundary checkpoint FOR `account` (it publishes (b_tilde, sigma) for the
 * account's spendable balance)? withdraw/transfer count only when the account is the sender. */
export function isCheckpointFor(e: ConfidentialEvent, account: string): boolean {
  if (!CHECKPOINT_EVENTS.includes(e.name)) return false;
  switch (e.name) {
    case 'withdraw':
    case 'transfer':
      return e.from === account;
    case 'set_spender':
      return e.account === account;
    default:
      return false;
  }
}

export function isAnchorFor(e: ConfidentialEvent, account: string): boolean {
  if (!ANCHOR_EVENTS.includes(e.name)) return false;
  return (e.name === 'merge' || e.name === 'clawback') && e.account === account;
}

export interface RecoveryWindow {
  /** Index into `events` of the latest checkpoint for the account, or -1 if none since register. */
  checkpoint: number;
  /** Index of T0: latest merge/clawback at or before the checkpoint, else the register event; -1 if neither exists in the log. */
  t0: number;
  /** True when no register event was served (history before the served window is missing). */
  missingRegister: boolean;
}

/** wallet-state.md Recovery steps 1 and 5 over an ordered, account-attributed event list. */
export function findRecoveryWindow(events: readonly ConfidentialEvent[], account: string): RecoveryWindow {
  let checkpoint = -1;
  events.forEach((e, i) => {
    if (isCheckpointFor(e, account)) checkpoint = i;
  });
  const limit = checkpoint === -1 ? events.length - 1 : checkpoint;
  let t0 = -1;
  for (let i = limit; i >= 0; i--) {
    const e = events[i]!;
    if (isAnchorFor(e, account)) {
      t0 = i;
      break;
    }
  }
  const registerIdx = events.findIndex((e) => e.name === 'register' && e.account === account);
  if (t0 === -1) t0 = registerIdx;
  return { checkpoint, t0, missingRegister: registerIdx === -1 };
}
