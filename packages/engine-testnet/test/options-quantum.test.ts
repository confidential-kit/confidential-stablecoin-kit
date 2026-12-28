// SPDX-License-Identifier: Apache-2.0
// CSK-009: `--quantum-issuer` is off unless asked for, and keeps the other rules. No network. DEMO-ONLY.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseOptions } from '../options.ts';

const ROOT = '/repo';
const parse = (...argv: string[]) => parseOptions(argv, ROOT, ROOT);

test('without --quantum-issuer the runner signs as before', () => {
  assert.equal(parse().quantumIssuer, false);
  assert.equal(parse('--out', '/tmp/run.json').quantumIssuer, false);
});

test('--quantum-issuer turns the ML-DSA issuer on and nothing else', () => {
  assert.deepEqual(parse('--quantum-issuer'), { out: null, demoKeys: null, quantumIssuer: true });
});

test('--quantum-issuer goes with --out and --demo-keys, in any order', () => {
  const all = { out: '/repo/.cache/q/run.json', demoKeys: '/repo/.demo-keys', quantumIssuer: true };
  assert.deepEqual(parse('--quantum-issuer', '--out', '.cache/q/run.json'), { ...all, demoKeys: null });
  assert.deepEqual(parse('--quantum-issuer', '--out', '.cache/q/run.json', '--demo-keys', '.demo-keys'), all);
  assert.deepEqual(parse('--out', '.cache/q/run.json', '--demo-keys', '.demo-keys', '--quantum-issuer'), all);
});

test('--quantum-issuer does not lift the rules for keys and recordings', () => {
  assert.throws(() => parse('--quantum-issuer', '--demo-keys', '.demo-keys'), /needs --out/);
  assert.throws(() => parse('--quantum-issuer', '--demo-keys', 'web/keys', '--out', '/tmp/run.json'), /must be .demo-keys/);
  assert.throws(() => parse('--quantum-issuer', '--out', 'fixtures/confidential-engine/testnet-run-v2/latest.json'), /must not be in fixtures/);
});
