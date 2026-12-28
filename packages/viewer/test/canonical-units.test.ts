// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { canonicalJson, digestOf, sha256Hex } from '../src/canonical.ts';
import { fmtUnits, parseUnits } from '../src/units.ts';

test('canonical json sorts keys, renders bigint as decimal string, drops undefined', () => {
  assert.equal(canonicalJson({ b: 1n, a: [{ z: 1, y: undefined, x: null }] }), '{"a":[{"x":null,"z":1}],"b":"1"}');
  assert.equal(digestOf({ a: 1, b: 2 }), digestOf({ b: 2, a: 1 }));
  assert.notEqual(digestOf({ a: 1 }), digestOf({ a: 2 }));
  assert.throws(() => canonicalJson({ n: Number.NaN }));
});

test('sha256 of the empty string', () => {
  assert.equal(sha256Hex(''), 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855');
});

test('fmtUnits matches the activity-ledger convention', () => {
  assert.equal(fmtUnits(0n, 7), '0');
  assert.equal(fmtUnits(15_000_000n, 7), '1.5');
  assert.equal(fmtUnits(1n, 7), '0.0000001');
  assert.equal(fmtUnits(-12_345_678n, 7), '-1.2345678');
  assert.equal(fmtUnits(42n, 0), '42');
});

test('parseUnits is exact and refuses silent rounding', () => {
  assert.equal(parseUnits('1.5', 7), 15_000_000n);
  assert.equal(parseUnits('-0.0000001', 7), -1n);
  assert.throws(() => parseUnits('0.00000001', 7), RangeError);
  assert.throws(() => parseUnits('abc', 7), RangeError);
  for (const v of [0n, 1n, 999_999_999n, -5n]) assert.equal(parseUnits(fmtUnits(v, 7), 7), v);
});
