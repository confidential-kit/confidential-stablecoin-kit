// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { readManifest, verifyCachedVectors } from '../src/crypto/conformance.ts';
import { sha256Hex } from '../src/canonical.ts';
import { UPSTREAM } from '../src/config.ts';

const MANIFEST = new URL('../../../fixtures/confidential-viewer/oz-primitive-vectors/MANIFEST.json', import.meta.url).pathname;

test('the vector manifest pins 18 upstream files at the v0.8.0 commit and says why it is not 17', async () => {
  const m = await readManifest(MANIFEST);
  assert.equal(m.count, 18);
  assert.equal(m.files.length, 18);
  assert.equal(new Set(m.files.map((f) => f.name)).size, 18);
  assert.equal(m.upstream.commit, UPSTREAM.commit);
  assert.equal(m.upstream.tag, UPSTREAM.tag);
  for (const f of m.files) {
    assert.match(f.sha256, /^[0-9a-f]{64}$/);
    assert.ok(f.bytes > 0 && f.name.endsWith('.json'));
  }
  const raw = JSON.parse(await (await import('node:fs/promises')).readFile(MANIFEST, 'utf8'));
  assert.match(raw.count_note, /17/);
});

test('cached vectors are checked against the manifest hashes', async () => {
  const m = await readManifest(MANIFEST);
  const dir = await mkdtemp(join(tmpdir(), 'cvw-vec-'));
  const first = m.files[0]!;
  const r0 = await verifyCachedVectors(m, dir);
  assert.equal(r0.missing.length, 18);
  await writeFile(join(dir, first.name), 'not the real file');
  const r1 = await verifyCachedVectors(m, dir);
  assert.deepEqual(r1.mismatched, [first.name]);
  assert.equal(sha256Hex('not the real file') === first.sha256, false);
});
