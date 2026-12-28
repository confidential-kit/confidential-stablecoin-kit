// SPDX-License-Identifier: Apache-2.0
// EventLog -> BalanceTimeline: decode the raw XDR, then run the pure replay.
import { digestOf } from '../canonical.ts';
import { decodeAll } from '../decode/decode.ts';
import type { EventLog } from '../model/events.ts';
import type { BalanceTimeline } from '../model/timeline.ts';
import { replayDecoded, type DecodedInput, type ReplayOptions } from './replay.ts';
import { sortAndDedupe } from './structure.ts';

/** Decode an EventLog into the replay input (coverage start, completeness, digest). */
export function decodedInput(log: EventLog): DecodedInput {
  const { events } = decodeAll(sortAndDedupe(log.events));
  const servedFrom = log.coverage.served.length ? Math.min(...log.coverage.served.map((s) => s.from)) : log.coverage.requested.from;
  return { contractId: log.contractId, events, servedFrom, complete: log.coverage.complete, eventLogDigest: digestOf(log) };
}

export function replay(log: EventLog, opts: ReplayOptions): BalanceTimeline {
  return replayDecoded(decodedInput(log), opts);
}
