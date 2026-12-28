// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmod, mkdtemp, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { inspect } from 'node:util';
import { hasTotalOrder } from '../src/sources/indexer.ts';
import { planSeam } from '../src/sources/source.ts';
import { EVENT_SPECS, balanceEventName, isKnownEventSymbol } from '../src/decode/specs.ts';
import { EVENT_NAMES } from '../src/model/events.ts';
import { ViewKey, parseViewKeyHex, readViewKeyFile, rejectKeyInArgv } from '../src/keys/viewkey.ts';
import { assertTestnet } from '../src/config.ts';
import { ViewerError } from '../src/errors.ts';

test('seam planning: archive below the RPC window, RPC above, gaps reported not hidden', () => {
  // RPC window starts at 5_367_055 (testnet getHealth, 2026-10-31); archive ingested through 5_300_000.
  const p = planSeam({ from: 5_250_000, to: 5_400_000 }, 5_367_055, 5_488_014, 5_300_000);
  assert.deepEqual(p.archive, { from: 5_250_000, to: 5_300_000 });
  assert.deepEqual(p.gaps, [{ from: 5_300_001, to: 5_367_054 }]);
  assert.deepEqual(p.rpc, { from: 5_367_055, to: 5_400_000 });
  assert.equal(p.seam, 5_367_055);
});

test('seam planning: no archive means a gap for anything below the retention floor', () => {
  const p = planSeam({ from: 1, to: 5_400_000 }, 5_367_055, 5_488_014, null);
  assert.equal(p.archive, null);
  assert.deepEqual(p.gaps, [{ from: 1, to: 5_367_054 }]);
});

test('seam planning: a range wholly inside the window needs no archive', () => {
  const p = planSeam({ from: 5_400_000, to: 5_450_000 }, 5_367_055, 5_488_014, null);
  assert.equal(p.archive, null);
  assert.deepEqual(p.gaps, []);
  assert.deepEqual(p.rpc, { from: 5_400_000, to: 5_450_000 });
});

test('an archive row set without tx_application_order does not give a total order', () => {
  assert.equal(hasTotalOrder([{ ledger_seq: 1, tx_hash: 'a', event_index: 0, tx_application_order: 0 }]), true);
  assert.equal(hasTotalOrder([{ ledger_seq: 1, tx_hash: 'a', event_index: 0 }]), false);
});

test('event spec table covers every event the viewer understands, with the topics OZ declares', () => {
  for (const n of EVENT_NAMES) assert.ok(EVENT_SPECS[n], n);
  assert.equal(EVENT_SPECS.transfer.topics.length, 2);
  assert.equal(EVENT_SPECS.spender_transfer.topics.length, 3);
  assert.equal(EVENT_SPECS.clawback.topics.length, 1);
  assert.equal(EVENT_SPECS.transfer.data.length, 9);
  assert.equal(EVENT_SPECS.withdraw.data[0]!.type, 'i128');
  assert.equal(balanceEventName('transfer'), 'transfer');
  assert.equal(balanceEventName('frozen'), null);
  assert.ok(isKnownEventSymbol('frozen') && !isKnownEventSymbol('nope'));
});

test('view keys never print', () => {
  const k = parseViewKeyHex('0xdeadbeef');
  assert.equal(k.expose(), 0xdeadbeefn);
  for (const s of [String(k), JSON.stringify({ k }), inspect(k), `${k}`]) assert.ok(!/deadbeef/i.test(s), s);
  assert.throws(() => new ViewKey(0n));
  assert.throws(() => parseViewKeyHex('zz'), ViewerError);
});

test('key files must be private', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'cvw-key-'));
  const f = join(dir, 'vk');
  await writeFile(f, '0x1234\n');
  await chmod(f, 0o644);
  await assert.rejects(readViewKeyFile(f), (e) => e instanceof ViewerError && e.code === 'E_KEY_PERMISSIONS');
  await chmod(f, 0o600);
  assert.equal((await readViewKeyFile(f)).expose(), 0x1234n);
});

test('argv key refusal and testnet-only guard', () => {
  assert.throws(() => rejectKeyInArgv(['--vk=1']), /never accepted/);
  assert.throws(() => rejectKeyInArgv(['--viewing-key', 'x']), /never accepted/);
  rejectKeyInArgv(['--vk-file', 'path']);
  assertTestnet('testnet');
  assert.throws(() => assertTestnet('Public Global Stellar Network ; September 2015'), (e) => e instanceof ViewerError && e.code === 'E_NETWORK_NOT_TESTNET');
});
