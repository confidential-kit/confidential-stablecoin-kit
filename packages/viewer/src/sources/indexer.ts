// SPDX-License-Identifier: Apache-2.0
// Client for an archive implementing OZ docs/indexer.md (C1 checkpoint, C2 ordered history,
// C3 completeness signal, C4 ingestion status). Recommended shape:
//   GET /v1/health -> { latest_ledger, ingested_through, lag_seconds }
//   GET /v1/tokens/{contract}/accounts/{account}/events?from_ledger&to_ledger&types&cursor&limit
//        -> { events: [...], cursor, complete }
//   GET /v1/tokens/{contract}/accounts/{account}/checkpoint?at_ledger -> { event, complete }
import { NotImplemented } from '../errors.ts';
import type { EventSource, FetchRequest, FetchResult } from './source.ts';

export class IndexerEventSource implements EventSource {
  readonly kind = 'indexer' as const;
  readonly baseUrl: string;
  constructor(baseUrl: string) {
    this.baseUrl = baseUrl.replace(/\/+$/, '');
  }
  fetch(_req: FetchRequest): Promise<FetchResult> {
    throw new NotImplemented('CV-008');
  }
}

/** Must hold for every archive response before its events are trusted as complete (C3/C4 + total order). */
export interface ArchivedRecordShape {
  ledger_seq: number;
  tx_hash: string;
  tx_application_order?: number; // REQUIRED by indexer.md; some prototypes omit it
  event_index: number;
  topics_xdr?: string;
  data_xdr?: string;
}

/** Same-ledger ordering is only guaranteed if tx_application_order is present on every row. */
export function hasTotalOrder(rows: ArchivedRecordShape[]): boolean {
  return rows.every((r) => typeof r.tx_application_order === 'number');
}
