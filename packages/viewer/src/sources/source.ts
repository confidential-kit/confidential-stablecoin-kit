// SPDX-License-Identifier: Apache-2.0
import type { LedgerRange, RawChainEvent, SourceKind } from '../model/events.ts';

export interface FetchRequest {
  contractId: string;
  /** Attribute by topics to this account if the source can; null = whole contract stream. */
  account: string | null;
  range: LedgerRange;
}

export interface FetchResult {
  kind: SourceKind;
  url: string | null;
  events: RawChainEvent[];
  /** Ranges the source vouches for as gap-free (indexer C3 `complete`, or RPC window). */
  served: LedgerRange[];
  /** Highest ledger the source has fully ingested (indexer C4), if it reports one. */
  ingestedThrough: number | null;
  /** RPC `getHealth().oldestLedger`, if relevant. */
  oldestLedger: number | null;
}

/** Anything that can supply events. All sources are read-only. */
export interface EventSource {
  readonly kind: SourceKind;
  fetch(req: FetchRequest): Promise<FetchResult>;
}

/** Plan a hybrid read per OZ indexer.md ("seam"): recent tail from RPC, older history from an
 * archive. Pure function so it is unit-testable.
 *
 *  - `oldestLedger` = RPC getHealth().oldestLedger; `ingestedThrough` = indexer C4 value.
 *  - The seam is the first ledger served by RPC; it must be >= oldestLedger and <= ingestedThrough + 1
 *    for the combined read to be gap-free.
 *  - If the range starts below `oldestLedger` and no archive covers it, the gap is reported, never hidden. */
export interface SeamPlan {
  archive: LedgerRange | null;
  rpc: LedgerRange | null;
  gaps: LedgerRange[];
  seam: number | null;
}

export function planSeam(
  range: LedgerRange,
  oldestLedger: number,
  latestLedger: number,
  ingestedThrough: number | null,
): SeamPlan {
  const rpcFrom = Math.max(range.from, oldestLedger);
  const rpcRange: LedgerRange | null = rpcFrom <= Math.min(range.to, latestLedger) ? { from: rpcFrom, to: Math.min(range.to, latestLedger) } : null;
  const wantArchive: LedgerRange | null = range.from < oldestLedger ? { from: range.from, to: Math.min(range.to, oldestLedger - 1) } : null;
  const gaps: LedgerRange[] = [];
  let archive: LedgerRange | null = null;
  if (wantArchive) {
    if (ingestedThrough === null) {
      gaps.push(wantArchive);
    } else {
      const to = Math.min(wantArchive.to, ingestedThrough);
      if (to >= wantArchive.from) archive = { from: wantArchive.from, to };
      if (to < wantArchive.to) gaps.push({ from: Math.max(wantArchive.from, to + 1), to: wantArchive.to });
    }
  }
  return { archive, rpc: rpcRange, gaps, seam: rpcRange ? rpcRange.from : null };
}
