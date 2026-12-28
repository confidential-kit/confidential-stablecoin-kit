// SPDX-License-Identifier: Apache-2.0
// Optional check against the public testnet RPC (read-only JSON-RPC `getEvents`): are the recorded
// payment events on testnet, byte for byte? No keys, no writes, and nothing is decoded: the raw
// event values are compared. RPC nodes keep events for a short time only.
import type { Accepted } from './data.ts';

export const TESTNET_RPC = 'https://soroban-testnet.stellar.org';

export type LiveResult =
  | { state: 'match'; latestLedger: number; at: string }
  | { state: 'differs'; latestLedger: number; at: string; differing: string[] }
  | { state: 'gone' };

interface Reply {
  result?: { events?: { txHash: string; value: string }[]; latestLedger: number; oldestLedger?: number };
  error?: { message?: string };
}

/** Compare one `getEvents` reply with the recording. */
export function compareEvents(reply: Reply, accepted: Accepted[], at: string): LiveResult {
  const start = Math.min(...accepted.map((p) => p.ledger));
  if (reply.error) {
    // The RPC refuses a start ledger that it no longer holds, and names the range that it has.
    if (/ledger range|oldest ledger/i.test(reply.error.message ?? '')) return { state: 'gone' };
    throw new Error(reply.error.message ?? 'The testnet RPC returned an error.');
  }
  if (!reply.result) throw new Error('The testnet RPC returned an empty answer.');
  const { events = [], latestLedger, oldestLedger } = reply.result;
  if (oldestLedger !== undefined && oldestLedger > start) return { state: 'gone' };
  const differing = accepted.filter((p) => !events.some((e) => e.txHash === p.tx && e.value === p.eventXdr)).map((p) => p.tx);
  return differing.length === 0 ? { state: 'match', latestLedger, at } : { state: 'differs', latestLedger, at, differing };
}

export async function readFromTestnet(contract: string, accepted: Accepted[], signal: AbortSignal): Promise<LiveResult> {
  const startLedger = Math.min(...accepted.map((p) => p.ledger));
  const res = await fetch(TESTNET_RPC, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'getEvents', params: { startLedger, filters: [{ type: 'contract', contractIds: [contract] }], pagination: { limit: 1000 } } }),
    signal,
  });
  if (!res.ok) throw new Error(`The testnet RPC answered with HTTP ${res.status}.`);
  return compareEvents((await res.json()) as Reply, accepted, new Date().toISOString());
}
