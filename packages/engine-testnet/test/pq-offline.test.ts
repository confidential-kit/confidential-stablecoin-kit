// SPDX-License-Identifier: Apache-2.0
// CSK-009, after the security review: credential kinds, the wrong approvals, and what is read from
// testnet about pq-kit's contracts, with a stand-in for the RPC. No network. DEMO-ONLY.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Address, Contract, Keypair, Networks, StrKey, hash, inspectAuthEntry, xdr } from '@stellar/stellar-sdk';
import { issuerCall, type ExpectedCall } from '../auth-check.ts';
import { checkPqContracts, wrapperIssuer } from '../pq/chain.ts';
import { PQ_TESTNET, signIssuerEntry } from '../pq/issuer.ts';
import { ALGS, SoftwareMlDsaSigner } from '../pq/mldsa.ts';
import { mlDsaExternal, ozDigest } from '../pq/oz.ts';
import { badApprovals, isValidApproval } from '../pq/refusals.ts';

const contractId = (fill: number) => StrKey.encodeContract(Buffer.alloc(32, fill));
const WRAPPER = contractId(1);
const ACCOUNT = contractId(4);
const OTHER_HASH = 'cd'.repeat(32);
const want = issuerCall(WRAPPER, 'confidential_transfer', 'ab'.repeat(32));
const other = issuerCall(WRAPPER, 'confidential_transfer', OTHER_HASH);
const options = { account: ACCOUNT, validUntilLedger: 1000, networkPassphrase: Networks.TESTNET };
const issuer = await mlDsaExternal(PQ_TESTNET.verifier, SoftwareMlDsaSigner.random('ML-DSA-65'));

const address = () => new xdr.SorobanAddressCredentials({ address: new Address(ACCOUNT).toScAddress(), nonce: 42n, signatureExpirationLedger: 0, signature: xdr.ScVal.scvVoid() });
const KIND = {
  v1: () => xdr.SorobanCredentials.sorobanCredentialsAddress(address()),
  v2: () => xdr.SorobanCredentials.sorobanCredentialsAddressV2(address()),
  delegates: () => xdr.SorobanCredentials.sorobanCredentialsAddressWithDelegates(new xdr.SorobanAddressCredentialsWithDelegates({ addressCredentials: address(), delegates: [] })),
  source: () => xdr.SorobanCredentials.sorobanCredentialsSourceAccount(),
};
const entry = (credentials: xdr.SorobanCredentials, call: ExpectedCall = want) =>
  new xdr.SorobanAuthorizationEntry({
    credentials,
    rootInvocation: new xdr.SorobanAuthorizedInvocation({
      function: xdr.SorobanAuthorizedFunction.sorobanAuthorizedFunctionTypeContractFn(new xdr.InvokeContractArgs({ contractAddress: new Address(call.contract).toScAddress(), functionName: call.fn, args: call.args })),
      subInvocations: [],
    }),
  });

// ---- credential kinds

for (const kind of ['v1', 'v2'] as const) {
  test(`the issuer signs plain address credentials (${kind})`, async () => {
    const signed = await signIssuerEntry(entry(KIND[kind]()), want, issuer, options);
    assert.equal(signed.credentials.type, KIND[kind]().type);
    assert.equal(inspectAuthEntry(signed).address, ACCOUNT);
  });
}

for (const kind of ['delegates', 'source'] as const) {
  test(`the issuer refuses other credentials before the key is used (${kind})`, async () => {
    let used = 0;
    const spy = { ...issuer, sign: async (d: Uint8Array) => (used++, issuer.sign(d)) };
    await assert.rejects(signIssuerEntry(entry(KIND[kind]()), want, spy, options), /refusing to sign/);
    assert.equal(used, 0);
  });
}

// ---- the wrong approvals

