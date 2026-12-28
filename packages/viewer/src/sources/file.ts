// SPDX-License-Identifier: Apache-2.0
// Offline source: a previously exported EventLog JSON (air-gapped use, tests, fixtures).
import { readFile } from 'node:fs/promises';
import { ViewerError } from '../errors.ts';
import type { EventLog } from '../model/events.ts';

export async function readEventLog(path: string): Promise<EventLog> {
  const text = await readFile(path, 'utf8');
  const doc = JSON.parse(text) as Partial<EventLog>;
  return assertEventLog(doc);
}

/** Structural checks that do not need a schema validator (full validation: CV-003). */
export function assertEventLog(doc: Partial<EventLog>): EventLog {
  if (doc.schema !== 'cvw-event-log/1') throw new ViewerError('E_SCHEMA', `unexpected schema ${String(doc.schema)}`);
  if (doc.network !== 'testnet') throw new ViewerError('E_NETWORK_NOT_TESTNET', `event log network is ${String(doc.network)}`);
  if (typeof doc.banner !== 'string' || !doc.banner.includes('G-ZK')) throw new ViewerError('E_SCHEMA', 'event log lacks the G-ZK banner');
  if (!Array.isArray(doc.events) || !doc.coverage) throw new ViewerError('E_SCHEMA', 'event log lacks events or coverage');
  return doc as EventLog;
}
