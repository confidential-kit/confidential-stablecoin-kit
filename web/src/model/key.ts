// SPDX-License-Identifier: Apache-2.0
// Reads an auditor key file or a pasted key. No curve code: only the form is checked here; whether
// the key opens a payment is decided by the ce-web module.

export const KEY_KIND = 'sik-ce/demo-auditor-key/v1';

export interface LoadedKey {
  /** 32 bytes, big-endian. The caller overwrites it after use. */
  secret: Uint8Array;
  /** Null for a pasted key: the page does not know whose it is. */
  address: string | null;
  contract: string | null;
}
export type KeyResult = { ok: true; key: LoadedKey } | { ok: false; error: string };

const HEX_KEY = /^[0-9a-f]{64}$/i;
const refuse = (error: string): KeyResult => ({ ok: false, error });

function secretBytes(hex: string): Uint8Array {
  const out = new Uint8Array(32);
  for (let i = 0; i < 32; i++) out[i] = Number.parseInt(hex.slice(2 * i, 2 * i + 2), 16);
  return out;
}

/** The text of a key file, or 64 hex characters. Error texts never repeat the input. */
export function parseKey(text: string): KeyResult {
  const t = text.trim();
  if (!t) return refuse('There is no key to read.');
  if (/^S[A-Z2-7]{55}$/.test(t)) return refuse('This is a Stellar secret key, which controls an account. The page does not need it. Load the auditor key file instead.');
  if (HEX_KEY.test(t)) return { ok: true, key: { secret: secretBytes(t), address: null, contract: null } };
  if (!t.startsWith('{')) return refuse('This is not an auditor key. Expected a key file, or 64 characters from 0 to 9 and a to f.');
  let file: Record<string, unknown>;
  try {
    file = JSON.parse(t) as Record<string, unknown>;
  } catch {
    return refuse('The key file is not complete JSON.');
  }
  if (file.kind !== KEY_KIND) return refuse(`This is not an auditor key file. Its kind must be ${KEY_KIND}.`);
  if (typeof file.secret !== 'string' || !HEX_KEY.test(file.secret)) return refuse('The secret in the key file must be 64 characters from 0 to 9 and a to f.');
  if (typeof file.address !== 'string' || !/^[GC][A-Z2-7]{55}$/.test(file.address)) return refuse('The key file has no valid auditor address.');
  if (typeof file.contract !== 'string' || !/^C[A-Z2-7]{55}$/.test(file.contract)) return refuse('The key file has no valid contract address.');
  return { ok: true, key: { secret: secretBytes(file.secret), address: file.address, contract: file.contract } };
}
