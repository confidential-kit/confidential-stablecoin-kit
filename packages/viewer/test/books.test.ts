// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BOOKS_HEADER, EVENTS_HEADER, JOURNAL_HEADER, UNKNOWN_AMOUNT, booksCsv, csvRow, esc, journalCsv } from '../src/books/csv.ts';
import { fmtUsdMicro, pair, valueMicro } from '../src/books/journal.ts';
import { csvBannerRow } from '../src/banner.ts';

test('csv escaping follows activity-ledger', () => {
  assert.equal(esc('plain'), 'plain');
  assert.equal(esc('a,b'), '"a,b"');
  assert.equal(esc('say "hi"'), '"say ""hi"""');
  assert.equal(csvRow(['x', 1, 2n]), 'x,1,2');
});

test('headers are byte-identical to activity-ledger EXPORTS.md / reports.ts', () => {
  assert.equal(JOURNAL_HEADER.join(','), 'date,account,debit_usd,credit_usd,memo,ref');
  assert.equal(EVENTS_HEADER.join(','), 'id,time,ledger,tx,kind,protocol,confidence,legs,usd_value_of_legs,counterparty,note');
  assert.equal(BOOKS_HEADER.length, 12);
});

test('every csv starts with the G-ZK comment row unless explicitly turned off', () => {
  const rows = [{ date: 'd', ledger: 1, txHash: 'h', eventIndex: 0, kind: 'transfer', direction: 'in' as const, counterparty: 'G', amount: UNKNOWN_AMOUNT, amountStatus: 'unknown' as const, asset: 'SYM', balanceAfter: '', note: '' }];
  const withBanner = booksCsv(rows);
  assert.equal(withBanner.split('\n')[0], csvBannerRow());
  assert.equal(withBanner.split('\n')[1], BOOKS_HEADER.join(','));
  assert.ok(withBanner.includes('unknown amount'));
  assert.equal(booksCsv(rows, false).split('\n')[0], BOOKS_HEADER.join(','));
});

test('usd formatting and rounding are exact integer arithmetic', () => {
  assert.equal(fmtUsdMicro(1_500_000n), '1.5');
  assert.equal(fmtUsdMicro(-1n), '-0.000001');
  // 12.5 units (7 decimals) at $0.40/unit = $5
  assert.equal(valueMicro(125_000_000n, 7, 400_000n), 5_000_000n);
  // rounds half away from zero: 1 base unit * $0.5 / 1e7 -> 0.05 micro -> 0
  assert.equal(valueMicro(1n, 7, 500_000n), 0n);
  assert.equal(valueMicro(10_000_000n, 7, 1_500_000n), 1_500_000n);
  assert.equal(valueMicro(-5n, 1, 1_000_000n), -500_000n);
});

test('journal pairs balance by construction', () => {
  const rows = pair('2026-10-31T00:00:00Z', 'Assets:Crypto:SYM:Confidential', 'Assets:Crypto:SYM', 2_500_000n, 'deposit', 'ev1');
  assert.equal(rows.length, 2);
  assert.equal(rows[0]!.debitUsd, rows[1]!.creditUsd);
  assert.equal(rows[0]!.creditUsd, '');
  const csv = journalCsv(rows);
  assert.ok(csv.split('\n')[1]!.startsWith('date,account'));
});
