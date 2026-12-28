// SPDX-License-Identifier: Apache-2.0
// What the page may ask of the live session (work/CSK-010/API.md). Pure, no network. DEMO-ONLY.
// The messages never repeat the input.

/** A request that is refused before the session hears of it. */
export class RequestError extends Error {
  status: number;
  constructor(status: number, message: string) {
    super(message);
    this.name = 'RequestError';
    this.status = status;
  }
}

const UNIT = 10_000_000n; // DUSD has 7 decimals
const MAX = 1_000_000n * UNIT;

const no = (message: string): never => {
  throw new RequestError(400, message);
};

/** Decimal string such as "12.5" to stroops, exact: 1 stroop to 1,000,000 units. */
export function parseAmount(value: unknown): bigint {
  const m = typeof value === 'string' ? /^(0|[1-9]\d{0,6})(?:\.(\d{1,7}))?$/.exec(value) : null;
  if (!m) return no('Give the amount as text in digits, at most 1,000,000, with at most 7 digits after the point. For example "12.5".');
  const stroops = BigInt(m[1]!) * UNIT + BigInt((m[2] ?? '').padEnd(7, '0'));
  if (stroops === 0n) return no('The amount must be more than zero.');
  if (stroops > MAX) return no('The amount must be at most 1,000,000.');
  return stroops;
}

/** Stroops to a decimal string without trailing zeros: 5542500000n -> "554.25". */
export function formatAmount(stroops: bigint): string {
  const fraction = (stroops % UNIT).toString().padStart(7, '0').replace(/0+$/, '');
  return `${stroops / UNIT}${fraction ? `.${fraction}` : ''}`;
}

/** The body as an object with exactly these fields. */
function fields(body: unknown, names: string[]): Record<string, unknown> {
  const given = typeof body === 'object' && body !== null && !Array.isArray(body) ? Object.keys(body) : [];
  if (given.length !== names.length || !names.every((n) => given.includes(n))) return no(`The request must be an object with the fields ${names.join(' and ')}, and no others.`);
  return body as Record<string, unknown>;
}

const isAuditor = (v: unknown): v is 1 | 2 => v === 1 || v === 2;

export function parsePay(body: unknown): { amount: bigint; auditor: 1 | 2 | null } {
  const { amount, auditor } = fields(body, ['amount', 'auditor']);
  if (auditor !== null && !isAuditor(auditor)) return no('The auditor must be 1, 2 or null.');
  return { amount: parseAmount(amount), auditor };
}

export function parseSetAuditor(body: unknown): { auditor: 1 | 2; allowed: boolean } {
  const { auditor, allowed } = fields(body, ['auditor', 'allowed']);
  if (!isAuditor(auditor)) return no('The auditor must be 1 or 2.');
  if (typeof allowed !== 'boolean') return no('The field allowed must be true or false.');
  return { auditor, allowed };
}
