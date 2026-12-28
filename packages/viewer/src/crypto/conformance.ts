// SPDX-License-Identifier: Apache-2.0
// Conformance of a CryptoBackend against OZ's cross-language primitive vectors (reference only,
// not copied): fixtures/oz-primitive-vectors/MANIFEST.json lists the 18 upstream files with
// SHA-256; scripts/verify-oz-vectors.ts downloads them to .cache/ and checks the hashes.
import { readFile } from 'node:fs/promises';
import { NotImplemented } from '../errors.ts';
import { sha256Hex } from '../canonical.ts';
import type { CryptoBackend } from './port.ts';

export interface VectorManifest {
  schema: 'cvw-oz-vector-manifest/1';
  upstream: { repo: string; tag: string; commit: string; path: string };
  count: number;
  files: { name: string; sha256: string; bytes: number }[];
}

export async function readManifest(path: string): Promise<VectorManifest> {
  return JSON.parse(await readFile(path, 'utf8')) as VectorManifest;
}

/** Check cached upstream vector files against the manifest. Returns names that are missing or differ. */
export async function verifyCachedVectors(manifest: VectorManifest, cacheDir: string): Promise<{ ok: string[]; missing: string[]; mismatched: string[] }> {
  const ok: string[] = [];
  const missing: string[] = [];
  const mismatched: string[] = [];
  for (const f of manifest.files) {
    let bytes: Buffer;
    try {
      bytes = await readFile(`${cacheDir}/${f.name}`);
    } catch {
      missing.push(f.name);
      continue;
    }
    (sha256Hex(bytes) === f.sha256 ? ok : mismatched).push(f.name);
  }
  return { ok, missing, mismatched };
}

/** Run every vector the backend can be asked about; fails closed on any mismatch. */
export function runConformance(_backend: CryptoBackend, _cacheDir: string): Promise<{ passed: number; failed: string[] }> {
  throw new NotImplemented('CV-005');
}
