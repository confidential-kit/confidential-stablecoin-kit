// SPDX-License-Identifier: Apache-2.0
// TEST-ONLY toy CryptoBackend. THIS IS NOT CRYPTOGRAPHY: "ciphertexts" are hex encodings of plain
// numbers and "commitments" are the string v:r. It exists only to exercise replay logic (CV-014)
// and is never importable from src/.
import type { CryptoBackend, Opening } from '../../src/crypto/port.ts';

export const TOY_ORDER = 1_000_003n;
/** Toy encoding: a 32-byte hex whose value is the plain number; 'ff'*32 means "fails to open". */
export const toyHex = (n: bigint): string => n.toString(16).padStart(64, '0');
const FAIL = 'ff'.repeat(32);
const open = (v: string | undefined, r: string | undefined): Opening | null => (v === undefined || r === undefined || v === FAIL ? null : { v: BigInt(`0x${v}`), r: BigInt(`0x${r}`) % TOY_ORDER });

export function toyBackend(): CryptoBackend {
  return {
    info: () => ({ id: 'toy-test-backend', version: '0', commit: null, licence: 'Apache-2.0', audited: false }),
    openIncoming: (_vk, ct) => open(ct.vTilde, ct.sigma),
    openCheckpoint: (_vk, ct) => open(ct.bTilde, ct.sigma),
    openRevoked: (_vk, ct) => open(ct.aTilde, ct.allowanceSalt),
    commit: (o) => `${o.v}:${o.r}`,
    matches: (c, o) => c === `${o.v}:${o.r}`,
    fieldOrder: TOY_ORDER,
  };
}