/** The one signer of a signed entry, its data, and the digest that the account would check. */
async function approvalIn(e: xdr.SorobanAuthorizationEntry): Promise<{ keyData: Buffer; sigData: Buffer; digest: Uint8Array }> {
  if (e.credentials.type !== 'sorobanCredentialsAddressV2') throw new Error(e.credentials.type);
  const map = (v: xdr.ScVal | undefined) => (v?.type === 'scvMap' && v.map ? v.map : assert.fail('not a map'));
  const bytes = (v: xdr.ScVal | undefined) => (v?.type === 'scvBytes' ? Buffer.from(v.bytes.value) : assert.fail('not bytes'));
  const signers = map(map(e.credentials.addressV2.signature).find((m) => m.key.type === 'scvSymbol' && m.key.sym.toString() === 'signers')?.val);
  assert.equal(signers.length, 1);
  const signer = signers[0]!.key;
  // Signing the entry again with a recorder gives the digest for its call, nonce and expiry.
  let digest = new Uint8Array();
  await signIssuerEntry(e, want, { ...issuer, sign: async (d) => (digest = Uint8Array.from(d)) }, options);
  return { keyData: bytes(signer.type === 'scvVec' ? signer.vec?.[2] : undefined), sigData: bytes(signers[0]!.val), digest };
}

test('each wrong approval asks for the same call, and is wrong in the way its label says', async () => {
  const unsigned = entry(KIND.v2());
  const right = await approvalIn(await signIssuerEntry(unsigned, want, issuer, options));
  assert.equal(isValidApproval(issuer.keyData, right.digest, right.sigData), true);

  const bad = await badApprovals(unsigned, want, other, issuer, options);
  assert.equal(bad.length, 4);
  for (const b of bad) {
    assert.equal(b.entry.rootInvocation.toXDR('hex'), unsigned.rootInvocation.toXDR('hex'), b.label);
    assert.match(b.cause, /^Error\(\w+, [^)]+\) \S/);
  }
  const [anotherKey, flipped, moved, ed25519] = await Promise.all(bad.map((b) => approvalIn(b.entry)));
  const pkLen = ALGS['ML-DSA-65'].publicKeyLen;

  assert.deepEqual(anotherKey!.keyData, Buffer.from(issuer.keyData), 'presented as the issuer');
  assert.equal(isValidApproval(issuer.keyData, right.digest, anotherKey!.sigData), false);

  assert.equal(isValidApproval(issuer.keyData, right.digest, flipped!.sigData), false);
  flipped!.sigData[pkLen + 17]! ^= 1;
  assert.equal(isValidApproval(issuer.keyData, right.digest, flipped!.sigData), true, 'valid again with the bit flipped back');

  assert.deepEqual(moved!.sigData.subarray(0, pkLen), right.sigData.subarray(0, pkLen), "the issuer's key");
  assert.equal(isValidApproval(issuer.keyData, right.digest, moved!.sigData), false);
  let otherDigest = new Uint8Array();
  await signIssuerEntry(entry(KIND.v2(), other), other, { ...issuer, sign: async (d) => (otherDigest = Uint8Array.from(d)) }, options);
  assert.equal(isValidApproval(issuer.keyData, otherDigest, moved!.sigData), true, 'valid for the other payment');

  assert.equal(ed25519!.keyData.length, 32);
  const ed = Keypair.fromPublicKey(StrKey.encodeEd25519PublicKey(ed25519!.keyData));
  assert.equal(ed.verify(Buffer.from(ed25519!.digest), ed25519!.sigData), true, 'a valid ed25519 signature');

  assert.deepEqual(bad.map((b) => b.signedFor), [undefined, undefined, OTHER_HASH, undefined]);
});

test('no wrong approval is made if the other signature is invalid, or valid for this payment too', async () => {
  const broken = { ...issuer, sign: async (d: Uint8Array) => Uint8Array.from(await issuer.sign(d)).fill(0, 5000) };
  await assert.rejects(badApprovals(entry(KIND.v2()), want, other, broken, options), /not valid; nothing was sent/);
  await assert.rejects(badApprovals(entry(KIND.v2()), want, want, issuer, options), /valid for this payment too/);
});

test('isValidApproval refuses another key and another length', async () => {
  const digest = ozDigest('oz-0.8', { account: ACCOUNT, signaturePayload: hash(Buffer.from('x')), contextRuleIds: [0] });
  const sigData = await issuer.sign(digest);
  assert.equal(isValidApproval(issuer.keyData, digest, sigData), true);
  assert.equal(isValidApproval(Buffer.alloc(33, 0x65), digest, sigData), false);
  assert.equal(isValidApproval(issuer.keyData, digest, sigData.subarray(1)), false);
});

