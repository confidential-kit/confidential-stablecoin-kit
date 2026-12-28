// SPDX-License-Identifier: Apache-2.0
// What the check for secret keys finds, and what it does not. No network. DEMO-ONLY.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Keypair } from '@stellar/stellar-sdk';
import { SecretCheck } from '../secrets.ts';

const key = Keypair.random();
const secret = Uint8Array.from(key.rawSecretKey());
const check = new SecretCheck();
check.add(secret);

test('a key is found as hex and as a Stellar secret key', () => {
  const hex = Buffer.from(secret).toString('hex');
  for (const text of [hex, `x${hex.toUpperCase()}y`, `{"k":"${key.secret()}"}`]) assert.equal(check.foundIn(text), true);
  assert.throws(() => check.assertAbsent(`a ${hex}`, 'the log'), (e: Error) => /is in the log/.test(e.message) && !e.message.includes(hex));
});

test('a key is found in base64 at every position of a longer value', () => {
  for (let before = 0; before < 7; before++) {
    for (let after = 0; after < 4; after++) {
      const value = Buffer.concat([Buffer.alloc(before, 0xa5), secret, Buffer.alloc(after, 0x5a)]);
      for (const kind of ['base64', 'base64url'] as const) assert.equal(check.foundIn(`"${value.toString(kind)}"`), true, `${kind}, ${before} bytes before, ${after} after`);
    }
  }
});

test('other text is not taken for a key', () => {
  const other = Buffer.from(Keypair.random().rawSecretKey());
  for (const text of ['', key.publicKey(), other.toString('hex'), other.toString('base64')]) check.assertAbsent(text, 'it');
});

test('a key of another length is refused, so that it is not left out by mistake', () => {
  assert.throws(() => new SecretCheck().add(new Uint8Array(31)), /31 bytes/);
  assert.equal(check.size, 1);
});
