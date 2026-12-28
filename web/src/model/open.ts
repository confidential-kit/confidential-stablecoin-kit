// SPDX-License-Identifier: Apache-2.0
// Opens payments with the ce-web module (crates/ce-web/src/exports.rs), inside this page.
import type { Accepted } from './data.ts';
import type { LoadedKey } from './key.ts';

/** The module's exports. */
export interface CeWeb {
  memory: WebAssembly.Memory;
  ce_alloc(len: number): number;
  ce_free(ptr: number, len: number): void;
  ce_open_payment(secret: number, ct: number, ctLen: number, out: number): number;
}

const OPENED = 0;
const NOT_THIS_KEY = 1;

export type OpenStatus = 'opened' | 'another-auditor' | 'no-auditor' | 'not-this-key';
export interface OpenResult {
  tx: string;
  status: OpenStatus;
  /** Only when opened: the smallest unit of the asset. */
  amount: bigint | null;
}

export const STATUS_TEXT: Record<OpenStatus, string> = {
  opened: 'Opened',
  'another-auditor': 'Names another auditor',
  'no-auditor': 'Names no auditor',
  'not-this-key': 'Named, but this key does not open it',
};

const fromHex = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], (b) => Number.parseInt(b, 16));

/** One call: copy in, open, read the amount, and free, which wipes every buffer. */
export function openPayment(ce: CeWeb, secret: Uint8Array, ciphertexts: Uint8Array): bigint | null {
  const buffers: { ptr: number; len: number }[] = [];
  const put = (data: Uint8Array): number => {
    const ptr = ce.ce_alloc(data.length) >>> 0;
    if (ptr === 0) throw new Error('The browser module ran out of memory.');
    buffers.push({ ptr, len: data.length });
    new Uint8Array(ce.memory.buffer).set(data, ptr); // a new view each time: the memory may have grown
    return ptr;
  };
  try {
    const ct = put(ciphertexts);
    const out = put(new Uint8Array(8));
    const status = ce.ce_open_payment(put(secret), ct, ciphertexts.length, out);
    if (status === OPENED) return new DataView(ce.memory.buffer).getBigUint64(out, true);
    if (status === NOT_THIS_KEY) return null;
    throw new Error('The module refused the input: this is not a valid auditor key, or the payment data is damaged.');
  } finally {
    for (const { ptr, len } of buffers) ce.ce_free(ptr, len);
  }
}

/**
 * Try the key on every payment. "Opened" is said only when the module opened it; the other words
 * come from comparing addresses. The secret is overwritten before this returns.
 */
export function openAll(ce: CeWeb, key: LoadedKey, payments: Accepted[]): OpenResult[] {
  try {
    return payments.map((p) => {
      if (!p.auditor) return { tx: p.tx, status: 'no-auditor', amount: null };
      const amount = openPayment(ce, key.secret, fromHex(p.ciphertexts));
      if (amount !== null) return { tx: p.tx, status: 'opened', amount };
      return { tx: p.tx, status: key.address !== null && key.address !== p.auditor ? 'another-auditor' : 'not-this-key', amount: null };
    });
  } finally {
    key.secret.fill(0);
  }
}

/** Smallest units to a decimal string, exact: 752500000n -> "75.25". */
export function formatUnits(v: bigint, decimals = 7): string {
  const s = v.toString().padStart(decimals + 1, '0');
  const fraction = s.slice(-decimals).replace(/0+$/, '');
  return s.slice(0, -decimals) + (fraction ? `.${fraction}` : '');
}
