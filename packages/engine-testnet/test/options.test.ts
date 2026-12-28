// SPDX-License-Identifier: Apache-2.0
// Keys are written only when asked for, and never beside the recording. No network. DEMO-ONLY.
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { parseOptions, writeDemoKeys } from '../options.ts';

const ROOT = '/repo';
const parse = (...argv: string[]) => parseOptions(argv, ROOT, ROOT);

test('without options no key and no other run file is written', () => {
  assert.deepEqual(parse(), { out: null, demoKeys: null, quantumIssuer: false });
});

test('demo keys go only to .demo-keys or outside the repository, and only with --out', () => {
  assert.deepEqual(parse('--demo-keys', '.demo-keys', '--out', '.cache/demo/run.json'), { out: '/repo/.cache/demo/run.json', demoKeys: '/repo/.demo-keys', quantumIssuer: false });
  assert.equal(parse('--demo-keys', '/tmp/keys', '--out', '/tmp/run.json').demoKeys, '/tmp/keys');
  assert.throws(() => parse('--demo-keys', '.demo-keys'), /needs --out/);
  assert.throws(() => parse('--demo-keys', 'web/keys', '--out', '/tmp/run.json'), /must be .demo-keys/);
  assert.throws(() => parse('--demo-keys', '.', '--out', '/tmp/run.json'), /must be .demo-keys/);
});

test('the recordings cannot be overwritten and unknown options are refused', () => {
  assert.throws(() => parse('--out', 'fixtures/confidential-engine/testnet-run-v2/latest.json'), /must not be in fixtures/);
  assert.throws(() => parse('--keys', 'x'), /Unknown option/);
});

test('key files are readable by the owner only, also when they replace older ones', () => {
  const dir = mkdtempSync(join(tmpdir(), 'csk-keys-'));
  try {
    writeFileSync(join(dir, 'auditor-1.json'), 'old', { mode: 0o644 });
    const [path] = writeDemoKeys(dir, 'C1', [{ file: 'auditor-1.json', address: 'G1', secret: '00'.repeat(32) }]);
    assert.equal(statSync(path!).mode & 0o777, 0o600);
    assert.deepEqual(JSON.parse(readFileSync(path!, 'utf8')), { kind: 'sik-ce/demo-auditor-key/v1', address: 'G1', secret: '00'.repeat(32), contract: 'C1' });
    assert.deepEqual(readdirSync(dir), ['auditor-1.json']);
  } finally {
    rmSync(dir, { recursive: true });
  }
});
