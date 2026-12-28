// SPDX-License-Identifier: Apache-2.0
// The issuer as an OpenZeppelin smart account whose only signer is an ML-DSA-65 key. DEMO-ONLY,
// TESTNET-ONLY, unaudited. Pure functions, no network. The signature is made by
// @noble/post-quantum (./mldsa.ts); nothing here is cryptography.
import { xdr } from '@stellar/stellar-sdk';
import { checkAuthEntry, type ExpectedCall } from '../auth-check.ts';
import { entryAccount, externalSignerScVal, signSmartAccountEntry, type ExternalSigner } from './oz.ts';

/** What pq-kit put on testnet: the account's Wasm, and the ML-DSA verifier contract with its Wasm. */
export const PQ_TESTNET = {
  accountWasmSha256: 'f83ced647f1556c75cee820ea6afdc644f828d4323b1d2e32a282dbf2a8e8072',
  verifierWasmSha256: '03086a6668d83331ea0d14e0ef172a21f846bfa9d95dfc8f380533c7a218d525',
  verifier: 'CC3EHXEGAV3SVMZPG7MXQPCF7LFIFSCXD5NOSYZXUYJCPAFAZLZZOXZ2',
};

/** The default rule, which the constructor creates. */
export const ISSUER_RULE = 0;

/**
 * Credentials that name one address and nothing more. Testnet's RPC returns the V2 kind today
 * (CAP-71), and returned the older one before. An entry with delegates is refused.
 */
const KINDS: string[] = ['sorobanCredentialsAddress', 'sorobanCredentialsAddressV2'];

/**
 * Sign the issuer's entry for `want` and nothing else: throws before the key is used unless the
 * entry is for `account` and asks for exactly that contract, function and hash, with no sub-calls.
 */
export async function signIssuerEntry(
  entry: xdr.SorobanAuthorizationEntry,
  want: ExpectedCall,
  signer: ExternalSigner,
  o: { account: string; validUntilLedger: number; networkPassphrase: string },
): Promise<xdr.SorobanAuthorizationEntry> {
  if (!KINDS.includes(entry.credentials.type)) throw new Error(`refusing to sign: ${entry.credentials.type} instead of the issuer's own address credentials`);
  const account = entryAccount(entry);
  if (account !== o.account) throw new Error(`refusing to sign: the entry is for ${account}, not for the issuer ${o.account}`);
  checkAuthEntry(entry, want);
  return signSmartAccountEntry(entry, { signers: [signer], contextRuleIds: [ISSUER_RULE], validUntilLedger: o.validUntilLedger, networkPassphrase: o.networkPassphrase });
}

/** Constructor arguments of the account: the rule's name, its one signer, no policies. */
export function issuerAccountArgs(signer: { verifier: string; keyData: Uint8Array }): xdr.ScVal[] {
  return [xdr.ScVal.scvString('issuer'), xdr.ScVal.scvVec([externalSignerScVal(signer.verifier, signer.keyData)]), xdr.ScVal.scvMap([])];
}

/**
 * Throws unless `rule`, the native value of `get_context_rule(0)`, is the default rule, never
 * expires, has no policies, and its only signer is `expected`.
 */
export function checkIssuerRule(rule: unknown, expected: { verifier: string; keyData: Uint8Array }): void {
  const no = (why: string): never => {
    throw new Error(`the issuer's account is not as expected: ${why}`);
  };
  if (typeof rule !== 'object' || rule === null) return no('it returned no rule');
  const r = rule as Record<string, unknown>;
  const list = (v: unknown, what: string): unknown[] => (Array.isArray(v) ? v : no(`its rule has no list of ${what}`));
  const type = list(r.context_type, 'context types');
  if (type.length !== 1 || type[0] !== 'Default') no('rule 0 is not the default rule');
  if (r.valid_until !== null) no('its rule can expire');
  if (list(r.policies, 'policies').length !== 0) no('its rule has a policy');
  const signers = list(r.signers, 'signers');
  if (signers.length !== 1) no(`its rule has ${signers.length} signers, not one`);
  const signer = list(signers[0], 'signer parts');
  const [kind, verifier, key] = signer;
  if (signer.length !== 3 || kind !== 'External') no('its signer is not an external key');
  if (verifier !== expected.verifier) no('its signer uses another verifier');
  if (!(key instanceof Uint8Array) || !Buffer.from(key).equals(Buffer.from(expected.keyData))) no('its signer is another key');
}
