// SPDX-License-Identifier: Apache-2.0
// CSK-006: the browser build of ce-web, loaded the way a page loads it (work/CSK-006/API.md).
// DEMO-ONLY.
//
//   node --test crates/ce-web/tests/browser.test.mjs
//
// CE_WEB_WASM: the wasm32-unknown-unknown build
//              (default target/wasm32-unknown-unknown/release-wasm/sik_ce_web.wasm)
// CE_BIN:      the native `ce` tool (default target/debug/ce)
//
// Nothing is skipped: a missing file fails every test. Secrets and payments are made here at run
// time by `ce` and are never written to disk (G-SECRETS).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const WASM = resolve(
  ROOT,
  process.env.CE_WEB_WASM ?? 'target/wasm32-unknown-unknown/release-wasm/sik_ce_web.wasm',
);
const CE_BIN = resolve(ROOT, process.env.CE_BIN ?? 'target/debug/ce');

const OPENED = 0;
const NOT_THIS_KEY = 1;
const BAD_INPUT = 2;
const SENTINEL = 0xa5;

function wasmModule() {
  if (!existsSync(WASM)) {
    assert.fail(`browser build missing: ${WASM} (build sik-ce-web for wasm32-unknown-unknown, or set CE_WEB_WASM)`);
  }
  return new WebAssembly.Module(readFileSync(WASM));
}

/** Instantiated with no imports at all. */
const load = () => new WebAssembly.Instance(wasmModule(), {}).exports;

function ce(op, request) {
  if (!existsSync(CE_BIN)) {
    assert.fail(`ce tool missing: ${CE_BIN} (cargo build -p sik-ce-client, or set CE_BIN)`);
  }
  const r = spawnSync(CE_BIN, [op], { input: JSON.stringify(request), encoding: 'utf8' });
  assert.equal(r.status, 0, `ce ${op}: ${r.stdout}`);
  return JSON.parse(r.stdout);
}

const bytes = (hex) => new Uint8Array(Buffer.from(hex, 'hex'));
/** XDR(ScVal::Address) of a random account address. */
const address = () => '00000012' + '00'.repeat(8) + randomBytes(32).toString('hex');
const auditorKey = () => ce('keygen', { kind: 'auditor' });

/** Ciphertexts of a payment, with a copy for `auditor` unless it is undefined. */
function payment(amount, auditor) {
  const ctx = {
    contract: address(), network: randomBytes(32).toString('hex'), issuer_epoch: 1,
    auditor_epoch: 0, range_mode: 0, from: address(), to: address(), from_version: 1,
    valid_until: 1000,
  };
  const request = {
    sender_key: ce('keygen', { kind: 'holder' }).public,
    receiver_key: ce('keygen', { kind: 'holder' }).public,
    issuer_key: ce('keygen', { kind: 'issuer' }).public,
    amount: amount.toString(),
    ctx,
  };
  if (auditor) {
    request.auditor_key = auditor.public;
    request.ctx = { ...ctx, auditor: address(), auditor_epoch: 1 };
  }
  return bytes(ce('transfer', request).ciphertexts);
}

/** One call as a page makes it: allocate, copy in, open, read out, free. */
function open(web, secret, ciphertexts) {
  assert.equal(secret.length, 32);
  const buffers = [secret, ciphertexts, new Uint8Array(8).fill(SENTINEL)].map((data) => {
    const len = Math.max(data.length, 1);
    const ptr = web.ce_alloc(len) >>> 0;
    assert.notEqual(ptr, 0, 'ce_alloc failed');
    // A new view each time: the memory may have grown.
    new Uint8Array(web.memory.buffer).set(data, ptr);
    return { ptr, len };
  });
  const [s, c, out] = buffers;
  const status = web.ce_open_payment(s.ptr, c.ptr, ciphertexts.length, out.ptr);
  const amount = new DataView(web.memory.buffer).getBigUint64(out.ptr, true);
  for (const { ptr, len } of buffers) web.ce_free(ptr, len);
  return { status, amount };
}

test('needs nothing from the page and offers only the three calls', () => {
  const module = wasmModule();
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const exports = WebAssembly.Module.exports(module);
  const functions = exports.filter((e) => e.kind === 'function').map((e) => e.name);
  assert.deepEqual(functions.sort(), ['ce_alloc', 'ce_free', 'ce_open_payment']);
  assert.ok(exports.some((e) => e.kind === 'memory' && e.name === 'memory'));
  load();
});

test('the named auditor opens the exact amount', () => {
  const web = load();
  const key = auditorKey();
  for (const amount of [1n, 65_536n, 300_123n, 2n ** 63n, 2n ** 64n - 1n]) {
    const result = open(web, bytes(key.secret), payment(amount, key));
    assert.deepEqual(result, { status: OPENED, amount });
  }
});

test('another key does not open it', () => {
  const web = load();
  const key = auditorKey();
  const wire = payment(300_123n, key);
  assert.deepEqual(open(web, bytes(key.secret), wire), { status: OPENED, amount: 300_123n });
  assert.equal(open(web, bytes(auditorKey().secret), wire).status, NOT_THIS_KEY);
  // The refusal leaves nothing behind that breaks the next call.
  assert.deepEqual(open(web, bytes(key.secret), wire), { status: OPENED, amount: 300_123n });
});

test('wrong lengths are bad input', () => {
  const web = load();
  const key = auditorKey();
  const wire = payment(7n, key);
  assert.deepEqual(open(web, bytes(key.secret), wire), { status: OPENED, amount: 7n });
  const long = new Uint8Array(1793);
  long.set(wire);
  for (const bad of [wire.slice(0, 0), wire.slice(0, 1), wire.slice(0, 1279), wire.slice(0, 1791), long]) {
    assert.equal(open(web, bytes(key.secret), bad).status, BAD_INPUT, `length ${bad.length}`);
  }
});

test('a zero or out-of-range secret is bad input', () => {
  const web = load();
  const key = auditorKey();
  const wire = payment(7n, key);
  assert.deepEqual(open(web, bytes(key.secret), wire), { status: OPENED, amount: 7n });
  assert.equal(open(web, new Uint8Array(32), wire).status, BAD_INPUT);
  assert.equal(open(web, new Uint8Array(32).fill(0xff), wire).status, BAD_INPUT);
});

test('a payment without an auditor copy is bad input', () => {
  const web = load();
  const key = auditorKey();
  const wire = payment(7n, key);
  assert.deepEqual(open(web, bytes(key.secret), wire), { status: OPENED, amount: 7n });
  const plain = payment(7n);
  assert.equal(plain.length, 1280);
  assert.equal(open(web, bytes(key.secret), plain).status, BAD_INPUT);
  assert.equal(open(web, bytes(key.secret), wire.slice(0, 1280)).status, BAD_INPUT);
});
