// SPDX-License-Identifier: Apache-2.0
// Checks made before the testnet runner signs anything. DEMO-ONLY. Pure functions, no network.
import { Address, xdr } from '@stellar/stellar-sdk';

/** The one contract call that a signature may authorise. `sub`: the calls allowed below it. */
export interface ExpectedCall {
  contract: string;
  fn: string;
  args: xdr.ScVal[];
  sub?: ExpectedCall[];
}

function checkInvocation(inv: xdr.SorobanAuthorizedInvocation, want: ExpectedCall): void {
  const f = inv.function;
  if (f.type !== 'sorobanAuthorizedFunctionTypeContractFn') throw new Error(`refusing to sign: ${f.type} instead of a contract call`);
  const call = f.contractFn;
  const contract = Address.fromScAddress(call.contractAddress).toString();
  if (contract !== want.contract) throw new Error(`refusing to sign: call to contract ${contract}, expected ${want.contract}`);
  const fn = call.functionName.toString();
  if (fn !== want.fn) throw new Error(`refusing to sign: call to ${fn}, expected ${want.fn}`);
  const same = call.args.length === want.args.length && call.args.every((a, i) => a.toXDR('hex') === want.args[i]!.toXDR('hex'));
  if (!same) throw new Error(`refusing to sign: ${fn} has other arguments than the approved ones`);
  const sub = want.sub ?? [];
  if (inv.subInvocations.length !== sub.length) throw new Error(`refusing to sign: ${fn} has ${inv.subInvocations.length} sub-calls, expected ${sub.length}`);
  inv.subInvocations.forEach((s, i) => checkInvocation(s, sub[i]!));
}

/** Throws unless the entry authorises exactly `want`: contract, function, arguments, sub-calls. */
export function checkAuthEntry(entry: xdr.SorobanAuthorizationEntry, want: ExpectedCall): void {
  checkInvocation(entry.rootInvocation, want);
}

/** The issuer signs `[context_hash]` for the contract function that asks for it (SPEC.md 7). */
export const issuerCall = (contract: string, fn: string, contextHash: string): ExpectedCall => ({
  contract,
  fn,
  args: [xdr.ScVal.scvBytes(Buffer.from(contextHash, 'hex'))],
});

/** The issuer's decision on a public unwrap: throws unless the shadow balance covers it. */
export function approveUnwrap(shadowBalance: bigint, amount: bigint): void {
  if (amount <= 0n || shadowBalance < amount) throw new Error(`issuer refused the unwrap: ${amount} asked, ${shadowBalance} held (stroops); nothing was signed`);
}
