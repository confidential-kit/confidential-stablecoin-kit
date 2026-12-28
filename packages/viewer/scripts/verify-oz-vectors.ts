// SPDX-License-Identifier: Apache-2.0
// Download OZ's primitive vectors at the pinned commit into .cache/oz-vectors/ (git-ignored) and
// verify each against fixtures/oz-primitive-vectors/MANIFEST.json. REFERENCE ONLY: nothing is
// copied into the repository. Read-only network access to raw.githubusercontent.com.
//   node scripts/verify-oz-vectors.ts --download [--cache DIR]
//   node scripts/verify-oz-vectors.ts             (verify only; offline)
import { mkdir, writeFile } from 'node:fs/promises';
import { parseArgs } from 'node:util';
import { readManifest, verifyCachedVectors } from '../src/crypto/conformance.ts';
import { sha256Hex } from '../src/canonical.ts';
import { tuneNetwork } from '../src/net.ts';

tuneNetwork();

const { values } = parseArgs({ options: { download: { type: 'boolean', default: false }, cache: { type: 'string', default: '.cache/oz-vectors' } } });
const cache = values.cache as string;
const manifest = await readManifest(new URL('../../../fixtures/confidential-viewer/oz-primitive-vectors/MANIFEST.json', import.meta.url).pathname);

if (values.download) {
  await mkdir(cache, { recursive: true });
  for (const f of manifest.files) {
    const url = `https://raw.githubusercontent.com/OpenZeppelin/stellar-contracts/${manifest.upstream.commit}/${manifest.upstream.path}/${f.name}`;
    const res = await fetch(url);
    if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`);
    const bytes = new Uint8Array(await res.arrayBuffer());
    if (sha256Hex(bytes) !== f.sha256) throw new Error(`${f.name}: SHA-256 differs from the manifest; refusing to cache`);
    await writeFile(`${cache}/${f.name}`, bytes);
  }
}
const r = await verifyCachedVectors(manifest, cache);
console.log(`ok=${r.ok.length} missing=${r.missing.length} mismatched=${r.mismatched.length} of ${manifest.count}`);
process.exitCode = r.missing.length || r.mismatched.length ? 1 : 0;
