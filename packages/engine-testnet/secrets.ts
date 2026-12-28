// SPDX-License-Identifier: Apache-2.0
// Finds the keys of a run in text that is about to be printed or written (G-SECRETS). DEMO-ONLY.
// It knows a whole key as hex, as base64 (also inside a longer base64 value) and as a Stellar secret
// key (S...). It does not find parts of a key, lists of numbers, other encodings, or keys derived
// from these, such as the expanded ML-DSA secret key.
import { StrKey } from '@stellar/stellar-sdk';

/** The characters of base64 that depend on `secret` alone, for each of its three positions. */
function base64Forms(secret: Uint8Array): string[] {
  return [0, 1, 2].map((before) => {
    const text = Buffer.concat([Buffer.alloc(before), secret]).toString('base64');
    return text.slice(Math.ceil((before * 8) / 6), Math.floor(((before + secret.length) * 8) / 6));
  });
}

export class SecretCheck {
  #hex: string[] = [];
  #text: string[] = [];

  /** How many keys it looks for. */
  get size(): number {
    return this.#hex.length;
  }

  add(...secrets: Uint8Array[]): void {
    for (const s of secrets) {
      if (s.length !== 32) throw new Error(`a secret key of ${s.length} bytes, expected 32`);
      this.#hex.push(Buffer.from(s).toString('hex'));
      for (const b of base64Forms(s)) this.#text.push(b, b.replaceAll('+', '-').replaceAll('/', '_'));
      this.#text.push(StrKey.encodeEd25519SecretSeed(Buffer.from(s)));
    }
  }

  foundIn(text: string): boolean {
    const lower = text.toLowerCase();
    return this.#hex.some((h) => lower.includes(h)) || this.#text.some((t) => text.includes(t));
  }

  /** Throws, without repeating the text, if a key is in it. */
  assertAbsent(text: string, where: string): void {
    if (this.foundIn(text)) throw new Error(`a secret key of this run is in ${where} (G-SECRETS)`);
  }
}
