// SPDX-License-Identifier: Apache-2.0
// Build web/src/data/demo-data.json from the committed testnet captures (no network).
//   node scripts/demo-data.ts        (pnpm demo:data)
// Every token in the output carries its provenance (RPC URL, ledger range, capture time, contract
// wasm hash). Events are decoded here with the same decoder the CLI uses; the browser then runs
// the same replay / books / disclosure code from src/ on them.
import { readdirSync, readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { GZK_BANNER_LINE } from '../src/banner.ts';
import { decodedInput } from '../src/replay/from-log.ts';
import { involvedAccounts } from '../src/replay/structure.ts';
import type { EventLog } from '../src/model/events.ts';

const FIX = new URL('../../../fixtures/confidential-viewer/testnet/', import.meta.url);
const OUT = new URL('../../../web/src/data/', import.meta.url);
const ORDER = ['token-cceb', 'token-ccw2', 'token-camd', 'token-cbpo'];

interface Prov {
  capturedAt: string; rpcUrl: string; requestedRange: { from: number; to: number };
  getHealth: { oldestLedger: number; latestLedger: number; ledgerRetentionWindow: number };
  eventLedgers: { first: number; last: number; firstTime: string; lastTime: string };
  eventCount: number; decodedCount: number; skippedSymbols: Record<string, number>; eventLogDigest: string;
  contract: { id: string; wasmHash: string; instanceAddresses: Record<string, string>; matchesOzTestdataCompliantToken: boolean | null };
  underlying: { contractId: string; decimals: number; symbol: string };
}

const labels = readdirSync(FIX).filter((f) => f.endsWith('.eventlog.json')).map((f) => f.replace('.eventlog.json', ''))
  .sort((a, b) => (ORDER.indexOf(a) + 99 * +(ORDER.indexOf(a) < 0)) - (ORDER.indexOf(b) + 99 * +(ORDER.indexOf(b) < 0)));

const tokens = labels.map((label) => {
  const log = JSON.parse(readFileSync(new URL(`${label}.eventlog.json`, FIX), 'utf8')) as EventLog;
  const prov = JSON.parse(readFileSync(new URL(`${label}.provenance.json`, FIX), 'utf8')) as Prov;
  const inp = decodedInput(log);
  if (inp.eventLogDigest !== prov.eventLogDigest) throw new Error(`${label}: event log digest differs from its provenance file`);
  const accounts = new Map<string, Record<string, number>>();
  for (const e of inp.events) for (const a of involvedAccounts(e)) {
    const m = accounts.get(a) ?? {};
    m[e.name] = (m[e.name] ?? 0) + 1;
    accounts.set(a, m);
  }
  const symbol = prov.underlying.symbol === 'native' ? 'XLM' : prov.underlying.symbol;
  return {
    label,
    contractId: log.contractId,
    wasmHash: prov.contract.wasmHash,
    underlying: { ...prov.underlying, symbol, rawSymbol: prov.underlying.symbol },
    // Constructor-time config events inside the capture mean the log starts at deployment.
    fromDeployment: (prov.skippedSymbols['underlying_asset_set'] ?? 0) > 0,
    capture: {
      kind: 'testnet capture (read-only RPC getEvents)',
      rpcUrl: prov.rpcUrl,
      capturedAt: prov.capturedAt,
      requestedRange: prov.requestedRange,
      rpcWindowAtCapture: prov.getHealth,
      eventLedgers: prov.eventLedgers,
      rawEvents: prov.eventCount,
      decodedEvents: prov.decodedCount,
      skippedSymbols: prov.skippedSymbols,
      eventLogDigest: prov.eventLogDigest,
      servedFrom: inp.servedFrom,
      complete: inp.complete,
      provenanceFile: `fixtures/confidential-viewer/testnet/${label}.provenance.json`,
    },
    accounts: [...accounts.entries()].map(([address, counts]) => ({ address, counts })),
    events: inp.events,
  };
});

mkdirSync(OUT, { recursive: true });
const doc = {
  schema: 'cvw-demo-data/1',
  banner: GZK_BANNER_LINE,
  generatedBy: 'packages/viewer/scripts/demo-data.ts (no network; reads fixtures/confidential-viewer/testnet/*)',
  note: 'Third-party OpenZeppelin stellar-confidential tokens found on public testnet. Captured read-only. No keys of any holder are known to this project, so no amount is decrypted in this data.',
  tokens,
};
writeFileSync(new URL('demo-data.json', OUT), JSON.stringify(doc, (_k, v: unknown) => (typeof v === 'bigint' ? v.toString() : v)) + '\n');
console.log(`web/src/data/demo-data.json: ${tokens.map((t) => `${t.label}(${t.events.length})`).join(' ')}`);
