// SPDX-License-Identifier: Apache-2.0
// Read-only capture of real testnet confidential-token events (CV-004).
//
//   node scripts/capture-testnet-events.ts --contract C... --label NAME [--from LEDGER] [--rpc URL]
//   node scripts/capture-testnet-events.ts --check            # decode every committed fixture
//
// Writes fixtures/testnet/<label>.eventlog.json (EventLog, whole contract) and
// fixtures/testnet/<label>.provenance.json (RPC URL, getHealth, ledger range, capture time, the
// contract's wasm hash, instance storage addresses, underlying token decimals/symbol read by
// simulation). No keys exist in this flow. No transaction is signed or submitted: simulation of a
// read-only call (`decimals`, `symbol`) is the only "transaction" built, and it is never sent.
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { parseArgs } from 'node:util';
import { Account, Contract, Keypair, rpc, scValToNative, TransactionBuilder, xdr } from '@stellar/stellar-sdk';
import { GZK_BANNER_LINE } from '../src/banner.ts';
import { digestOf, sha256Hex } from '../src/canonical.ts';
import { DEFAULT_TESTNET_RPC, TESTNET_PASSPHRASE } from '../src/config.ts';
import { decodeAll } from '../src/decode/decode.ts';
import type { EventLog } from '../src/model/events.ts';
import { tuneNetwork } from '../src/net.ts';
import { sortAndDedupe } from '../src/replay/structure.ts';
import { RpcEventSource } from '../src/sources/rpc.ts';

const FIX = new URL('../../../fixtures/confidential-viewer/testnet/', import.meta.url);
const OZ_TESTDATA_TOKEN_WASM = new URL('../../../.cache/oz-stellar-contracts/examples/confidential/factory/testdata/confidential_compliant_token_example.wasm', import.meta.url);

async function check(): Promise<number> {
  const files = (await readdir(FIX)).filter((f) => f.endsWith('.eventlog.json'));
  let bad = 0;
  for (const f of files) {
    const log = JSON.parse(await readFile(new URL(f, FIX), 'utf8')) as EventLog;
    try {
      const { events, skipped } = decodeAll(log.events);
      console.log(`${f}: ${log.events.length} raw, ${events.length} decoded, skipped ${JSON.stringify(skipped)}`);
    } catch (e) {
      bad++;
      console.log(`${f}: DECODE FAILED ${(e as Error).message}`);
    }
  }
  return bad ? 1 : 0;
}

async function simulateView(server: rpc.Server, contractId: string, method: string): Promise<unknown> {
  // A random, unfunded source: simulation does not need a funded account and nothing is signed.
  const source = new Account(Keypair.random().publicKey(), '0');
  const tx = new TransactionBuilder(source, { fee: '100', networkPassphrase: TESTNET_PASSPHRASE })
    .addOperation(new Contract(contractId).call(method))
    .setTimeout(30)
    .build();
  const sim = await server.simulateTransaction(tx);
  if (rpc.Api.isSimulationError(sim)) throw new Error(`simulate ${method}: ${sim.error}`);
  const retval = (sim as rpc.Api.SimulateTransactionSuccessResponse).result?.retval;
  return retval ? scValToNative(retval) : null;
}

