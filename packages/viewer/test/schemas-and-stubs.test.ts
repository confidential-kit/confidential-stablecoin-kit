// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { NotImplemented } from '../src/errors.ts';
import { loadOzSdkBackend } from '../src/crypto/oz-sdk.ts';
import { runConformance } from '../src/crypto/conformance.ts';
import { IndexerEventSource } from '../src/sources/indexer.ts';
import { LakeEventSource } from '../src/sources/lake.ts';
import { assertEventLog } from '../src/sources/file.ts';
import { GZK_BANNER_LINE } from '../src/banner.ts';

const dir = new URL('../../../schemas/confidential-viewer/', import.meta.url).pathname;
const load = async (n: string) => JSON.parse(await readFile(dir + n, 'utf8'));
const sorted = (a: string[]) => [...a].sort();

function ticketOf(fn: () => unknown): string {
  try {
    fn();
  } catch (e) {
    if (e instanceof NotImplemented) return e.ticket;
    throw e;
  }
  throw new Error('did not throw');
}

test('every remaining stub (out of MVP or blocked) throws NotImplemented with a ticket id from TASKS.md', async () => {
  const t = (fn: () => unknown) => ticketOf(fn);
  assert.equal(t(() => loadOzSdkBackend()), 'CV-005');
  assert.equal(t(() => runConformance({} as never, '')), 'CV-005');
  assert.equal(t(() => new IndexerEventSource('http://x').fetch({} as never)), 'CV-008');
  assert.equal(t(() => new LakeEventSource().fetch({} as never)), 'CV-007');
});

test('schema required keys match the TypeScript shapes (cheap drift guard; full validation is CV-003)', async () => {
  const log = await load('event-log.schema.json');
  assert.deepEqual(sorted(log.required), sorted(['schema', 'banner', 'network', 'contractId', 'account', 'sources', 'coverage', 'events']));
  assert.deepEqual(sorted(log.properties.coverage.required), sorted(['requested', 'served', 'gaps', 'complete', 'rpcOldestLedger', 'indexerIngestedThrough', 'seam']));
  assert.deepEqual(sorted(log.properties.events.items.required), sorted(['ledger', 'txHash', 'eventIndex', 'txApplicationOrder', 'contractId', 'ledgerCloseTime', 'topicsXdr', 'dataXdr', 'source']));
  const tl = await load('balance-timeline.schema.json');
  assert.deepEqual(sorted(tl.required), sorted(['schema', 'banner', 'network', 'contractId', 'account', 'decimals', 'symbol', 'window', 'entries', 'onChain', 'warnings', 'eventLogDigest']));
  assert.deepEqual(sorted(tl.$defs.entry.required), sorted(['id', 'ledgerCloseTime', 'kind', 'direction', 'counterparty', 'amountIsPublic', 'amount', 'spendableAfter', 'receivingAfter', 'consistency', 'note']));
  const bm = await load('books-manifest.schema.json');
  assert.deepEqual(sorted(bm.required), sorted(['schema', 'banner', 'generatedAt', 'account', 'contractId', 'eventLogDigest', 'files', 'counts', 'pricing', 'limitations']));
  const dp = await load('disclosure-package.schema.json');
  assert.deepEqual(sorted(dp.required), sorted(['schema', 'banner', 'network', 'contractId', 'generatedAt', 'toolVersion', 'holder', 'asset', 'request', 'scope', 'coverage', 'statements', 'claims', 'limitations', 'integrity']));
  assert.deepEqual(sorted(dp.$defs.statement.required), sorted(['id', 'kind', 'counterparty', 'direction', 'amount', 'provenBy', 'bundle', 'text']));
  // nothing secret may be addable
  for (const s of [log, tl, bm, dp]) assert.equal(s.additionalProperties, false);
});

function propertyNames(node: unknown, acc: string[] = []): string[] {
  if (Array.isArray(node)) node.forEach((n) => propertyNames(n, acc));
  else if (node && typeof node === 'object') {
    for (const [k, v] of Object.entries(node as Record<string, unknown>)) {
      if (k === 'properties' && v && typeof v === 'object') acc.push(...Object.keys(v as object));
      propertyNames(v, acc);
    }
  }
  return acc;
}

test('timeline, books and package schemas define no property that could carry an opening or a key', async () => {
  for (const n of ['balance-timeline.schema.json', 'disclosure-package.schema.json', 'books-manifest.schema.json']) {
    const names = propertyNames(await load(n));
    assert.ok(names.length > 10, n);
    for (const bad of names.filter((k) => /blind|opening|secret|seed|^sk$|^vk$|viewingKey|spendingKey|privateKey/i.test(k))) {
      assert.fail(`${n} defines forbidden property ${bad}`);
    }
  }
});

test('offline event-log reader refuses non-testnet logs and logs without the banner', () => {
  const ok = { schema: 'cvw-event-log/1', banner: GZK_BANNER_LINE, network: 'testnet', events: [], coverage: {} } as never;
  assertEventLog(ok);
  assert.throws(() => assertEventLog({ ...(ok as object), network: 'mainnet' } as never), /mainnet/);
  assert.throws(() => assertEventLog({ ...(ok as object), banner: 'x' } as never), /banner/);
});
