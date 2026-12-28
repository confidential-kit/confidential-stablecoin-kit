// SPDX-License-Identifier: Apache-2.0
// The runner signs only the call it approved. No network. DEMO-ONLY.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Address, Keypair, StrKey, nativeToScVal, xdr } from '@stellar/stellar-sdk';
import { approveUnwrap, checkAuthEntry, issuerCall, type ExpectedCall } from '../auth-check.ts';

const contractId = (fill: number) => StrKey.encodeContract(Buffer.alloc(32, fill));
const WRAPPER = contractId(1);
const TOKEN = contractId(2);
const HASH = 'ab'.repeat(32);
const alice = Keypair.random().publicKey();
const addr = (a: string) => new Address(a).toScVal();
const i128 = (n: bigint) => nativeToScVal(n, { type: 'i128' });

function invocation(c: ExpectedCall): xdr.SorobanAuthorizedInvocation {
  return new xdr.SorobanAuthorizedInvocation({
    function: xdr.SorobanAuthorizedFunction.sorobanAuthorizedFunctionTypeContractFn(
      new xdr.InvokeContractArgs({ contractAddress: new Address(c.contract).toScAddress(), functionName: c.fn, args: c.args }),
    ),
    subInvocations: (c.sub ?? []).map(invocation),
  });
}
/** Encoded and decoded again, as an entry that comes from the RPC. */
const entry = (c: ExpectedCall) =>
  xdr.SorobanAuthorizationEntry.fromXDR(
    new xdr.SorobanAuthorizationEntry({ credentials: xdr.SorobanCredentials.sorobanCredentialsSourceAccount(), rootInvocation: invocation(c) }).toXDR('base64'),
    'base64',
  );

const approved = issuerCall(WRAPPER, 'confidential_transfer', HASH);
const transfer = (over: Partial<ExpectedCall> = {}): ExpectedCall => ({ contract: TOKEN, fn: 'transfer', args: [addr(alice), addr(WRAPPER), i128(10n)], ...over });
const wrap: ExpectedCall = { contract: WRAPPER, fn: 'wrap', args: [addr(alice), addr(alice), i128(10n)], sub: [transfer()] };

test('issuer: the approved call is accepted', () => {
  checkAuthEntry(entry(approved), approved);
});

test('issuer: another contract, function, hash, argument or sub-call is refused', () => {
  const refused: [ExpectedCall, RegExp][] = [
    [{ ...approved, contract: TOKEN }, /call to contract/],
    [{ ...approved, fn: 'unwrap' }, /call to unwrap/],
    [issuerCall(WRAPPER, 'confidential_transfer', 'cd'.repeat(32)), /other arguments/],
    [{ ...approved, args: [] }, /other arguments/],
    [{ ...approved, args: [...approved.args, ...approved.args] }, /other arguments/],
    [{ ...approved, sub: [transfer()] }, /1 sub-calls, expected 0/],
  ];
  for (const [got, why] of refused) assert.throws(() => checkAuthEntry(entry(got), approved), why);
});

test('holder: wrap may move exactly the wrapped tokens and nothing else', () => {
  checkAuthEntry(entry(wrap), wrap);
  const refused: [ExpectedCall[], RegExp][] = [
    [[], /0 sub-calls, expected 1/],
    [[transfer(), transfer()], /2 sub-calls, expected 1/],
    [[transfer({ contract: WRAPPER })], /call to contract/],
    [[transfer({ fn: 'approve' })], /call to approve/],
    [[transfer({ args: [addr(alice), addr(WRAPPER), i128(11n)] })], /other arguments/],
    [[transfer({ args: [addr(alice), addr(TOKEN), i128(10n)] })], /other arguments/],
    [[transfer({ sub: [transfer()] })], /1 sub-calls, expected 0/],
  ];
  for (const [sub, why] of refused) assert.throws(() => checkAuthEntry(entry({ ...wrap, sub }), wrap), why);
});

test('a contract creation is refused', () => {
  const create = new xdr.SorobanAuthorizationEntry({
    credentials: xdr.SorobanCredentials.sorobanCredentialsSourceAccount(),
    rootInvocation: new xdr.SorobanAuthorizedInvocation({
      function: xdr.SorobanAuthorizedFunction.sorobanAuthorizedFunctionTypeCreateContractHostFn(
        new xdr.CreateContractArgs({
          contractIdPreimage: xdr.ContractIdPreimage.contractIdPreimageFromAddress(
            new xdr.ContractIdPreimageFromAddress({ address: new Address(alice).toScAddress(), salt: Buffer.alloc(32) }),
          ),
          executable: xdr.ContractExecutable.contractExecutableWasm(Buffer.alloc(32)),
        }),
      ),
      subInvocations: [],
    }),
  });
  assert.throws(() => checkAuthEntry(create, approved), /instead of a contract call/);
});

test('issuer: an unwrap above the shadow balance throws', () => {
  approveUnwrap(100n, 100n);
  assert.throws(() => approveUnwrap(99n, 100n), /issuer refused the unwrap/);
  assert.throws(() => approveUnwrap(99n, 0n), /issuer refused the unwrap/);
});
