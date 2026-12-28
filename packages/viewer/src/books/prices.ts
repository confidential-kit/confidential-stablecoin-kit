// SPDX-License-Identifier: Apache-2.0
// Manual price CSV, same shape as activity-ledger's ManualProvider: `asset,iso_prefix,usd_price`.
// The longest matching ISO prefix wins. Prices are kept as integer micro-USD (no floating point).
import { ViewerError } from '../errors.ts';
import { parseUnits } from '../units.ts';

export interface PriceRow { asset: string; isoPrefix: string; micro: bigint }

export function parsePriceCsv(text: string): PriceRow[] {
  const rows: PriceRow[] = [];
  for (const [i, line] of text.split(/\r?\n/).entries()) {
    const t = line.trim();
    if (!t || t.startsWith('#')) continue;
    const cells = t.split(',').map((c) => c.trim());
    if (cells[0] === 'asset') continue;
    if (cells.length !== 3) throw new ViewerError('E_USAGE', `price csv line ${i + 1}: expected asset,iso_prefix,usd_price`);
    let micro: bigint;
    try {
      micro = parseUnits(cells[2]!, 6);
    } catch {
      throw new ViewerError('E_USAGE', `price csv line ${i + 1}: bad price "${cells[2]}" (max 6 decimals)`);
    }
    rows.push({ asset: cells[0]!, isoPrefix: cells[1]!, micro });
  }
  return rows;
}

/** micro-USD per whole unit of `asset` at `iso`, or null (unpriced). */
export function priceLookup(rows: readonly PriceRow[], asset: string): (iso: string) => bigint | null {
  const mine = rows.filter((r) => r.asset === asset).sort((a, b) => b.isoPrefix.length - a.isoPrefix.length);
  return (iso) => mine.find((r) => iso.startsWith(r.isoPrefix))?.micro ?? null;
}
