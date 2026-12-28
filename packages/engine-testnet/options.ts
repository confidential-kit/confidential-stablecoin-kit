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
  /** Keep running after the run and take payments from the page (live/). Left out without `--live`. */
  live?: { port: number; pagePort: number };
}

/** `--live` and `--page-port`: both or neither, two different ports that need no special rights. */
function livePorts(live: string | undefined, page: string | undefined): RunOptions['live'] {
  if (live === undefined && page === undefined) return undefined;
  if (live === undefined || page === undefined) throw new Error('--live <port> and --page-port <port> go together');
  const port = (name: string, v: string) => {
    const n = /^\d{4,5}$/.test(v) ? Number(v) : 0;
    if (n < 1024 || n > 65_535) throw new Error(`${name} must be a port from 1024 to 65535`);
    return n;
  };
  const ports = { port: port('--live', live), pagePort: port('--page-port', page) };
  if (ports.port === ports.pagePort) throw new Error('--live and --page-port must be two different ports');
  return ports;
}

/**
 * `--out <file>` writes the run there and leaves the recording alone. `--demo-keys <dir>` also
 * writes the two auditor keys, and needs `--out`: a recording made with known keys must never
 * replace the committed one. Inside the repository keys go only to `.demo-keys/` (git-ignored).
 * `--quantum-issuer` changes who signs for the issuer, and none of these rules. `--live` needs
 * `--demo-keys`: the page opens the new payments with those keys.
 */
export function parseOptions(argv: string[], root: string, cwd = process.cwd()): RunOptions {
  const { values } = parseArgs({ args: argv, options: { out: { type: 'string' }, 'demo-keys': { type: 'string' }, 'quantum-issuer': { type: 'boolean', default: false }, live: { type: 'string' }, 'page-port': { type: 'string' } }, strict: true });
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
  const live = livePorts(values.live, values['page-port']);
  if (live && !demoKeys) throw new Error('--live needs --demo-keys <dir>: the page opens the new payments with those keys');
  return { out, demoKeys, quantumIssuer: values['quantum-issuer'], ...(live ? { live } : {}) };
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
