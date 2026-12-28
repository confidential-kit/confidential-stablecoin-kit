// SPDX-License-Identifier: Apache-2.0
// BalanceTimeline -> books files, as pure strings (CV-020). Used by the CLI (export.ts writes them)
// and by the web app (download in the browser). Deterministic: same timeline, same bytes, except
// `generatedAt`, which the caller passes in.
import { GZK_BANNER_LINE, bannerBlock } from '../banner.ts';
import { sha256Hex } from '../canonical.ts';
import type { BooksManifest, BooksRow, LedgerEventsRow, UnknownRow } from '../model/books.ts';
import type { Amount, BalanceTimeline, TimelineEntry, UnknownReason } from '../model/timeline.ts';
import { fmtUnits } from '../units.ts';
import { booksCsv, eventsCsv, journalCsv, UNKNOWN_AMOUNT, unknownCsv } from './csv.ts';
import { fmtUsdMicro, journalRole, journalRows, valueMicro } from './journal.ts';

export interface BooksBuildOptions {
  generatedAt: string;
  csvBanner: boolean;
  /** micro-USD per whole unit at an ISO time, or null (unpriced). Null provider = no pricing. */
  priceAt: ((iso: string) => bigint | null) | null;
}

export interface BooksFile { name: string; text: string; rows: number }

export const BOOKS_LIMITATIONS: readonly string[] = [
  GZK_BANNER_LINE,
  'Amounts shown as "unknown amount" could not be derived with the supplied key and history; they are excluded from totals and journal lines and listed in unknown.csv.',
  'journal.csv is a supporting schedule, not a trial balance; acquisitions, disposals and gains belong to a lot engine such as activity-ledger.',
  'No accounting policy is applied by this tool; this is not tax advice.',
];

const SUGGESTION: Record<UnknownReason, string> = {
  no_viewing_key: 'run the timeline with the holder viewing key (--vk-file); nothing leaves the machine',
  not_decryptable_by_holder: 'only the counterparty or spender can open this amount: ask them for a D-recipient/D-sender disclosure',
  missing_history: 'provide history from an earlier ledger (archive or captured EventLog) back to the account register or a merge',
  decrypt_failed: 'the ciphertext did not open to an in-range amount with this key: check that the key belongs to this account and token',
  opening_mismatch: 'a previous opening failed; the value recovers at the next spendable checkpoint',
  order_ambiguous: 'use a source that supplies transaction application order',
  auditor_channel_only: 'only the auditor channel carries this value',
};

const amt = (a: Amount, d: number): string => (a.state === 'known' ? fmtUnits(a.value, d) : UNKNOWN_AMOUNT);

export function amountStatus(e: TimelineEntry, keyUsed: boolean): BooksRow['amountStatus'] {
  if (e.amount.state === 'unknown') return 'unknown';
  if (e.amountIsPublic) return 'public';
  return keyUsed ? 'decrypted' : 'derived';
}

function total(e: TimelineEntry): Amount {
  if (e.spendableAfter.state === 'unknown') return e.spendableAfter;
  if (e.receivingAfter.state === 'unknown') return e.receivingAfter;
  return { state: 'known', value: e.spendableAfter.value + e.receivingAfter.value };
}

export function buildBooks(tl: BalanceTimeline, o: BooksBuildOptions): { files: BooksFile[]; manifest: BooksManifest } {
  const keyUsed = !tl.warnings.some((w) => w.code === 'W_NO_KEY');
  const d = tl.decimals;
  const books: BooksRow[] = tl.entries.map((e) => ({
    date: e.ledgerCloseTime,
    ledger: e.id.ledger,
    txHash: e.id.txHash,
    eventIndex: e.id.eventIndex,
    kind: e.kind,
    direction: e.direction,
    counterparty: e.counterparty ?? '',
    amount: amt(e.amount, d),
    amountStatus: amountStatus(e, keyUsed),
    asset: tl.symbol,
    balanceAfter: amt(total(e), d),
    note: e.note,
  }));
  let priced = 0;
  let unpriced = 0;
  const events: LedgerEventsRow[] = [];
  for (const e of tl.entries) {
    const role = journalRole(e);
    if (role !== 'receipt' && role !== 'payment') continue; // wraps, merges, register: reclasses, not flows
    const known = e.amount.state === 'known';
    const p = known && o.priceAt ? o.priceAt(e.ledgerCloseTime) : null;
    if (known) (p === null ? unpriced++ : priced++);
    events.push({
      id: `${e.id.txHash}:${e.id.eventIndex}`,
      time: e.ledgerCloseTime,
      ledger: e.id.ledger,
      tx: e.id.txHash,
      kind: role === 'receipt' ? 'transfer_in' : 'transfer_out',
      protocol: 'oz-confidential',
      confidence: known ? 'exact' : 'unknown',
      legs: e.amount.state === 'known' ? `${role === 'receipt' ? 'in' : 'out'}:${fmtUnits(e.amount.value, d)} ${tl.symbol}` : '',
      usdValue: e.amount.state === 'known' && p !== null ? fmtUsdMicro(valueMicro(e.amount.value, d, p)) : '',
      counterparty: e.counterparty ?? '',
      note: e.note,
    });
  }
  const unknown: UnknownRow[] = tl.entries.filter((e) => e.amount.state === 'unknown').map((e) => ({
    date: e.ledgerCloseTime,
    ledger: e.id.ledger,
    txHash: e.id.txHash,
    kind: e.kind,
    counterparty: e.counterparty ?? '',
    reason: e.amount.state === 'unknown' ? e.amount.reason : '',
    suggestion: e.amount.state === 'unknown' ? SUGGESTION[e.amount.reason] : '',
  }));
  const journal = o.priceAt ? journalRows(tl.entries, { symbol: tl.symbol, decimals: d, priceAt: o.priceAt }) : [];
  const files: BooksFile[] = [
    { name: 'books.csv', text: booksCsv(books, o.csvBanner), rows: books.length },
    { name: 'events.csv', text: eventsCsv(events, o.csvBanner), rows: events.length },
    { name: 'journal.csv', text: journalCsv(journal, o.csvBanner), rows: journal.length },
    { name: 'unknown.csv', text: unknownCsv(unknown, o.csvBanner), rows: unknown.length },
    { name: 'BANNER.txt', text: bannerBlock() + '\n', rows: 0 },
  ];
  const count = (s: BooksRow['amountStatus']): number => books.filter((b) => b.amountStatus === s).length;
  const manifest: BooksManifest = {
    schema: 'cvw-books-manifest/1',
    banner: GZK_BANNER_LINE,
    generatedAt: o.generatedAt,
    account: tl.account,
    contractId: tl.contractId,
    eventLogDigest: tl.eventLogDigest,
    files: files.map((f) => ({ name: f.name, sha256: sha256Hex(f.text), rows: f.rows })),
    counts: { total: books.length, public: count('public'), derived: count('derived'), decrypted: count('decrypted'), unknown: count('unknown') },
    pricing: { source: o.priceAt ? 'manual_csv' : 'none', pricedRows: priced, unpricedRows: unpriced },
    limitations: [...BOOKS_LIMITATIONS],
  };
  return { files, manifest };
}
