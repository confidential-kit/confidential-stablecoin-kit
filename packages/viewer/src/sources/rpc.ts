// SPDX-License-Identifier: Apache-2.0
// Soroban RPC event source (CV-006). Read-only JSON-RPC: getHealth, getEvents. No signing.
//
// Facts this module relies on [P: testnet getEvents responses read 2026-11-08]:
//  - each event carries `ledger`, `ledgerClosedAt`, `txHash`, `transactionIndex`, `operationIndex`,
//    `id` ("<toid>-<event index>"), `topic` (base64 ScVal[]) and `value` (base64 ScVal);
//  - a page can come back with fewer events than `limit` (even zero) while the server has not yet
//    scanned to the end of the range, so paging continues until the cursor reaches the end ledger;
//  - `startLedger` below `oldestLedger` is rejected by the node, so the gap is computed up front
//    and reported in `gaps`, never silently truncated.
import { ViewerError } from '../errors.ts';
import type { LedgerRange, RawChainEvent } from '../model/events.ts';
import type { EventSource, FetchRequest, FetchResult } from './source.ts';

export interface RpcHealth {
  status: string;
  latestLedger: number;
  oldestLedger: number;
  ledgerRetentionWindow: number;
}

/** Event as returned by RPC getEvents (fields this tool reads). */
export interface RpcEvent {
  type: string;
  ledger: number;
  ledgerClosedAt: string;
  contractId: string;
  id: string;
  txHash: string;
  transactionIndex?: number;
  operationIndex?: number;
  topic: string[];
  value: string;
  inSuccessfulContractCall?: boolean;
}

export interface RpcOptions {
  fetchImpl?: typeof fetch;
  /** Minimum spacing between requests in ms (default 500, i.e. at most 2 req/s). */
  minIntervalMs?: number;
  /** Retries per request on network errors, HTTP 429 and 5xx (default 5). */
  maxRetries?: number;
  /** Base backoff in ms (doubles per retry; default 1000). */
  backoffMs?: number;
  /** Page size for getEvents (default 1000). */
  pageLimit?: number;
  /** Hard cap on pages per fetch (default 500). */
  maxPages?: number;
  sleep?: (ms: number) => Promise<void>;
}

export interface RpcFetchResult extends FetchResult {
  /** Ranges inside the request that RPC could not serve (below its retention window). */
  gaps: LedgerRange[];
  latestLedger: number;
}

/** Ledgers kept clear of the moving lower edge of the RPC window (about 2.5 minutes). */
export const RETENTION_MARGIN = 30;

const defaultSleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

/** Ledger encoded in an RPC paging cursor / event id: TOID = ledger << 32 | tx << 12 | op. */
export function ledgerOfCursor(cursor: string): number {
  const toid = cursor.split('-')[0] ?? '';
  if (!/^\d+$/.test(toid)) throw new ViewerError('E_SOURCE_UNAVAILABLE', `malformed RPC cursor "${cursor}"`);
  return Number(BigInt(toid) >> 32n);
}

/** Map one RPC event to the viewer's RawChainEvent. */
export function toRawChainEvent(e: RpcEvent): RawChainEvent {
  const idx = e.id.split('-')[1];
  if (idx === undefined || !/^\d+$/.test(idx)) throw new ViewerError('E_SOURCE_UNAVAILABLE', `malformed RPC event id "${e.id}"`);
  if (!Array.isArray(e.topic) || typeof e.value !== 'string') throw new ViewerError('E_SOURCE_UNAVAILABLE', `event ${e.id} lacks topic/value`);
  return {
    ledger: e.ledger,
    txHash: e.txHash,
    eventIndex: Number(idx),
    txApplicationOrder: typeof e.transactionIndex === 'number' ? e.transactionIndex : null,
    contractId: e.contractId,
    ledgerCloseTime: new Date(e.ledgerClosedAt).toISOString(),
    topicsXdr: [...e.topic],
    dataXdr: e.value,
    source: 'rpc',
  };
}

/** Soroban RPC client (read-only: getHealth, getEvents). */
export class RpcEventSource implements EventSource {
  readonly kind = 'rpc' as const;
  readonly url: string;
  readonly #o: Required<Omit<RpcOptions, 'fetchImpl'>> & { fetchImpl: typeof fetch };
  #last = 0;

