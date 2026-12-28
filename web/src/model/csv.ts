// SPDX-License-Identifier: Apache-2.0
// CSV of the opened payments. Pure.
import type { AppData } from './data.ts';
import { formatUnits, type OpenResult } from './open.ts';

/** One cell. A cell that a spreadsheet would run as a formula gets a leading apostrophe. */
export function cell(value: string): string {
  const safe = /^[=+\-@\t\r]/.test(value) ? `'${value}` : value;
  return /[",\r\n]/.test(safe) ? `"${safe.replaceAll('"', '""')}"` : safe;
}

export const toCsv = (rows: string[][]): string => rows.map((r) => r.map(cell).join(',') + '\r\n').join('');

/** Only the payments that the key opened. */
export function openedCsv(data: AppData, results: OpenResult[]): string {
  const rows = results.flatMap((r) => {
    const p = data.accepted.find((x) => x.tx === r.tx);
    return p && r.status === 'opened' && r.amount !== null ? [[p.time, String(p.ledger), p.from, p.to, p.auditor ?? '', formatUnits(r.amount), data.asset, p.tx, data.contract]] : [];
  });
  return toCsv([['time_utc', 'ledger', 'from', 'to', 'auditor', 'amount', 'asset', 'transaction', 'contract'], ...rows]);
}
