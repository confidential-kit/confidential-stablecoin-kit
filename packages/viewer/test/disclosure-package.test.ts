// SPDX-License-Identifier: Apache-2.0
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GZK_BANNER_LINE } from '../src/banner.ts';
import { MANDATORY_LIMITATIONS, checkScope, seal, verifyIntegrity } from '../src/disclosure/package.ts';
import type { UnsealedPackage } from '../src/disclosure/package.ts';
import type { DisclosureStatement } from '../src/model/disclosure.ts';
import { ViewerError } from '../src/errors.ts';

const H = 'ab'.repeat(32);
const stmt = (ledger: number, over: Partial<DisclosureStatement> = {}): DisclosureStatement => ({
  id: { ledger, txHash: H, eventIndex: 0 },
  kind: 'deposit',
  counterparty: 'GCP',
  direction: 'in',
  amount: '5',
  provenBy: 'chain_public',
  bundle: null,
  text: 'Deposit of 5 SYM from GCP',
  ...over,
});

function unsealed(statements: DisclosureStatement[]): UnsealedPackage {
  return {
    schema: 'cvw-disclosure-package/1',
    banner: GZK_BANNER_LINE,
    network: 'testnet',
    contractId: 'C',
    generatedAt: '2026-10-31T00:00:00Z',
    toolVersion: '0.0.0',
    holder: 'GHOLDER',
    asset: { symbol: 'SYM', decimals: 7, underlying: null },
    request: { schema: 'cvw-disclosure-request/1', banner: GZK_BANNER_LINE, pR: { x: '1', y: '2' }, nu: '3', createdAt: '2026-10-31T00:00:00Z', label: 'test' },
    scope: { period: { fromLedger: 100, toLedger: 200, fromTime: 'a', toTime: 'b' }, counterparties: ['GCP'], kinds: ['deposit', 'transfer'], includeBalance: false },
    coverage: { range: { from: 100, to: 200 }, complete: true },
    statements,
    claims: { publicIn: '5', publicOut: '0', zkStatements: 0, unknownAmountEvents: 0 },
    limitations: [...MANDATORY_LIMITATIONS],
    integrity: undefined as never,
  } as UnsealedPackage;
}

test('sealed package verifies; any edit breaks the digest', () => {
  const { integrity: _drop, ...rest } = unsealed([stmt(150)]) as UnsealedPackage & { integrity?: unknown };
  const pkg = seal(rest as UnsealedPackage);
  verifyIntegrity(pkg);
  const tampered = structuredClone(pkg);
  tampered.statements[0]!.amount = '6';
  assert.throws(() => verifyIntegrity(tampered), (e) => e instanceof ViewerError && e.code === 'E_PACKAGE_INTEGRITY');
});

test('a package cannot drop the banner or a mandatory limitation', () => {
  const { integrity: _d, ...rest } = unsealed([stmt(150)]) as UnsealedPackage & { integrity?: unknown };
  const noBanner = seal({ ...(rest as UnsealedPackage), banner: 'hello' });
  assert.throws(() => verifyIntegrity(noBanner), /banner/);
  const noLimit = seal({ ...(rest as UnsealedPackage), limitations: MANDATORY_LIMITATIONS.slice(1) as string[] });
  assert.throws(() => verifyIntegrity(noLimit), /mandatory limitation/);
});

test('scope: period, counterparty, kind, duplicates and proof shape are enforced', () => {
  const scope = unsealed([]).scope;
  checkScope({ scope, statements: [stmt(150)] });
  assert.throws(() => checkScope({ scope, statements: [stmt(99)] }), /outside the declared scope/);
  assert.throws(() => checkScope({ scope, statements: [stmt(201)] }), /outside/);
  assert.throws(() => checkScope({ scope, statements: [stmt(150, { counterparty: 'GOTHER' })] }), /outside/);
  assert.throws(() => checkScope({ scope, statements: [stmt(150, { kind: 'withdraw' })] }), /outside/);
  assert.throws(() => checkScope({ scope, statements: [stmt(150), stmt(150)] }), /duplicate/);
  assert.throws(() => checkScope({ scope, statements: [stmt(150, { provenBy: 'zk_disclosure', amount: '5', bundle: null })] }), /must carry a bundle/);
  assert.throws(() => checkScope({ scope, statements: [stmt(150, { amount: null })] }), /must carry an amount/);
});

test('mandatory limitations include the gate banner and the completeness caveat', () => {
  assert.ok(MANDATORY_LIMITATIONS.includes(GZK_BANNER_LINE));
  assert.ok(MANDATORY_LIMITATIONS.some((l) => /Completeness is not proven/.test(l)));
});
