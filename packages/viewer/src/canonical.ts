// SPDX-License-Identifier: Apache-2.0
// Canonical JSON "cvw-canonical-json/1": UTF-8, object keys sorted by UTF-16 code unit order,
// no insignificant whitespace, bigint rendered as a decimal string, undefined properties omitted,
// numbers must be finite safe integers or finite doubles (JSON.stringify form). Used for digests
// of EventLog and DisclosurePackage. Hashing is SHA-256 from @noble/hashes (runs in Node
// and in the browser, so the web app and the CLI compute identical digests). No hand-written crypto.
import { sha256 } from '@noble/hashes/sha2';
import { bytesToHex, utf8ToBytes } from '@noble/hashes/utils';

export function canonicalJson(value: unknown): string {
  return JSON.stringify(sortValue(value));
}

function sortValue(v: unknown): unknown {
  if (typeof v === 'bigint') return v.toString(10);
  if (v === null || typeof v !== 'object') {
    if (typeof v === 'number' && !Number.isFinite(v)) throw new Error('canonicalJson: non-finite number');
    return v;
  }
  if (Array.isArray(v)) return v.map(sortValue);
  const o = v as Record<string, unknown>;
  const out: Record<string, unknown> = {};
  for (const k of Object.keys(o).sort()) {
    if (o[k] !== undefined) out[k] = sortValue(o[k]);
  }
  return out;
}

export function sha256Hex(text: string | Uint8Array): string {
  return bytesToHex(sha256(typeof text === 'string' ? utf8ToBytes(text) : text));
}

/** Digest of any JSON-able document. */
export function digestOf(value: unknown): string {
  return sha256Hex(canonicalJson(value));
}
