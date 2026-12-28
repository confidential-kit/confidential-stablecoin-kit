// SPDX-License-Identifier: Apache-2.0
// JSON (de)serialisation of documents that hold bigints (amounts are decimal strings in JSON).
import type { Amount, BalanceTimeline } from './model/timeline.ts';

export function stringifyDoc(doc: unknown): string {
  return JSON.stringify(doc, (_k, v: unknown) => (typeof v === 'bigint' ? v.toString(10) : v), 2) + '\n';
}

function amount(a: Amount | { state: 'known'; value: string }): Amount {
  return a.state === 'known' ? { state: 'known', value: BigInt(a.value) } : a;
}

/** Parse a BalanceTimeline written by `stringifyDoc` (amount values back to bigint). */
export function parseTimeline(text: string): BalanceTimeline {
  const tl = JSON.parse(text) as BalanceTimeline;
  if (tl.schema !== 'cvw-balance-timeline/1') throw new Error(`not a cvw-balance-timeline/1 document (${String(tl.schema)})`);
  for (const e of tl.entries) {
    e.amount = amount(e.amount);
    e.spendableAfter = amount(e.spendableAfter);
    e.receivingAfter = amount(e.receivingAfter);
  }
  return tl;
}
