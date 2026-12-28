// SPDX-License-Identifier: Apache-2.0
// Books export (CV-020, CV-021) and public-statement disclosure build/verify (CV-031/032, partial).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { hasBanner } from '../src/banner.ts';
import { sha256Hex } from '../src/canonical.ts';
import { exportBooks } from '../src/books/export.ts';
import { parsePriceCsv, priceLookup } from '../src/books/prices.ts';
import { buildBooks } from '../src/books/rows.ts';
import { UNKNOWN_AMOUNT } from '../src/books/csv.ts';
import { buildPackage, seal, verifyPackage, ZK_UNAVAILABLE_LIMITATION } from '../src/disclosure/package.ts';
import type { ConfidentialEvent, EventLog } from '../src/model/events.ts';
import { decodedInput } from '../src/replay/from-log.ts';
import { replayDecoded } from '../src/replay/replay.ts';
import { eventKey } from '../src/replay/structure.ts';

const l = JSON.parse(readFileSync(new URL('../../../fixtures/confidential-viewer/testnet/token-cceb.eventlog.json', import.meta.url), 'utf8')) as EventLog;
const inp = decodedInput(l);
const holder = (inp.events.find((e) => e.name === 'register') as Extract<ConfidentialEvent, { name: 'register' }>).account;
const tl = replayDecoded(inp, { account: holder, decimals: 7, symbol: 'XLM', backend: null, viewKey: null });

test('books: every file carries the banner, unknown rows never carry an amount, counts add up', () => {
  const { files, manifest } = buildBooks(tl, { generatedAt: '2026-11-08T00:00:00Z', csvBanner: true, priceAt: null });
  for (const f of files) assert.ok(hasBanner(f.text), f.name);
  const books = files.find((f) => f.name === 'books.csv')!.text.split('\n');
  for (const line of books.filter((x) => x.includes(',unknown,'))) assert.ok(line.includes(UNKNOWN_AMOUNT));
  const c = manifest.counts;
  assert.equal(c.public + c.derived + c.decrypted + c.unknown, c.total);
  assert.equal(c.decrypted, 0, 'no key: nothing is decrypted');
  assert.ok(c.unknown > 0 && c.public > 0);
  for (const f of manifest.files) assert.equal(f.sha256, sha256Hex(files.find((x) => x.name === f.name)!.text));
  const unknown = files.find((f) => f.name === 'unknown.csv')!;
  assert.equal(unknown.rows, c.unknown);
  assert.equal(manifest.pricing.source, 'none');
});

test('journal: only known and priced entries, every pair balances exactly', () => {
  const priceAt = priceLookup(parsePriceCsv('asset,iso_prefix,usd_price\nXLM,2026-11,0.25\nXLM,2026,0.1\n'), 'XLM');
  assert.equal(priceAt('2026-11-02T00:00:00Z'), 250_000n);
  assert.equal(priceAt('2026-10-01T00:00:00Z'), 100_000n);
  assert.equal(priceAt('2025-01-01T00:00:00Z'), null);
  const { files, manifest } = buildBooks(tl, { generatedAt: 'x', csvBanner: false, priceAt });
  const rows = files.find((f) => f.name === 'journal.csv')!.text.trim().split('\n').slice(1).map((r) => r.split(','));
  assert.ok(rows.length > 0 && rows.length % 2 === 0);
  for (let i = 0; i < rows.length; i += 2) assert.equal(rows[i]![2], rows[i + 1]![3]);
  assert.equal(manifest.pricing.source, 'manual_csv');
  assert.throws(() => parsePriceCsv('XLM,2026,0.1234567'), /max 6 decimals/);
});

test('exportBooks writes the files and the manifest to disk', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'cvw-books-'));
  const prices = join(dir, 'p.csv');
  writeFileSync(prices, 'XLM,2026,0.1\n');
  const m = await exportBooks(tl, { outDir: dir, priceCsv: prices, csvBanner: true, generatedAt: '2026-11-08T00:00:00Z' });
  for (const f of m.files) assert.equal(sha256Hex(readFileSync(join(dir, f.name), 'utf8')), f.sha256);
  assert.ok(hasBanner(readFileSync(join(dir, 'manifest.json'), 'utf8')));
});

const scope = { period: { fromLedger: 0, toLedger: 10_000_000, fromTime: '', toTime: '' }, counterparties: null, kinds: ['deposit', 'withdraw', 'transfer', 'clawback'], includeBalance: false };
const byId = new Map(inp.events.map((e) => [eventKey(e.id), e]));
const lookup = (id: { ledger: number; txHash: string; eventIndex: number }) => byId.get(eventKey(id));

test('disclosure: public statements verify against independently read chain events', async () => {
  const pkg = await buildPackage({ timeline: tl, request: null, scope, underlying: null, coverage: { range: { from: 0, to: 1 }, complete: true }, generatedAt: '2026-11-08T00:00:00Z' });
  assert.ok(pkg.statements.length >= 2);
  assert.ok(pkg.statements.every((s) => s.provenBy === 'chain_public' && s.bundle === null));
  assert.ok(pkg.limitations.includes(ZK_UNAVAILABLE_LIMITATION));
  assert.ok(pkg.claims.unknownAmountEvents > 0, 'confidential transfers in scope are counted, not stated');
  const r = await verifyPackage(pkg, lookup);
  assert.deepEqual(r.findings, []);
  assert.equal(r.ok, true);
  assert.equal(r.verified.length, pkg.statements.length);
});

test('disclosure: tampering is caught (integrity), and a re-sealed lie is caught against chain data', async () => {
  const pkg = await buildPackage({ timeline: tl, request: null, scope, underlying: null, coverage: { range: { from: 0, to: 1 }, complete: true }, generatedAt: 'x' });
  const tampered = structuredClone(pkg);
  tampered.statements[0]!.amount = '999999';
  const r1 = await verifyPackage(tampered, lookup);
  assert.equal(r1.ok, false);
  assert.match(r1.findings[0]!, /E_PACKAGE_INTEGRITY/);
  const { integrity: _i, ...rest } = tampered;
  const resealed = seal(rest);
  const r2 = await verifyPackage(resealed, lookup);
  assert.equal(r2.ok, false);
  assert.match(r2.findings.join('\n'), /amount on chain is .* statement says 999999/);
  const missing = await verifyPackage(pkg, () => undefined);
  assert.equal(missing.ok, false);
});
