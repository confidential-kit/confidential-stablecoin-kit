// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GZK_BANNER_LINE, bannerBlock, csvBannerRow, hasBanner } from '../src/banner.ts';
import { main } from '../src/cli.ts';

async function run(args: string[]): Promise<{ code: number; out: string; err: string }> {
  let out = '';
  let err = '';
  const code = await main(args, (s) => (out += s), (s) => (err += s));
  return { code, out, err };
}

test('the banner states the gate honestly', () => {
  assert.ok(hasBanner(GZK_BANNER_LINE));
  assert.ok(hasBanner(bannerBlock()));
  assert.match(GZK_BANNER_LINE, /NOT zero-knowledge/);
  assert.match(GZK_BANNER_LINE, /Testnet only/);
  assert.ok(csvBannerRow().startsWith('# '));
  assert.ok(!/private|hidden/i.test(GZK_BANNER_LINE.replace(/not private/i, '')), 'must not claim privacy');
});

test('every cli invocation prints the banner on stderr first (smoke)', async () => {
  for (const args of [['banner'], ['help'], ['sync'], ['bogus'], []]) {
    const r = await run(args);
    assert.ok(hasBanner(r.err), `no banner for ${JSON.stringify(args)}`);
  }
});

test('unimplemented commands exit 3 and name their ticket', async () => {
  const r = await run(['keys', 'derive-vk']);
  assert.equal(r.code, 3);
  assert.match(r.err, /NotImplemented\(CV-011\)/);
  const k = await run(['disclose', 'request-keygen']);
  assert.equal(k.code, 3);
  assert.match(k.err, /NotImplemented\(CV-033\)/);
});

test('usage errors exit 2', async () => {
  assert.equal((await run([])).code, 2);
  assert.equal((await run(['bogus'])).code, 2);
});

test('keys are refused on the command line', async () => {
  const r = await run(['timeline', '--vk', '0x1234']);
  assert.equal(r.code, 1);
  assert.match(r.err, /E_KEY_IN_ARGV/);
  assert.ok(!r.err.includes('1234'), 'the key must not be echoed');
  const s = await run(['timeline', 'SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA']);
  assert.equal(s.code, 1);
});

test('cli end to end on a real capture: decode, timeline (no key), export, disclose build + verify', async () => {
  const { mkdtempSync, readFileSync, writeFileSync, chmodSync } = await import('node:fs');
  const { join } = await import('node:path');
  const { tmpdir } = await import('node:os');
  const dir = mkdtempSync(join(tmpdir(), 'cvw-cli-'));
  const log = new URL('../../../fixtures/confidential-viewer/testnet/token-cceb.eventlog.json', import.meta.url).pathname;
  const d = await run(['decode', '--log', log]);
  assert.equal(d.code, 0);
  assert.match(d.out, /transfer amount=<encrypted>/);
  const holder = 'GB7OPON3' as string;
  const reg = (await import('../src/replay/from-log.ts')).decodedInput(JSON.parse(readFileSync(log, 'utf8'))).events.find((e) => e.name === 'register' && e.account.startsWith(holder))!;
  const acct = (reg as { account: string }).account;
  const tlPath = join(dir, 'tl.json');
  const t = await run(['timeline', '--log', log, '--account', acct, '--out', tlPath, '--symbol', 'XLM']);
  assert.equal(t.code, 0, t.err);
  assert.match(t.out, /W_NO_KEY/);
  assert.equal((await run(['timeline', '--log', log, '--account', acct, '--out', tlPath])).code, 2, 'refuses to overwrite');
  const vk = join(dir, 'vk.hex');
  writeFileSync(vk, '0x1234');
  chmodSync(vk, 0o600);
  const withKey = await run(['timeline', '--log', log, '--account', acct, '--out', join(dir, 'k.json'), '--vk-file', vk]);
  assert.equal(withKey.code, 1);
  assert.match(withKey.err, /E_BACKEND_NONCONFORMANT.*CV-005/);
  const e = await run(['export', '--timeline', tlPath, '--out', join(dir, 'books')]);
  assert.equal(e.code, 0, e.err);
  assert.match(readFileSync(join(dir, 'books', 'books.csv'), 'utf8'), /G-ZK/);
  const pkg = join(dir, 'pkg.json');
  const b = await run(['disclose', 'build', '--timeline', tlPath, '--out', pkg]);
  assert.equal(b.code, 0, b.err);
  const v = await run(['disclose', 'verify', '--package', pkg, '--log', log]);
  assert.equal(v.code, 0, v.out + v.err);
  assert.match(v.out, /VERIFIED/);
  const p = JSON.parse(readFileSync(pkg, 'utf8'));
  p.statements[0].amount = '1';
  writeFileSync(pkg, JSON.stringify(p));
  const bad = await run(['disclose', 'verify', '--package', pkg, '--log', log]);
  assert.equal(bad.code, 1);
  assert.match(bad.out, /E_PACKAGE_INTEGRITY/);
});
