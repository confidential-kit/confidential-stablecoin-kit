#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// cvw: confidential-viewer CLI. Local-first: the only network access is read-only RPC calls to the
// URL you name (testnet default). Keys are read from a file or stdin, never from arguments.
import { existsSync } from 'node:fs';
import { readFile, writeFile } from 'node:fs/promises';
import { parseArgs } from 'node:util';
import { bannerBlock, GZK_BANNER_LINE } from './banner.ts';
import { exportBooks } from './books/export.ts';
import { readManifest, verifyCachedVectors } from './crypto/conformance.ts';
import { DEFAULT_TESTNET_RPC } from './config.ts';
import { decodeAll } from './decode/decode.ts';
import { buildPackage, verifyPackage } from './disclosure/package.ts';
import { NotImplemented, ViewerError } from './errors.ts';
import { parseTimeline, stringifyDoc } from './json.ts';
import { readViewKeyFile, rejectKeyInArgv } from './keys/viewkey.ts';
import type { DisclosurePackage } from './model/disclosure.ts';
import type { EventLog } from './model/events.ts';
import { tuneNetwork } from './net.ts';
import { decodedInput } from './replay/from-log.ts';
import { replayDecoded } from './replay/replay.ts';
import { eventKey, sortAndDedupe } from './replay/structure.ts';
import { readEventLog } from './sources/file.ts';
import { RpcEventSource } from './sources/rpc.ts';
import { fmtUnits } from './units.ts';

const USAGE = `usage: cvw <command> [options]

commands:
  banner                                 print the G-ZK notice
  fixtures verify [--cache DIR]          check cached OZ primitive vectors against fixtures/confidential-viewer/oz-primitive-vectors/MANIFEST.json
  sync      --contract C.. --out FILE [--from LEDGER] [--rpc URL] [--force]                 EventLog from testnet RPC (read-only)
  decode    --log FILE                   decode and list events
  timeline  --log FILE --account G..|C.. --out FILE [--decimals N] [--symbol S] [--history-from LEDGER] [--vk-file PATH | --vk-stdin] [--force]
  export    --timeline FILE --out DIR [--price-csv FILE] [--csv-no-banner]                   books.csv events.csv journal.csv unknown.csv manifest.json
  disclose build  --timeline FILE --out FILE [--from-ledger L] [--to-ledger L] [--counterparty ADDR]... [--kinds k1,k2] [--force]
  disclose verify --package FILE (--log FILE | --rpc URL)                                       recipient side
  disclose request-keygen                not available: needs a conformant crypto backend (CV-033, blocked by CV-005)
  keys derive-vk                         not available: (CV-011)

exit codes: 0 ok, 1 error, 2 usage, 3 not implemented (ticket named)
`;

const DEFAULT_MANIFEST = new URL('../../../fixtures/confidential-viewer/oz-primitive-vectors/MANIFEST.json', import.meta.url);

type Out = (s: string) => void;

async function writeOut(path: string, text: string, force: boolean): Promise<void> {
  if (existsSync(path) && !force) throw new ViewerError('E_USAGE', `${path} exists; pass --force to overwrite`);
  await writeFile(path, text);
}

function need(v: unknown, name: string): string {
  if (typeof v !== 'string' || v === '') throw new ViewerError('E_USAGE', `missing --${name}`);
  return v;
}

function parse<T extends Record<string, { type: 'string' | 'boolean'; multiple?: boolean; default?: string | boolean }>>(args: string[], options: T) {
  try {
    return parseArgs({ args, options, strict: true, allowPositionals: false }).values;
  } catch (e) {
    throw new ViewerError('E_USAGE', (e as Error).message);
  }
}

