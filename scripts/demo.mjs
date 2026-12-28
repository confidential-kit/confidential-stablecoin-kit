// SPDX-License-Identifier: Apache-2.0
// The demo in one command. DEMO-ONLY, TESTNET-ONLY.
//
//   pnpm demo              build, make one fresh testnet run with throwaway keys, write the two
//                          auditor keys to .demo-keys/, and serve the page for that run
//   pnpm demo --recorded   build and serve the page for the committed recording: no keys, no testnet
//   --quantum-issuer       with a fresh run: the issuer approves payments with a quantum-resistant
//                          signature (ML-DSA) from a smart account; not together with --recorded
//   --port <n>             port on 127.0.0.1 (default 4330, or the next free one)
//
// The run file and the page go to .cache/demo/ (git-ignored). The committed recording is not touched.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, rmSync } from 'node:fs';
import { createServer } from 'node:net';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';

const ROOT = resolve(import.meta.dirname, '..');
const KEYS = join(ROOT, '.demo-keys');
const OUT = join(ROOT, '.cache/demo');
const RUN = join(OUT, 'run.json');
const VITE = join(ROOT, 'web/node_modules/.bin/vite');

function stop(message) {
  console.error(`\ndemo: ${message}`);
  process.exit(1);
}

function options() {
  try {
    const { values } = parseArgs({ options: { recorded: { type: 'boolean', default: false }, 'quantum-issuer': { type: 'boolean', default: false }, port: { type: 'string', default: '4330' } } });
    const port = Number(values.port);
    if (!Number.isInteger(port) || port < 1024 || port > 65_000) stop(`--port must be a number from 1024 to 65000, not "${values.port}"`);
    if (values.recorded && values['quantum-issuer']) stop('--quantum-issuer needs a fresh run, so it does not go with --recorded');
    return { recorded: values.recorded, quantum: values['quantum-issuer'], port };
  } catch (e) {
    return stop(`${e.message}\nUsage: pnpm demo [--recorded | --quantum-issuer] [--port <n>]`);
  }
}

/** Run a program from the repository root; stop with a plain message if it fails. */
function step(title, command, args, { cwd = ROOT, env = {} } = {}) {
  console.log(`\n== ${title}`);
  const r = spawnSync(command, args, { cwd, env: { ...process.env, ...env }, stdio: 'inherit' });
  if (r.error) stop(`${title} could not start: ${r.error.message}`);
  if (r.signal) stop(`${title} was interrupted`);
  if (r.status !== 0) stop(`${title} failed (see the lines above)`);
}

function need(command, why, install) {
  const r = spawnSync(command, ['--version'], { cwd: ROOT, encoding: 'utf8' });
  if (r.error) stop(`${command} was not found. It is needed to ${why}. Install: ${install}`);
  if (r.status !== 0) stop(`"${command} --version" failed. It is needed to ${why}.\n${r.stderr}`);
}

async function freePort(from) {
  for (let port = from; port < from + 20; port++) {
    const free = await new Promise((done) => {
      const s = createServer().once('error', () => done(false));
      s.listen(port, '127.0.0.1', () => s.close(() => done(true)));
    });
    if (free) return port;
  }
  return stop(`no free port from ${from} to ${from + 19}. Choose one with --port`);
}

const { recorded, quantum, port: wanted } = options();
const SITE = join(OUT, recorded ? 'site-recorded' : 'site'); // so that one demo does not replace the page of another

const [major, minor] = process.versions.node.split('.').map(Number);
if (major < 22 || (major === 22 && minor < 18)) stop(`Node.js 22.18 or later is needed; this is ${process.versions.node}`);
need('cargo', 'build the Rust code', 'https://rustup.rs');
if (!recorded) need('stellar', 'build the contract', 'https://developers.stellar.org/docs/tools/cli');

if (![VITE, join(ROOT, 'packages/engine-testnet/node_modules')].every(existsSync)) step('Install the JavaScript packages', 'pnpm', ['install', '--frozen-lockfile']);

step('Build the browser module (ce-web)', 'cargo', ['build', '--locked', '--target', 'wasm32-unknown-unknown', '--profile', 'release-wasm', '-p', 'sik-ce-web']);
if (!recorded) {
  step('Build the ce tool', 'cargo', ['build', '--locked', '-p', 'sik-ce-client', '--bin', 'ce']);
  step('Build the contract', 'bash', ['scripts/confidential-engine/build-wasm.sh']);
  rmSync(RUN, { force: true }); // the keys of an earlier demo stay until this run succeeds and replaces them
  step('Make one run on Stellar testnet (about four minutes)', process.execPath, ['--network-family-autoselection-attempt-timeout=3000', 'run.ts', '--demo-keys', KEYS, '--out', RUN, ...(quantum ? ['--quantum-issuer'] : [])], { cwd: join(ROOT, 'packages/engine-testnet') });
}
step('Build the page', VITE, ['build', '--outDir', SITE, '--logLevel', 'warn'], { cwd: join(ROOT, 'web'), env: { SIK_RUN: recorded ? undefined : RUN } });

const port = await freePort(wanted);
const server = spawn(VITE, ['preview', '--outDir', SITE, '--port', String(port), '--strictPort', '--logLevel', 'warn'], { cwd: join(ROOT, 'web'), stdio: 'inherit' });
server.on('exit', (code) => process.exit(code ?? 0));
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => server.kill(signal));

console.log(`\nPage:  http://127.0.0.1:${port}/`);
if (recorded) {
  console.log('Shows the committed recording. Its keys were discarded, so no key opens its payments.');
} else {
  console.log(`Keys:  ${join(KEYS, 'auditor-1.json')}   opens one payment`);
  console.log(`       ${join(KEYS, 'auditor-2.json')}   opens nothing`);
  console.log('Load one in the page under "Open as auditor". The keys are throwaway testnet keys.');
}
console.log('Stop with Ctrl+C.');