  constructor(url: string, opts: RpcOptions = {}) {
    this.url = url;
    this.#o = {
      fetchImpl: opts.fetchImpl ?? ((...a: Parameters<typeof fetch>) => fetch(...a)),
      minIntervalMs: opts.minIntervalMs ?? 500,
      maxRetries: opts.maxRetries ?? 5,
      backoffMs: opts.backoffMs ?? 1000,
      pageLimit: opts.pageLimit ?? 1000,
      maxPages: opts.maxPages ?? 500,
      sleep: opts.sleep ?? defaultSleep,
    };
  }

  /** One JSON-RPC call with rate limiting and retries (network error, 429, 5xx, malformed JSON). */
  async call<T>(method: string, params?: unknown): Promise<T> {
    let lastErr = '';
    for (let attempt = 0; attempt <= this.#o.maxRetries; attempt++) {
      if (attempt > 0) await this.#o.sleep(this.#o.backoffMs * 2 ** (attempt - 1));
      const wait = this.#last + this.#o.minIntervalMs - Date.now();
      if (wait > 0) await this.#o.sleep(wait);
      this.#last = Date.now();
      let res: Response;
      try {
        res = await this.#o.fetchImpl(this.url, {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ jsonrpc: '2.0', id: 1, method, ...(params === undefined ? {} : { params }) }),
        });
      } catch (e) {
        lastErr = `network: ${(e as Error).message}`;
        continue;
      }
      if (res.status === 429 || res.status >= 500) {
        lastErr = `HTTP ${res.status}`;
        continue;
      }
      let body: { result?: T; error?: { code: number; message: string } };
      try {
        body = (await res.json()) as typeof body;
      } catch {
        lastErr = 'malformed JSON';
        continue;
      }
      if (body.error) throw new ViewerError('E_SOURCE_UNAVAILABLE', `${method}: RPC error ${body.error.code} ${body.error.message}`);
      if (body.result === undefined) {
        lastErr = 'no result';
        continue;
      }
      return body.result;
    }
    throw new ViewerError('E_SOURCE_UNAVAILABLE', `${method} failed after ${this.#o.maxRetries + 1} attempts (${lastErr})`);
  }

  async health(): Promise<RpcHealth> {
    const r = await this.call<Partial<RpcHealth>>('getHealth');
    if (typeof r.latestLedger !== 'number' || typeof r.oldestLedger !== 'number') {
      throw new ViewerError('E_SOURCE_UNAVAILABLE', 'getHealth: unexpected response');
    }
    return {
      status: String(r.status),
      latestLedger: r.latestLedger,
      oldestLedger: r.oldestLedger,
      ledgerRetentionWindow: Number(r.ledgerRetentionWindow ?? 0),
    };
  }

  /** All events of one contract in `req.range` that RPC still retains. Attribution to an account
   * is done later from topics (replay), so `req.account` does not narrow the RPC filter. */
  async fetch(req: FetchRequest): Promise<RpcFetchResult> {
    const h = await this.health();
    const to = Math.min(req.range.to, h.latestLedger);
    // The retention window slides while we page; starting exactly at oldestLedger races the node's
    // pruning, so a request reaching below the window starts RETENTION_MARGIN ledgers inside it and
    // the skipped ledgers are reported as part of the gap.
    const floor = h.oldestLedger + RETENTION_MARGIN;
    const from = req.range.from < floor ? Math.max(req.range.from, floor) : req.range.from;
    const gaps: LedgerRange[] = [];
    if (req.range.from < from) gaps.push({ from: req.range.from, to: Math.min(req.range.to, from - 1) });
    const events: RawChainEvent[] = [];
    if (from > to) {
      return { kind: 'rpc', url: this.url, events, served: [], gaps, ingestedThrough: null, oldestLedger: h.oldestLedger, latestLedger: h.latestLedger };
    }
    const filters = [{ type: 'contract', contractIds: [req.contractId] }];
    let cursor: string | null = null;
    for (let page = 0; page < this.#o.maxPages; page++) {
      const params: Record<string, unknown> = cursor === null
        ? { startLedger: from, filters, pagination: { limit: this.#o.pageLimit } }
        : { filters, pagination: { cursor, limit: this.#o.pageLimit } }; // RPC rejects a ledger range together with a cursor
      const r = await this.call<{ events: RpcEvent[]; cursor?: string; latestLedger: number }>('getEvents', params);
      for (const e of r.events) {
        if (e.inSuccessfulContractCall === false) continue;
        if (e.ledger < from || e.ledger > to) continue;
        events.push(toRawChainEvent(e));
      }
      const next = r.cursor ?? (r.events.length ? r.events[r.events.length - 1]!.id : null);
      if (next === null || next === cursor) break;
      cursor = next;
      if (ledgerOfCursor(cursor) >= to || r.events.some((e) => e.ledger > to)) break;
      if (r.events.length < this.#o.pageLimit && typeof r.latestLedger === 'number' && ledgerOfCursor(cursor) >= r.latestLedger) break;
      if (page === this.#o.maxPages - 1) throw new ViewerError('E_SOURCE_UNAVAILABLE', `getEvents: more than ${this.#o.maxPages} pages; narrow the range`);
    }
    return { kind: 'rpc', url: this.url, events, served: [{ from, to }], gaps, ingestedThrough: null, oldestLedger: h.oldestLedger, latestLedger: h.latestLedger };
  }
}
