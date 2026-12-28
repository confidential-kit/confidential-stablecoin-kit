// SPDX-License-Identifier: Apache-2.0
// Decimal formatting of base-unit integers. Output matches activity-ledger's fmtUnits/fmtUsd
// convention (trailing zeros of the fraction trimmed, so 1.50 renders "1.5") so exports diff
// cleanly against activity-ledger's own files. No floating point anywhere.

export function fmtUnits(units: bigint, decimals: number): string {
  if (!Number.isInteger(decimals) || decimals < 0) throw new RangeError('decimals must be a non-negative integer');
  const neg = units < 0n;
  const abs = neg ? -units : units;
  const s = abs.toString().padStart(decimals + 1, '0');
  const int = s.slice(0, s.length - decimals);
  const frac = decimals ? s.slice(s.length - decimals).replace(/0+$/, '') : '';
  return `${neg ? '-' : ''}${int}${frac ? '.' + frac : ''}`;
}

/** Parse "12.5" into base units. Rejects more fractional digits than `decimals` (no silent rounding). */
export function parseUnits(text: string, decimals: number): bigint {
  const m = /^(-?)(\d+)(?:\.(\d+))?$/.exec(text.trim());
  if (!m) throw new RangeError(`not a decimal amount: ${text}`);
  const frac = m[3] ?? '';
  if (frac.length > decimals) throw new RangeError(`too many decimals in ${text} (max ${decimals})`);
  const v = BigInt(m[2]! + frac.padEnd(decimals, '0'));
  return m[1] === '-' ? -v : v;
}
