// SPDX-License-Identifier: Apache-2.0
// Write the books export to disk (CV-020). File contents come from rows.ts (pure).
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { BooksManifest } from '../model/books.ts';
import type { BalanceTimeline } from '../model/timeline.ts';
import { parsePriceCsv, priceLookup } from './prices.ts';
import { buildBooks } from './rows.ts';

export interface ExportOptions {
  outDir: string;
  /** Manual price CSV path in activity-ledger format `asset,iso_prefix,usd_price` (longest prefix wins). */
  priceCsv: string | null;
  /** Put the G-ZK comment row in CSV files (default true). If false, BANNER.txt + manifest are still written. */
  csvBanner: boolean;
  generatedAt?: string;
}

/** BalanceTimeline -> books.csv, events.csv, journal.csv, unknown.csv, manifest.json, BANNER.txt. */
export async function exportBooks(timeline: BalanceTimeline, opts: ExportOptions): Promise<BooksManifest> {
  const priceAt = opts.priceCsv ? priceLookup(parsePriceCsv(await readFile(opts.priceCsv, 'utf8')), timeline.symbol) : null;
  const { files, manifest } = buildBooks(timeline, { generatedAt: opts.generatedAt ?? new Date().toISOString(), csvBanner: opts.csvBanner, priceAt });
  await mkdir(opts.outDir, { recursive: true });
  for (const f of files) await writeFile(join(opts.outDir, f.name), f.text);
  await writeFile(join(opts.outDir, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
  return manifest;
}
