// SPDX-License-Identifier: Apache-2.0
// CSV writing. Same escaping as activity-ledger src/export/csv.ts (quotes when the value contains
// a comma, quote or newline). Every file starts with the G-ZK comment row unless the caller opts
// out and writes the mandatory sidecar instead (SPEC section 9.4).
import { csvBannerRow } from '../banner.ts';
import type { BooksRow, JournalRow, LedgerEventsRow, UnknownRow } from '../model/books.ts';

export function esc(v: string | number | bigint): string {
  const s = String(v);
  return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

export function csvRow(cells: readonly (string | number | bigint)[]): string {
  return cells.map(esc).join(',');
}

export function csvTable(header: readonly string[], rows: readonly (readonly (string | number | bigint)[])[], banner = true): string {
  const lines = [csvRow(header), ...rows.map(csvRow)];
  return (banner ? [csvBannerRow(), ...lines] : lines).join('\n') + '\n';
}

/** Literal rendered for amounts that could not be derived. */
export const UNKNOWN_AMOUNT = 'unknown amount';

export const BOOKS_HEADER = ['date', 'ledger', 'tx', 'event_index', 'kind', 'direction', 'counterparty', 'amount', 'amount_status', 'asset', 'balance_after', 'note'] as const;
export function booksCsv(rows: readonly BooksRow[], banner = true): string {
  return csvTable(BOOKS_HEADER, rows.map((r) => [r.date, r.ledger, r.txHash, r.eventIndex, r.kind, r.direction, r.counterparty, r.amount, r.amountStatus, r.asset, r.balanceAfter, r.note]), banner);
}

/** Identical to activity-ledger EXPORTS.md `events.csv`. */
export const EVENTS_HEADER = ['id', 'time', 'ledger', 'tx', 'kind', 'protocol', 'confidence', 'legs', 'usd_value_of_legs', 'counterparty', 'note'] as const;
export function eventsCsv(rows: readonly LedgerEventsRow[], banner = true): string {
  return csvTable(EVENTS_HEADER, rows.map((r) => [r.id, r.time, r.ledger, r.tx, r.kind, r.protocol, r.confidence, r.legs, r.usdValue, r.counterparty, r.note]), banner);
}

/** Identical to activity-ledger `journal.csv` (src/export/reports.ts journalCsv). */
export const JOURNAL_HEADER = ['date', 'account', 'debit_usd', 'credit_usd', 'memo', 'ref'] as const;
export function journalCsv(rows: readonly JournalRow[], banner = true): string {
  return csvTable(JOURNAL_HEADER, rows.map((r) => [r.date, r.account, r.debitUsd, r.creditUsd, r.memo, r.ref]), banner);
}

export const UNKNOWN_HEADER = ['date', 'ledger', 'tx', 'kind', 'counterparty', 'reason', 'suggestion'] as const;
export function unknownCsv(rows: readonly UnknownRow[], banner = true): string {
  return csvTable(UNKNOWN_HEADER, rows.map((r) => [r.date, r.ledger, r.txHash, r.kind, r.counterparty, r.reason, r.suggestion]), banner);
}
