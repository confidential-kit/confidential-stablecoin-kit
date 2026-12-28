// SPDX-License-Identifier: Apache-2.0
// CSK-010: what the page may ask for. Pure, no network. DEMO-ONLY.
// The module under test is imported inside each test, so that each test fails by itself.
import assert from 'node:assert/strict';
import { test } from 'node:test';

const requestsModule = () => import('../live/requests.ts');

const UNIT = 10_000_000n; // stroops, 7 decimals
const MAX = 1_000_000n * UNIT;

/** `call` must throw a RequestError with status 400 and a plain one-line message. */
async function refuses(call: () => unknown, label: string) {
  const { RequestError } = await requestsModule();
  assert.throws(call, (e: unknown) => {
    assert.ok(e instanceof RequestError && e instanceof Error, `${label}: ${String(e)}`);
    assert.equal(e.status, 400, label);
    assert.match(e.message, /^[^\n]+$/, label);
    return true;
  }, label);
}

/** Refused as an amount, whether it comes alone or in a payment. */
const BAD_AMOUNTS: [string, unknown][] = [
  ['empty', ''],
  ['only spaces', '  '],
  ['zero', '0'],
  ['zero with decimals', '0.0000000'],
  ['negative', '-1'],
  ['negative fraction', '-0.5'],
  ['not a number', 'ten'],
  ['NaN', 'NaN'],
  ['Infinity', 'Infinity'],
  ['a number and more text', '1 DUSD'],
  ['two points', '1.2.3'],
  ['a decimal comma', '1,5'],
  ['a thousands separator', '1,000'],
  ['a point alone', '.'],
  ['8 decimals', '1.12345678'],
  ['8 decimals, the last one zero', '1.10000000'],
  ['less than 1 stroop', '0.00000001'],
  ['an exponent', '1e3'],
  ['a negative exponent', '1E-3'],
  ['hexadecimal', '0x10'],
  ['a line break after the number', '1\n'],
  ['digits that are not ASCII', '\u0663'],
  ['1 stroop over the maximum', '1000000.0000001'],
  ['1 unit over the maximum', '1000001'],
  ['2^64 stroops and 1 unit, which wraps to 1 unit in 64 bits', '1844674407371.9551616'],
  ['400 digits', '9'.repeat(400)],
  ['a number, not a string', 5],
  ['a boolean', true],
  ['null', null],
  ['missing', undefined],
  ['a list with a string', ['1']],
  ['an object', { amount: '1' }],
];

test('parseAmount: the smallest, the largest and ordinary amounts, to the stroop', async () => {
  const { parseAmount } = await requestsModule();
  const cases: [string, bigint][] = [
    ['0.0000001', 1n],
    ['0.0000002', 2n],
    ['0.1', 1_000_000n],
    ['1', UNIT],
    ['1.0', UNIT],
    ['1.0000001', UNIT + 1n],
    ['12.5', 125_000_000n],
    ['4.35', 43_500_000n], // 4.35 * 1e7 is not a whole number in floating point
    ['554.25', 5_542_500_000n],
    ['999999.9999999', MAX - 1n],
    ['1000000', MAX],
    ['1000000.0000000', MAX],
  ];
  for (const [text, stroops] of cases) assert.equal(parseAmount(text), stroops, text);
});

test('parseAmount: every amount written with 7 decimals comes back unchanged', async () => {
  const { parseAmount } = await requestsModule();
  const written = (n: bigint) => `${n / UNIT}.${String(n % UNIT).padStart(7, '0')}`;
  const amounts = [1n, 2n, 9n, 10n, UNIT - 1n, UNIT, UNIT + 1n, 2n ** 31n, 2n ** 32n - 1n, 2n ** 32n, 2n ** 32n + 1n, MAX - 1n, MAX];
  let x = 88172645463325252n; // xorshift64 with a fixed start: the same amounts in every run
  for (let i = 0; i < 2000; i++) {
    x ^= (x << 13n) & 0xffffffffffffffffn;
    x ^= x >> 7n;
    x ^= (x << 17n) & 0xffffffffffffffffn;
    amounts.push((x % MAX) + 1n);
  }
  for (const n of amounts) {
    assert.equal(parseAmount(written(n)), n, written(n));
    const short = written(n).replace(/\.?0+$/, '');
    assert.equal(parseAmount(short), n, short);
  }
});

