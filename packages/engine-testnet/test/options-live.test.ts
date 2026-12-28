// SPDX-License-Identifier: Apache-2.0
// CSK-010: `--live <port> --page-port <port>` is off unless asked for, and keeps the other rules.
// No network. DEMO-ONLY.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseOptions } from '../options.ts';

const ROOT = '/repo';
const parse = (...argv: string[]) => parseOptions(argv, ROOT, ROOT);
const KEYS = ['--demo-keys', '.demo-keys', '--out', '.cache/demo/run.json'];
const ports = (live: string, page: string) => [`--live=${live}`, `--page-port=${page}`];

/** Refused by a rule of ours, and not because the option is unknown. */
function refused(argv: string[], message = /./) {
  assert.throws(() => parse(...argv), (e: Error) => {
    assert.doesNotMatch(e.message, /Unknown option/, argv.join(' '));
    assert.match(e.message, message, argv.join(' '));
    return true;
  }, argv.join(' '));
}

test('--live and --page-port give both ports, as numbers, and change nothing else', () => {
  const expected = { out: '/repo/.cache/demo/run.json', demoKeys: '/repo/.demo-keys', quantumIssuer: false, live: { port: 5001, pagePort: 5002 } };
  assert.deepEqual(parse('--live', '5001', '--page-port', '5002', ...KEYS), expected);
  assert.deepEqual(parse(...KEYS, '--page-port', '5002', '--live', '5001'), expected);
});

test('without them there is no live session, and with them there is', () => {
  // `?? null`: see "Conflict to settle" in work/CSK-010/RED.md.
  assert.equal(parse().live ?? null, null);
  assert.equal(parse(...KEYS).live ?? null, null);
  assert.equal(parse('--quantum-issuer').live ?? null, null);
  assert.notEqual(parse(...ports('5001', '5002'), ...KEYS).live ?? null, null);
});

test('one of the two ports alone is refused', () => {
  refused(['--live', '5001', ...KEYS], /--page-port/);
  refused(['--page-port', '5002', ...KEYS], /--live/);
});

test('the lowest and the highest port are accepted', () => {
  assert.deepEqual(parse(...ports('1024', '65535'), ...KEYS).live, { port: 1024, pagePort: 65535 });
  assert.deepEqual(parse(...ports('65535', '1024'), ...KEYS).live, { port: 65535, pagePort: 1024 });
});

test('a port out of range or not a whole number is refused, for each of the two', () => {
  for (const bad of ['', '0', '80', '1023', '65536', '70537', '-5001', '5001.5', 'abc', '5001x', 'NaN', 'Infinity']) {
    refused([...ports(bad, '5002'), ...KEYS]);
    refused([...ports('5001', bad), ...KEYS]);
  }
});

test('the two ports must differ', () => {
  refused([...ports('5001', '5001'), ...KEYS]);
});

test('--live needs --demo-keys', () => {
  refused(ports('5001', '5002'), /--demo-keys/);
  refused([...ports('5001', '5002'), '--out', '/tmp/run.json'], /--demo-keys/);
});

test('--live does not lift the rules for keys and recordings', () => {
  refused([...ports('5001', '5002'), '--demo-keys', '.demo-keys'], /needs --out/);
  refused([...ports('5001', '5002'), '--demo-keys', 'web/keys', '--out', '/tmp/run.json'], /must be .demo-keys/);
  refused([...ports('5001', '5002'), '--demo-keys', '.demo-keys', '--out', 'fixtures/confidential-engine/testnet-run-v2/latest.json'], /must not be in fixtures/);
});