// ---- reads, with a stand-in for the RPC

const NOW = 5_000_000;
type Entry = { key: xdr.LedgerKey; val: xdr.LedgerEntryData; liveUntilLedgerSeq?: number };
const rpcWith = (entries: Entry[]) => ({ getLedgerEntries: async () => ({ entries, latestLedger: NOW }) }) as unknown as Parameters<typeof checkPqContracts>[0];

const wasm = (sha256: string) => xdr.ContractExecutable.contractExecutableWasm(Buffer.from(sha256, 'hex'));
function instance(contract: string, sha256: string, storage: xdr.ScMapEntry[] = []): Entry {
  const val = xdr.LedgerEntryData.contractData(
    new xdr.ContractDataEntry({
      ext: xdr.ExtensionPoint.v0(),
      contract: new Address(contract).toScAddress(),
      key: xdr.ScVal.scvLedgerKeyContractInstance(),
      durability: xdr.ContractDataDurability.fromName('persistent'),
      val: xdr.ScVal.scvContractInstance(new xdr.ScContractInstance({ executable: wasm(sha256), storage })),
    }),
  );
  return { key: new Contract(contract).getFootprint(), val, liveUntilLedgerSeq: NOW + 100_000 };
}
const code = (sha256: string): Entry => ({
  key: xdr.LedgerKey.contractCode(new xdr.LedgerKeyContractCode({ hash: Buffer.from(sha256, 'hex') })),
  val: instance(WRAPPER, sha256).val, // only its lifetime is read
  liveUntilLedgerSeq: NOW + 100_000,
});
const onTestnet = () => [code(PQ_TESTNET.accountWasmSha256), code(PQ_TESTNET.verifierWasmSha256), instance(PQ_TESTNET.verifier, PQ_TESTNET.verifierWasmSha256)];

test("the run goes on when pq-kit's code and verifier are live and as expected", async () => {
  await checkPqContracts(rpcWith(onTestnet()));
  await checkPqContracts(rpcWith(onTestnet().reverse()));
});

test('the run stops before funding when something is missing, about to expire, or another Wasm', async () => {
  const names = [/smart account's code/, /verifier's code/, /verifier contract/];
  for (const [i, name] of names.entries()) {
    await assert.rejects(checkPqContracts(rpcWith(onTestnet().filter((_, j) => j !== i))), (e: Error) => name.test(e.message) && /archived or missing.*Nothing was funded/.test(e.message));
    const expiring = onTestnet();
    expiring[i]!.liveUntilLedgerSeq = NOW + 999;
    await assert.rejects(checkPqContracts(rpcWith(expiring)), (e: Error) => name.test(e.message) && /not live/.test(e.message));
  }
  const [a, v] = onTestnet();
  await assert.rejects(checkPqContracts(rpcWith([a!, v!, instance(PQ_TESTNET.verifier, 'ee'.repeat(32))])), /runs e{64}, expected 03086a66/);
});

test("the wrapper's issuer is read from its Config", async () => {
  const sym = (s: string) => xdr.ScVal.scvSymbol(s);
  const item = (key: string, val: xdr.ScVal) => new xdr.ScMapEntry({ key: xdr.ScVal.scvVec([sym(key)]), val });
  const config = xdr.ScVal.scvMap([new xdr.ScMapEntry({ key: sym('admin'), val: new Address(contractId(9)).toScVal() }), new xdr.ScMapEntry({ key: sym('issuer'), val: new Address(ACCOUNT).toScVal() })]);
  const sha = 'aa'.repeat(32);
  assert.equal(await wrapperIssuer(rpcWith([instance(WRAPPER, sha, [item('Paused', xdr.ScVal.scvBool(false)), item('Config', config)])]), WRAPPER), ACCOUNT);
  await assert.rejects(wrapperIssuer(rpcWith([instance(WRAPPER, sha)]), WRAPPER), /no Config/);
  await assert.rejects(wrapperIssuer(rpcWith([]), WRAPPER), /no contract/);
});