export async function main(argv: readonly string[], out: Out = (s) => process.stdout.write(s), err: Out = (s) => process.stderr.write(s)): Promise<number> {
  err(bannerBlock('cvw: ') + '\n\n');
  try {
    rejectKeyInArgv(argv);
    const [cmd, sub, ...rest] = argv;
    const args = [sub, ...rest].filter((x): x is string => x !== undefined);
    switch (cmd) {
      case undefined:
      case 'help':
      case '--help':
      case '-h':
        out(USAGE);
        return cmd === undefined ? 2 : 0;
      case 'banner':
        out(bannerBlock() + '\n');
        return 0;
      case 'fixtures': {
        if (sub !== 'verify') return usage(err);
        const values = parse(rest, { cache: { type: 'string', default: '.cache/oz-vectors' } });
        const manifest = await readManifest(DEFAULT_MANIFEST.pathname);
        const r = await verifyCachedVectors(manifest, values.cache as string);
        out(`ok=${r.ok.length} missing=${r.missing.length} mismatched=${r.mismatched.length} of ${manifest.count}\n`);
        if (r.missing.length) out(`missing: ${r.missing.join(', ')}\n(run: node scripts/verify-oz-vectors.ts --download)\n`);
        if (r.mismatched.length) out(`MISMATCHED: ${r.mismatched.join(', ')}\n`);
        return r.missing.length || r.mismatched.length ? 1 : 0;
      }
      case 'sync': {
        const v = parse(args, { contract: { type: 'string' }, out: { type: 'string' }, from: { type: 'string' }, rpc: { type: 'string', default: DEFAULT_TESTNET_RPC }, force: { type: 'boolean', default: false } });
        const contract = need(v.contract, 'contract');
        const src = new RpcEventSource(v.rpc as string);
        const h = await src.health();
        const from = v.from ? Number(v.from) : h.oldestLedger;
        const r = await src.fetch({ contractId: contract, account: null, range: { from, to: h.latestLedger } });
        const log: EventLog = {
          schema: 'cvw-event-log/1', banner: GZK_BANNER_LINE, network: 'testnet', contractId: contract, account: null,
          sources: [{ kind: 'rpc', url: v.rpc as string, fetchedAt: new Date().toISOString() }],
          coverage: { requested: { from, to: h.latestLedger }, served: r.served, gaps: r.gaps, complete: r.gaps.length === 0, rpcOldestLedger: h.oldestLedger, indexerIngestedThrough: null, seam: null },
          events: sortAndDedupe(r.events),
        };
        await writeOut(need(v.out, 'out'), stringifyDoc(log), v.force as boolean);
        out(`${log.events.length} events, ledgers ${from}..${h.latestLedger}${r.gaps.length ? `, GAP ${JSON.stringify(r.gaps)} (outside the RPC retention window)` : ''}\n`);
        return 0;
      }
      case 'decode': {
        const v = parse(args, { log: { type: 'string' } });
        const log = await readEventLog(need(v.log, 'log'));
        const { events, skipped } = decodeAll(log.events);
        for (const e of events) {
          const amount = 'amount' in e ? ` amount=${e.amount}` : e.name === 'transfer' || e.name === 'spender_transfer' ? ' amount=<encrypted>' : '';
          out(`${e.id.ledger} ${e.ledgerCloseTime} ${e.name}${amount} tx=${e.id.txHash.slice(0, 12)}\n`);
        }
        out(`decoded ${events.length}; skipped ${JSON.stringify(skipped)}\n`);
        return 0;
      }
      case 'timeline': {
        const v = parse(args, {
          log: { type: 'string' }, account: { type: 'string' }, out: { type: 'string' }, decimals: { type: 'string', default: '7' }, symbol: { type: 'string', default: 'UNITS' },
          'history-from': { type: 'string' }, 'vk-file': { type: 'string' }, 'vk-stdin': { type: 'boolean', default: false }, force: { type: 'boolean', default: false },
        });
        if (v['vk-file'] || v['vk-stdin']) {
          if (v['vk-file']) await readViewKeyFile(v['vk-file'] as string); // still enforce 0600 before refusing
          throw new ViewerError('E_BACKEND_NONCONFORMANT', 'no conformant crypto backend is installed in this build (CV-005), so a viewing key cannot be used; run without a key for the public view');
        }
        const log = await readEventLog(need(v.log, 'log'));
        const tl = replayDecoded(decodedInput(log), {
          account: need(v.account, 'account'), decimals: Number(v.decimals), symbol: v.symbol as string, backend: null, viewKey: null,
          ...(v['history-from'] ? { historyFrom: Number(v['history-from']) } : {}),
        });
        await writeOut(need(v.out, 'out'), stringifyDoc(tl), v.force as boolean);
        const unknown = tl.entries.filter((e) => e.amount.state === 'unknown').length;
        out(`${tl.entries.length} entries for ${tl.account}; ${unknown} with unknown amount; warnings: ${tl.warnings.map((w) => w.code).join(', ') || 'none'}\n`);
        return 0;
      }
      case 'export': {
        const v = parse(args, { timeline: { type: 'string' }, out: { type: 'string' }, 'price-csv': { type: 'string' }, 'csv-no-banner': { type: 'boolean', default: false } });
        const tl = parseTimeline(await readFile(need(v.timeline, 'timeline'), 'utf8'));
        const m = await exportBooks(tl, { outDir: need(v.out, 'out'), priceCsv: (v['price-csv'] as string | undefined) ?? null, csvBanner: !v['csv-no-banner'] });
        out(`${m.files.map((f) => `${f.name}(${f.rows})`).join(' ')} manifest.json; counts ${JSON.stringify(m.counts)}\n`);
        return 0;
      }
      case 'disclose': {
        if (sub === 'request-keygen') throw new NotImplemented('CV-033');
        if (sub === 'build') {
          const v = parse(rest, {
            timeline: { type: 'string' }, out: { type: 'string' }, 'from-ledger': { type: 'string' }, 'to-ledger': { type: 'string' },
            counterparty: { type: 'string', multiple: true }, kinds: { type: 'string', default: 'deposit,withdraw,clawback,transfer' }, underlying: { type: 'string' }, force: { type: 'boolean', default: false },
          });
          const tl = parseTimeline(await readFile(need(v.timeline, 'timeline'), 'utf8'));
          const fromLedger = v['from-ledger'] ? Number(v['from-ledger']) : (tl.window?.from ?? 0);
          const toLedger = v['to-ledger'] ? Number(v['to-ledger']) : (tl.window?.to ?? 0);
          const inRange = tl.entries.filter((e) => e.id.ledger >= fromLedger && e.id.ledger <= toLedger);
          const pkg = await buildPackage({
            timeline: tl, request: null, underlying: (v.underlying as string | undefined) ?? null, generatedAt: new Date().toISOString(),
            scope: { period: { fromLedger, toLedger, fromTime: inRange[0]?.ledgerCloseTime ?? '', toTime: inRange[inRange.length - 1]?.ledgerCloseTime ?? '' }, counterparties: (v.counterparty as string[] | undefined) ?? null, kinds: (v.kinds as string).split(','), includeBalance: false },
            coverage: { range: { from: fromLedger, to: toLedger }, complete: !tl.warnings.some((w) => w.code === 'W_HISTORY_GAP') },
          });
          await writeOut(need(v.out, 'out'), stringifyDoc(pkg), v.force as boolean);
          out(`package: ${pkg.statements.length} public statements, ${pkg.claims.unknownAmountEvents} confidential events in scope not stated; sha256 ${pkg.integrity.sha256}\n`);
          return 0;
        }
        if (sub === 'verify') {
          const v = parse(rest, { package: { type: 'string' }, log: { type: 'string' }, rpc: { type: 'string' } });
          const pkg = JSON.parse(await readFile(need(v.package, 'package'), 'utf8')) as DisclosurePackage;
          let log: EventLog;
          if (v.log) log = await readEventLog(v.log as string);
          else if (v.rpc) {
            const ledgers = pkg.statements.map((s) => s.id.ledger);
            const r = await new RpcEventSource(v.rpc as string).fetch({ contractId: pkg.contractId, account: null, range: { from: Math.min(...ledgers), to: Math.max(...ledgers) } });
            log = { schema: 'cvw-event-log/1', banner: GZK_BANNER_LINE, network: 'testnet', contractId: pkg.contractId, account: null, sources: [], coverage: { requested: { from: 0, to: 0 }, served: r.served, gaps: r.gaps, complete: !r.gaps.length, rpcOldestLedger: r.oldestLedger, indexerIngestedThrough: null, seam: null }, events: r.events };
          } else throw new ViewerError('E_USAGE', 'verify needs --log FILE or --rpc URL (the recipient reads chain data independently)');
          if (log.contractId !== pkg.contractId) throw new ViewerError('E_PROOF_INVALID', 'the event log is for a different contract');
          const byId = new Map(decodeAll(log.events).events.map((e) => [eventKey(e.id), e]));
          const r = await verifyPackage(pkg, (id) => byId.get(eventKey(id)));
          for (const t of r.verified) out(`VERIFIED  ${t}\n`);
          for (const f of r.findings) out(`FAILED    ${f}\n`);
          out(`${r.ok ? 'OK' : 'NOT OK'}: ${r.verified.length} verified, ${r.findings.length} failed; holder claims public in ${pkg.claims.publicIn} / out ${pkg.claims.publicOut} ${pkg.asset.symbol}; ${pkg.claims.unknownAmountEvents} confidential events not covered\n`);
          return r.ok ? 0 : 1;
        }
        return usage(err);
      }
      case 'keys':
        throw new NotImplemented('CV-011');
      default:
        return usage(err);
    }
  } catch (e) {
    if (e instanceof NotImplemented) {
      err(`cvw: ${e.message}. See TASKS.md.\n`);
      return 3;
    }
    if (e instanceof ViewerError) {
      err(`cvw: ${e.message}\n`);
      return e.code === 'E_USAGE' ? 2 : 1;
    }
    throw e;
  }
}

function usage(err: Out): number {
  err(USAGE);
  return 2;
}


if (import.meta.main) {
  tuneNetwork(10_000);
  process.exitCode = await main(process.argv.slice(2));
}
