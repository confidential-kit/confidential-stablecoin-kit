// SPDX-License-Identifier: Apache-2.0
// Key handling. Principle (SPEC section 5): the tool needs the per-deployment VIEWING key only
// (vk = Poseidon2(domain, sk, contract); decrypts, cannot spend). The spending root never has to
// touch this tool except in the one-off `keys derive-vk` command that the holder runs on their
// own machine. No key is ever read from argv, written to disk by this tool, logged, uploaded or
// placed in any export. G-SECRETS, G-LEGAL.
import { stat, readFile } from 'node:fs/promises';
import { ViewerError } from '../errors.ts';

const SECRET_MARKER = Symbol('cvw.secret');

/** Opaque wrapper: toString/toJSON/inspect never reveal the value. */
export class ViewKey {
  readonly [SECRET_MARKER] = true;
  readonly #value: bigint;
  constructor(value: bigint) {
    if (value <= 0n) throw new ViewerError('E_KEY_SOURCE', 'viewing key must be a positive field element');
    this.#value = value;
  }
  /** For the CryptoBackend only. Do not pass the result anywhere else. */
  expose(): bigint {
    return this.#value;
  }
  toString(): string {
    return 'ViewKey(<redacted>)';
  }
  toJSON(): string {
    return '<redacted>';
  }
  [Symbol.for('nodejs.util.inspect.custom')](): string {
    return 'ViewKey(<redacted>)';
  }
}

/** Parse a 32-byte field element given as 0x-prefixed or bare hex. */
export function parseViewKeyHex(text: string): ViewKey {
  const t = text.trim().replace(/^0x/i, '');
  if (!/^[0-9a-fA-F]{1,64}$/.test(t)) throw new ViewerError('E_KEY_SOURCE', 'viewing key must be 1..64 hex digits');
  return new ViewKey(BigInt(`0x${t}`));
}

/** Read a viewing key from a file. Refuses files readable by group/others (POSIX), matching ssh. */
export async function readViewKeyFile(path: string): Promise<ViewKey> {
  const st = await stat(path);
  if (process.platform !== 'win32' && (st.mode & 0o077) !== 0) {
    throw new ViewerError('E_KEY_PERMISSIONS', `${path} is accessible by group/others; chmod 600 it`);
  }
  return parseViewKeyHex(await readFile(path, 'utf8'));
}

/** Keys must not be passed on the command line (shell history, process list). */
export function rejectKeyInArgv(argv: readonly string[]): void {
  for (const a of argv) {
    if (/^--?(vk|viewing-key|view-key|sk|secret|seed)(=|$)/i.test(a) || /^S[A-Z2-7]{55}$/.test(a)) {
      throw new ViewerError('E_KEY_IN_ARGV', 'keys are never accepted as arguments; use --vk-file <path> or --vk-stdin');
    }
  }
}