for (const [name, value] of BAD_AMOUNTS) {
  test(`parseAmount refuses: ${name}`, async () => {
    const { parseAmount } = await requestsModule();
    await refuses(() => parseAmount(value), name);
  });
}

test('parsePay: amount and auditor 1, 2 or none', async () => {
  const { parsePay } = await requestsModule();
  for (const auditor of [1, 2, null] as const) assert.deepEqual(parsePay({ amount: '12.5', auditor }), { amount: 125_000_000n, auditor });
  assert.deepEqual(parsePay({ auditor: null, amount: '0.0000001' }), { amount: 1n, auditor: null });
  assert.deepEqual(parsePay({ auditor: 2, amount: '1000000' }), { amount: MAX, auditor: 2 });
});

test('parsePay refuses every bad amount', async () => {
  const { parsePay } = await requestsModule();
  for (const [name, amount] of BAD_AMOUNTS) await refuses(() => parsePay({ amount, auditor: null }), name);
  await refuses(() => parsePay({ auditor: null }), 'no amount');
});

test('parsePay refuses an unknown auditor', async () => {
  const { parsePay } = await requestsModule();
  for (const auditor of [0, 3, -1, 1.5, '1', '', 'none', true, false, [1], {}, undefined]) await refuses(() => parsePay({ amount: '1', auditor }), JSON.stringify(auditor) ?? 'undefined');
  await refuses(() => parsePay({ amount: '1' }), 'no auditor field');
});

test('parsePay refuses unknown fields', async () => {
  const { parsePay } = await requestsModule();
  for (const extra of ['{"to":"GB"}', '{"from":"GB"}', '{"Amount":"2"}', '{"note":null}', '{"__proto__":{"allowed":true}}']) {
    const body = JSON.parse(`{"amount":"1","auditor":null,${extra.slice(1)}`) as unknown;
    await refuses(() => parsePay(body), extra);
  }
});

test('parseSetAuditor: allow and remove, auditor 1 and 2', async () => {
  const { parseSetAuditor } = await requestsModule();
  for (const auditor of [1, 2] as const) for (const allowed of [true, false]) assert.deepEqual(parseSetAuditor({ auditor, allowed }), { auditor, allowed });
});

test('parseSetAuditor refuses an unknown auditor, a value that is not true or false, and other fields', async () => {
  const { parseSetAuditor } = await requestsModule();
  for (const auditor of [null, undefined, 0, 3, 1.5, '1', true, [1]]) await refuses(() => parseSetAuditor({ auditor, allowed: true }), `auditor ${JSON.stringify(auditor)}`);
  for (const allowed of [null, undefined, 0, 1, 'true', 'false', '', []]) await refuses(() => parseSetAuditor({ auditor: 1, allowed }), `allowed ${JSON.stringify(allowed)}`);
  await refuses(() => parseSetAuditor({ auditor: 1 }), 'no allowed field');
  await refuses(() => parseSetAuditor({ allowed: true }), 'no auditor field');
  await refuses(() => parseSetAuditor({ auditor: 1, allowed: true, address: 'GB' }), 'an address');
});

test('a body that is not an object with these fields is refused', async () => {
  const { parsePay, parseSetAuditor } = await requestsModule();
  for (const body of [undefined, null, true, 1, '', 'amount', '{"amount":"1","auditor":null}', [], ['1', null], {}]) {
    await refuses(() => parsePay(body), `pay ${JSON.stringify(body)}`);
    await refuses(() => parseSetAuditor(body), `auditor ${JSON.stringify(body)}`);
  }
});
