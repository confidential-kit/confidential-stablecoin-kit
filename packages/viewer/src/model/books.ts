// SPDX-License-Identifier: Apache-2.0
// BooksExport: CSV files plus manifest. Formats: SPEC.md section 9.
import type { Hex } from './events.ts';

/** Row of books.csv (our own, accountant-readable). */
export interface BooksRow {
  date: string; // ISO-8601 UTC
  ledger: number;
  txHash: Hex;
  eventIndex: number;
  kind: string;
  direction: 'in' | 'out' | 'internal' | 'none';
  counterparty: string;
  /** Decimal string in whole units, or the literal "unknown amount". */
  amount: string;
  /** public: on chain in the clear; derived: computed from public amounts only (no key used);
   * decrypted: opened with the holder's viewing key; unknown: not derivable. */
  amountStatus: 'public' | 'derived' | 'decrypted' | 'unknown';
  asset: string;
  balanceAfter: string; // spendable+receiving in whole units, "unknown amount", or ''
  note: string;
}

/** Row of events.csv, columns identical to activity-ledger's events.csv (EXPORTS.md):
 * id,time,ledger,tx,kind,protocol,confidence,legs,usd_value_of_legs,counterparty,note */
export interface LedgerEventsRow {
  id: string;
  time: string;
  ledger: number;
  tx: Hex;
  kind: 'transfer_in' | 'transfer_out' | 'mint' | 'burn' | 'unclassified';
  protocol: 'oz-confidential';
  confidence: 'exact' | 'unknown';
  legs: string; // "in:12.5 SYM ; ..." or "" when the amount is unknown
  usdValue: string;
  counterparty: string;
  note: string;
}

/** Row of journal.csv, columns identical to activity-ledger's journal.csv: date,account,debit_usd,credit_usd,memo,ref */
export interface JournalRow {
  date: string;
  account: string;
  debitUsd: string;
  creditUsd: string;
  memo: string;
  ref: string;
}

/** Row of unknown.csv: events whose amount could not be decrypted, for manual reconciliation. */
export interface UnknownRow {
  date: string;
  ledger: number;
  txHash: Hex;
  kind: string;
  counterparty: string;
  reason: string;
  suggestion: string;
}

export interface BooksManifest {
  schema: 'cvw-books-manifest/1';
  banner: string;
  generatedAt: string;
  account: string;
  contractId: string;
  eventLogDigest: Hex;
  files: { name: string; sha256: Hex; rows: number }[];
  counts: { total: number; public: number; derived: number; decrypted: number; unknown: number };
  pricing: { source: 'none' | 'manual_csv'; pricedRows: number; unpricedRows: number };
  limitations: string[];
}
