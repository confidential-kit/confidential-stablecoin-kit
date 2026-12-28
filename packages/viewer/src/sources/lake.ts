// SPDX-License-Identifier: Apache-2.0
// Galexie ledger-lake source (zstd LedgerCloseMeta per ledger), the route activity-ledger uses on
// mainnet (activity-ledger SPEC section 2). Whether a public TESTNET lake exists is unknown [U];
// spike CV-007 decides. Until then this is a placeholder so the module layout is fixed.
import { NotImplemented } from '../errors.ts';
import type { EventSource, FetchRequest, FetchResult } from './source.ts';

export class LakeEventSource implements EventSource {
  readonly kind = 'lake' as const;
  fetch(_req: FetchRequest): Promise<FetchResult> {
    throw new NotImplemented('CV-007');
  }
}
