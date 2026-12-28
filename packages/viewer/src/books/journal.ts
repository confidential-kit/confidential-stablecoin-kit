// SPDX-License-Identifier: Apache-2.0
// Journal lines in the activity-ledger journal.csv format, from timeline entries.
//
// Scope and limits (SPEC section 9.3, activity-ledger EXPORTS.md "Journal limitations"):
//  - It is a supporting schedule, not a trial balance.
//  - Only entries with a KNOWN amount AND a USD price get lines. Unknown or unpriced entries are
//    never guessed or zero-filled; they go to unknown.csv / the manifest counts.
//  - Every emitted pair balances exactly (debit == credit), amounts are integer micro-USD.
//  - Account names follow activity-ledger's style: Assets:Crypto:<SYM>, Clearing:<...>.
import type { JournalRow } from '../model/books.ts';
import type { TimelineEntry } from '../model/timeline.ts';
import { fmtUnits } from '../units.ts';

/** USD from integer micro-USD, same rendering as activity-ledger's fmtUsd (trailing zeros trimmed). */
export function fmtUsdMicro(micro: bigint): string {
  return fmtUnits(micro, 6);
}

/** value (base units) * price (micro-USD per whole unit) / 10^decimals, rounded half away from zero. */
export function valueMicro(units: bigint, decimals: number, priceMicro: bigint): bigint {
  const denom = 10n ** BigInt(decimals);
  const num = units * priceMicro;
  const half = denom / 2n;
  return num >= 0n ? (num + half) / denom : -((-num + half) / denom);
}

/** A balanced two-line entry. */
export function pair(date: string, debitAccount: string, creditAccount: string, micro: bigint, memo: string, ref: string): JournalRow[] {
  const v = fmtUsdMicro(micro);
  return [
    { date, account: debitAccount, debitUsd: v, creditUsd: '', memo, ref },
    { date, account: creditAccount, debitUsd: '', creditUsd: v, memo, ref },
  ];
}

export interface JournalOptions {
  symbol: string;
  decimals: number;
  /** micro-USD per whole unit at the event time, or null if unpriced. */
  priceAt: (isoTime: string) => bigint | null;
}

/** Journal role of an entry, or null when it books nothing (register, merge, delegation, spender-only). */
export function journalRole(e: TimelineEntry): 'wrap' | 'unwrap' | 'receipt' | 'payment' | null {
  if (e.kind === 'deposit') return e.direction === 'internal' ? 'wrap' : e.direction === 'in' ? 'receipt' : null;
  if (e.kind === 'withdraw') return e.direction === 'internal' ? 'unwrap' : e.direction === 'out' ? 'payment' : null;
  if (e.kind === 'transfer' || e.kind === 'spender_transfer') return e.direction === 'in' ? 'receipt' : e.direction === 'out' ? 'payment' : null;
  if (e.kind === 'clawback') return 'payment';
  return null;
}

/** TimelineEntry[] -> journal rows (CV-021). Only known AND priced entries produce a balanced pair;
 * everything else is counted by the caller, never guessed. */
export function journalRows(entries: readonly TimelineEntry[], opts: JournalOptions): JournalRow[] {
  const conf = `Assets:Crypto:${opts.symbol}:Confidential`;
  const plain = `Assets:Crypto:${opts.symbol}`;
  const out: JournalRow[] = [];
  for (const e of entries) {
    const role = journalRole(e);
    if (role === null || e.amount.state !== 'known') continue;
    const price = opts.priceAt(e.ledgerCloseTime);
    if (price === null) continue;
    const micro = valueMicro(e.amount.value, opts.decimals, price);
    const date = e.ledgerCloseTime.slice(0, 10);
    const ref = `${e.id.txHash}:${e.id.eventIndex}`;
    const amt = fmtUnits(e.amount.value, opts.decimals);
    if (role === 'wrap') out.push(...pair(date, conf, plain, micro, `wrap ${amt} ${opts.symbol}`, ref));
    if (role === 'unwrap') out.push(...pair(date, plain, conf, micro, `unwrap ${amt} ${opts.symbol}`, ref));
    if (role === 'receipt') out.push(...pair(date, conf, 'Clearing:Confidential receipts', micro, `${e.kind} in ${amt} ${opts.symbol}`, ref));
    if (role === 'payment') out.push(...pair(date, 'Clearing:Confidential payments', conf, micro, `${e.kind} out ${amt} ${opts.symbol}`, ref));
  }
  return out;
}
