// SPDX-License-Identifier: Apache-2.0
// Command line of the testnet runner, and the demo auditor key files. DEMO-ONLY.
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { isAbsolute, join, relative, resolve, sep } from 'node:path';
import { parseArgs } from 'node:util';

export interface RunOptions {
  /** Run file to write instead of the committed recording. */
  out: string | null;
  /** Folder for the two demo auditor keys. Null: every key is discarded at exit. */
  demoKeys: string | null;
  /** The issuer approves with an ML-DSA-65 key held by a smart account, not with an ed25519 key. */
  quantumIssuer: boolean;
}

/**
 * `--out <file>` writes the run there and leaves the recording alone. `--demo-keys <dir>` also
 * writes the two auditor keys, and needs `--out`: a recording made with known keys must never
 * replace the committed one. Inside the repository keys go only to `.demo-keys/` (git-ignored).
 * `--quantum-issuer` changes who signs for the issuer, and none of these rules.
 */
export function parseOptions(argv: string[], root: string, cwd = process.cwd()): RunOptions {
  const { values } = parseArgs({ args: argv, options: { out: { type: 'string' }, 'demo-keys': { type: 'string' }, 'quantum-issuer': { type: 'boolean', default: false } }, strict: true });
  const path = (v: string | undefined) => (v ? resolve(cwd, v) : null);
  const out = path(values.out);
  const demoKeys = path(values['demo-keys']);
  const inside = (p: string) => {
    const r = relative(root, p);
    return r !== '..' && !r.startsWith(`..${sep}`) && !isAbsolute(r);
  };
  if (demoKeys && !out) throw new Error('--demo-keys needs --out <file>: a run with known keys must not replace the recording');
  if (demoKeys && inside(demoKeys) && relative(root, demoKeys).split(sep)[0] !== '.demo-keys') throw new Error('--demo-keys inside the repository must be .demo-keys, which git ignores (G-SECRETS)');
  const fixtures = join(root, 'fixtures');
  if (out && (out === fixtures || out.startsWith(fixtures + sep))) throw new Error('--out must not be in fixtures/, where the recordings are');
  return { out, demoKeys, quantumIssuer: values['quantum-issuer'] };
}

export interface DemoKey {
  file: string;
  address: string;
  secret: string;
}

/** Write auditor keys for the web page, readable by this user only. Returns the paths. */
export function writeDemoKeys(dir: string, contract: string, keys: DemoKey[]): string[] {
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  return keys.map((k) => {
    const path = join(dir, k.file);
    rmSync(path, { force: true }); // the mode below applies to new files only
    const body = { kind: 'sik-ce/demo-auditor-key/v1', address: k.address, secret: k.secret, contract };
    writeFileSync(path, JSON.stringify(body, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
    return path;
  });
}