async function capture(contract: string, label: string, from: number | null, url: string): Promise<void> {
  const src = new RpcEventSource(url);
  const h = await src.health();
  const start = from ?? h.oldestLedger;
  const res = await src.fetch({ contractId: contract, account: null, range: { from: start, to: h.latestLedger } });
  const events = sortAndDedupe(res.events);
  const fetchedAt = new Date().toISOString();
  const log: EventLog = {
    schema: 'cvw-event-log/1',
    banner: GZK_BANNER_LINE,
    network: 'testnet',
    contractId: contract,
    account: null,
    sources: [{ kind: 'rpc', url, fetchedAt }],
    coverage: {
      requested: { from: start, to: h.latestLedger },
      served: res.served,
      gaps: res.gaps,
      complete: res.gaps.length === 0,
      rpcOldestLedger: h.oldestLedger,
      indexerIngestedThrough: null,
      seam: null,
    },
    events,
  };
  const decoded = decodeAll(events);

  const server = new rpc.Server(url);
  const inst = await server.getContractData(contract, xdr.ScVal.scvLedgerKeyContractInstance(), rpc.Durability.Persistent);
  const val = (inst.val as unknown as { contractData: { val: { instance: { executable: { wasmHash?: { toXDR(f: 'hex'): string } }; storage: { key: xdr.ScVal; val: xdr.ScVal }[] | null } } } }).contractData.val.instance;
  const wasmHash = val.executable.wasmHash?.toXDR('hex') ?? null;
  const storage: Record<string, string> = {};
  for (const e of val.storage ?? []) {
    const k = scValToNative(e.key) as unknown;
    const v = scValToNative(e.val) as unknown;
    if (typeof v === 'string') storage[Array.isArray(k) ? k.join('.') : String(k)] = v;
  }
  let ozTestdataSha: string | null = null;
  try {
    ozTestdataSha = sha256Hex(new Uint8Array(await readFile(OZ_TESTDATA_TOKEN_WASM)));
  } catch {
    ozTestdataSha = null;
  }
  const underlying = storage['UnderlyingAsset'] ?? null;
  let decimals: number | null = null;
  let symbol: string | null = null;
  if (underlying) {
    decimals = (await simulateView(server, underlying, 'decimals')) as number;
    symbol = String(await simulateView(server, underlying, 'symbol'));
  }
  const first = events[0];
  const last = events[events.length - 1];
  const provenance = {
    schema: 'cvw-fixture-provenance/1',
    banner: GZK_BANNER_LINE,
    fixture: `${label}.eventlog.json`,
    kind: 'testnet capture (read-only RPC getEvents)',
    capturedAt: fetchedAt,
    capturedBy: 'scripts/capture-testnet-events.ts',
    rpcUrl: url,
    getHealth: h,
    requestedRange: log.coverage.requested,
    eventLedgers: first && last ? { first: first.ledger, last: last.ledger, firstTime: first.ledgerCloseTime, lastTime: last.ledgerCloseTime } : null,
    eventCount: events.length,
    decodedCount: decoded.events.length,
    skippedSymbols: decoded.skipped,
    eventLogDigest: digestOf(log),
    contract: {
      id: contract,
      wasmHash,
      instanceAddresses: storage,
      ozV080TestdataCompliantTokenWasmSha256: ozTestdataSha,
      matchesOzTestdataCompliantToken: wasmHash !== null && ozTestdataSha !== null ? wasmHash === ozTestdataSha : null,
      note: 'Third-party token found on public testnet by scanning getEvents for confidential-token symbols. Event layout checked by the strict decoder (every data map must match the OZ v0.8.0 #[contractevent] structs exactly).',
    },
    underlying: { contractId: underlying, decimals, symbol, readBy: 'simulateTransaction (never submitted)' },
    keys: 'none: this capture contains public chain data only',
  };
  await writeFile(new URL(`${label}.eventlog.json`, FIX), JSON.stringify(log, null, 1) + '\n');
  await writeFile(new URL(`${label}.provenance.json`, FIX), JSON.stringify(provenance, null, 1) + '\n');
  console.log(`${label}: ${events.length} events (${decoded.events.length} decoded) ledgers ${first?.ledger}..${last?.ledger}; wasm ${wasmHash}; underlying ${underlying} ${symbol}/${decimals}`);
}

tuneNetwork(10_000);
const { values } = parseArgs({
  options: { contract: { type: 'string' }, label: { type: 'string' }, from: { type: 'string' }, rpc: { type: 'string', default: DEFAULT_TESTNET_RPC }, check: { type: 'boolean', default: false } },
});
if (values.check) {
  process.exitCode = await check();
} else {
  if (!values.contract || !values.label || !/^[a-z0-9-]+$/.test(values.label)) {
    console.error('usage: capture-testnet-events.ts --contract C... --label name [--from LEDGER] [--rpc URL] | --check');
    process.exit(2);
  }
  await capture(values.contract, values.label, values.from ? Number(values.from) : null, values.rpc as string);
}
