// SPDX-License-Identifier: Apache-2.0
// Copied from pq-kit, src/mldsa.ts at commit 76bb8ef (https://github.com/iamsenpaimarie/pq-kit, Apache-2.0),
// source sha256 0d6573b3acc5a248854d121eabf7609f96b0dee32ee44a8146f9dc9706a13bec.
// Left out: `algByTag`. Nothing else is changed. DEMO-ONLY: unaudited.
//
// ML-DSA (FIPS 204) key material in the pq-kit verifier format (SPEC §1).
// DEMO-ONLY: unaudited, testnet only (G-VALUE, G-CRYPTO). The signing
// primitive is @noble/post-quantum; this module only encodes bytes.
import { ml_dsa44, ml_dsa65, ml_dsa87 } from '@noble/post-quantum/ml-dsa.js';
import { sha256 } from '@noble/hashes/sha2.js';

export type Alg = 'ML-DSA-44' | 'ML-DSA-65' | 'ML-DSA-87';

export interface AlgInfo {
  alg: Alg;
  /** Tag byte stored as key_data[0]. */
  tag: number;
  publicKeyLen: number;
  signatureLen: number;
}

export const ALGS: Record<Alg, AlgInfo> = {
  'ML-DSA-44': { alg: 'ML-DSA-44', tag: 0x44, publicKeyLen: 1312, signatureLen: 2420 },
  'ML-DSA-65': { alg: 'ML-DSA-65', tag: 0x65, publicKeyLen: 1952, signatureLen: 3309 },
  'ML-DSA-87': { alg: 'ML-DSA-87', tag: 0x87, publicKeyLen: 2592, signatureLen: 4627 },
};

export const KEY_DATA_LEN = 33;

const NOBLE = { 'ML-DSA-44': ml_dsa44, 'ML-DSA-65': ml_dsa65, 'ML-DSA-87': ml_dsa87 } as const;

export function algByPublicKey(pk: Uint8Array): AlgInfo {
  const a = Object.values(ALGS).find((x) => x.publicKeyLen === pk.length);
  if (!a) throw new Error(`no ML-DSA parameter set has a ${pk.length}-byte public key`);
  return a;
}

/** key_data = tag || sha256(public_key). 33 bytes; fits OZ MAX_EXTERNAL_KEY_SIZE (256). */
export function keyDataFor(publicKey: Uint8Array): Uint8Array {
  const a = algByPublicKey(publicKey);
  const out = new Uint8Array(KEY_DATA_LEN);
  out[0] = a.tag;
  out.set(sha256(publicKey), 1);
  return out;
}

/** sig_data = public_key || signature, lengths fixed by the parameter set. */
export function sigDataFor(publicKey: Uint8Array, signature: Uint8Array): Uint8Array {
  const a = algByPublicKey(publicKey);
  if (signature.length !== a.signatureLen) throw new Error(`${a.alg} signature must be ${a.signatureLen} bytes, got ${signature.length}`);
  const out = new Uint8Array(a.publicKeyLen + a.signatureLen);
  out.set(publicKey, 0);
  out.set(signature, a.publicKeyLen);
  return out;
}

/**
 * Anything that can produce a pure ML-DSA signature with an empty context
 * over a message: a software key, a KMS key, an HSM. The verifier contract
 * calls the host with an empty context, so a signer that adds one fails.
 */
export interface MlDsaSigner {
  readonly alg: Alg;
  publicKey(): Promise<Uint8Array>;
  sign(message: Uint8Array): Promise<Uint8Array>;
}

/**
 * Software signer over @noble/post-quantum. DEMO-ONLY: the 32-byte seed sits
 * in process memory. Use a KMS or HSM signer for anything real.
 */
export class SoftwareMlDsaSigner implements MlDsaSigner {
  readonly alg: Alg;
  readonly #secretKey: Uint8Array;
  readonly #publicKey: Uint8Array;
  readonly #deterministic: boolean;

  /** `deterministic` disables signing randomness; used only for test vectors. */
  constructor(alg: Alg, seed: Uint8Array, opts: { deterministic?: boolean } = {}) {
    if (seed.length !== 32) throw new Error('ML-DSA seed must be 32 bytes');
    this.alg = alg;
    const kp = NOBLE[alg].keygen(seed);
    this.#secretKey = kp.secretKey;
    this.#publicKey = kp.publicKey;
    this.#deterministic = opts.deterministic ?? false;
  }

  static random(alg: Alg): SoftwareMlDsaSigner {
    return new SoftwareMlDsaSigner(alg, crypto.getRandomValues(new Uint8Array(32)));
  }

  async publicKey(): Promise<Uint8Array> {
    return this.#publicKey;
  }

  async sign(message: Uint8Array): Promise<Uint8Array> {
    return NOBLE[this.alg].sign(message, this.#secretKey, this.#deterministic ? { extraEntropy: false } : {});
  }
}

/** Local check with noble, independent of the host implementation (RustCrypto ml-dsa). */
export function verifyLocal(alg: Alg, publicKey: Uint8Array, message: Uint8Array, signature: Uint8Array, context?: Uint8Array): boolean {
  return NOBLE[alg].verify(signature, message, publicKey, context ? { context } : {});
}
