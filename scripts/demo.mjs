// SPDX-License-Identifier: Apache-2.0
// The demo in one command. DEMO-ONLY, TESTNET-ONLY.
//
//   pnpm demo              build, make one fresh testnet run with throwaway keys, write the two
//                          auditor keys to .demo-keys/, serve the page for that run, and keep the
//                          run's program alive so that the page can send more payments
//   pnpm demo --recorded   build and serve the page for the committed recording: no keys, no testnet
//   --quantum-issuer       with a fresh run: the issuer approves payments with a quantum-resistant
//                          signature (ML-DSA) from a smart account; not together with --recorded
//   --port <n>             port on 127.0.0.1 (default 4330, or the next free one)
//
// The run file and the page go to .cache/demo/ (git-ignored). The committed recording is not touched.
// Ctrl+C ends the page and the program that holds the keys.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, rmSync } from 'node:fs';
import { createServer } from 'node:net';
import { join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { parseArgs } from 'node:util';

const ROOT = resolve(import.meta.dirname, '..');
const KEYS = join(ROOT, '.demo-keys');
const OUT = join(ROOT, '.cache/demo');
const RUN = join(OUT, 'run.json');
const VITE = join(ROOT, 'web/node_modules/.bin/vite');
const READY = 'live session ready'; // printed by packages/engine-testnet/run.ts

/** Every program started here that has not ended. */
const running = new Set();
let ending = false;
let serving = false;

/** End every program started here, then this one. */
async function end(code) {
  if (ending) return;
  ending = true;
  const ended = [...running].map((child) => new Promise((done) => child.once('close', done)));
  for (const child of running) child.kill('SIGTERM');
  const late = setTimeout(() => running.forEach((child) => child.kill('SIGKILL')), 5000);
  await Promise.all(ended);
  clearTimeout(late);
  process.exit(code);
}

class Stop extends Error {}
function stop(message) {
  throw new Stop(message);
}

function options() {
  let values;
  try {
    ({ values } = parseArgs({ options: { recorded: { type: 'boolean', default: false }, 'quantum-issuer': { type: 'boolean', default: false }, port: { type: 'string', default: '4330' } } }));
  } catch (e) {
    return stop(e.message);
  }
  const port = Number(values.port);
  if (!Number.isInteger(port) || port < 1024 || port > 65_000) stop(`--port must be a number from 1024 to 65000, not "${values.port}"`);
  if (values.recorded && values['quantum-issuer']) stop('--quantum-issuer needs a fresh run, so it does not go with --recorded');
  return { recorded: values.recorded, quantum: values['quantum-issuer'], port };
}

/** Start a program. `ended` gives null when it succeeded, else what happened in plain words. */
function start(command, args, { cwd = ROOT, env = {}, stdio = 'inherit' } = {}) {
  const child = spawn(command, args, { cwd, env: { ...process.env, ...env }, stdio });
  running.add(child);
  const ended = new Promise((done) => {
    child.once('error', (e) => { running.delete(child); done(`could not start: ${e.message}`); });
    child.once('close', (code, signal) => { running.delete(child); done(signal ? 'was interrupted' : code === 0 ? null : 'failed (see the lines above)'); });
  });
  return { child, ended };
}

/** Run a program to its end; stop with a plain message if it fails. */
async function step(title, command, args, o) {
  console.log(`\n== ${title}`);
  const problem = await start(command, args, o).ended;
  if (problem) stop(`${title} ${problem}`);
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

/** The run on testnet. Returns when it takes payments; its program then stays alive with the keys. */
async function startRun(quantum, port, livePort) {
  const title = 'Make one run on Stellar testnet (about four minutes)';
  console.log(`\n== ${title}`);
  const args = ['--network-family-autoselection-attempt-timeout=3000', 'run.ts', '--demo-keys', KEYS, '--out', RUN, '--live', String(livePort), '--page-port', String(port), ...(quantum ? ['--quantum-issuer'] : [])];
  // The ipc channel tells the program when this one is gone, however it ended.
  const { child, ended } = start(process.execPath, args, { cwd: join(ROOT, 'packages/engine-testnet'), stdio: ['ignore', 'pipe', 'inherit', 'ipc'] });
  const ready = new Promise((done) => {
    createInterface({ input: child.stdout }).on('line', (line) => {
      console.log(line);
      if (line === READY) done(null);
    });
  });
  const problem = await Promise.race([ready, ended.then((why) => why ?? 'ended before it could take payments')]);
  if (problem) stop(`${title} ${problem}`);
  return { ended }; // in an object: a bare promise would be awaited by the caller
}

async function main() {
  const { recorded, quantum, port: wanted } = options();
  const SITE = join(OUT, recorded ? 'site-recorded' : 'site'); // so that one demo does not replace the page of another

  const [major, minor] = process.versions.node.split('.').map(Number);
  if (major < 22 || (major === 22 && minor < 18)) stop(`Node.js 22.18 or later is needed; this is ${process.versions.node}`);
  need('cargo', 'build the Rust code', 'https://rustup.rs');
  if (!recorded) need('stellar', 'build the contract', 'https://developers.stellar.org/docs/tools/cli');

  if (![VITE, join(ROOT, 'packages/engine-testnet/node_modules')].every(existsSync)) await step('Install the JavaScript packages', 'pnpm', ['install', '--frozen-lockfile']);

  await step('Build the browser module (ce-web)', 'cargo', ['build', '--locked', '--target', 'wasm32-unknown-unknown', '--profile', 'release-wasm', '-p', 'sik-ce-web']);
  let port;
  let livePort;
  let runner = null;
  if (!recorded) {
    await step('Build the ce tool', 'cargo', ['build', '--locked', '-p', 'sik-ce-client', '--bin', 'ce']);
    await step('Build the contract', 'bash', ['scripts/confidential-engine/build-wasm.sh']);
    rmSync(RUN, { force: true }); // the keys of an earlier demo stay until this run succeeds and replaces them
    port = await freePort(wanted); // now, because the run's program answers only the page at this address
    livePort = await freePort(port + 1);
    runner = await startRun(quantum, port, livePort);
  }
  await step('Build the page', VITE, ['build', '--outDir', SITE, '--logLevel', 'warn'], { cwd: join(ROOT, 'web'), env: { SIK_RUN: recorded ? undefined : RUN, SIK_LIVE: recorded ? undefined : '1', SIK_LIVE_PORT: undefined } });

  port ??= await freePort(wanted);
  const page = start(VITE, ['preview', '--outDir', SITE, '--port', String(port), '--strictPort', '--logLevel', 'warn'], { cwd: join(ROOT, 'web'), env: { SIK_LIVE_PORT: recorded ? undefined : String(livePort) } });

  console.log(`\nPage:  http://127.0.0.1:${port}/`);
  if (recorded) {
    console.log('Shows the committed recording. Its keys were discarded, so no key opens its payments.');
  } else {
    console.log('Send a payment yourself under "Send a payment". It goes to testnet; this program holds the throwaway keys and signs.');
    console.log(`Keys:  ${join(KEYS, 'auditor-1.json')}   opens the one payment of this run that names it`);
    console.log(`       ${join(KEYS, 'auditor-2.json')}   opens none of this run's payments`);
    console.log('Load one in the page under "Open as auditor". Each also opens the payments you send that name its auditor.');
  }
  console.log('Stop with Ctrl+C.');
  serving = true;

  const ends = [page.ended.then((problem) => `The page server ${problem ?? 'ended'}`)];
  if (runner) ends.push(runner.ended.then((problem) => `The program that sends the payments ${problem ?? 'ended'}`));
  stop(await Promise.race(ends));
}

for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, () => void end(serving ? 0 : 1));
try {
  await main();
} catch (e) {
  if (!ending) {
    console.error(`\ndemo: ${e instanceof Stop ? e.message : (e?.stack ?? e)}`);
    await end(1);
  }
}
