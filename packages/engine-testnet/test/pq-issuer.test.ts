// SPDX-License-Identifier: Apache-2.0
// CSK-009: the issuer's smart account and its ML-DSA approvals. No network. DEMO-ONLY.
// The modules under test are imported inside each test, so that each test fails by itself.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { Address, Networks, StrKey, scValToNative, xdr } from '@stellar/stellar-sdk';
import { issuerCall, type ExpectedCall } from '../auth-check.ts';

const issuerModule = () => import('../pq/issuer.ts');
const mldsaModule = () => import('../pq/mldsa.ts');
const ozModule = () => import('../pq/oz.ts');

const contractId = (fill: number) => StrKey.encodeContract(Buffer.alloc(32, fill));
const WRAPPER = contractId(1);
const TOKEN = contractId(2);
const VERIFIER = contractId(3);
const ACCOUNT = contractId(4);
const HASH = 'ab'.repeat(32);
const OTHER_HASH = 'cd'.repeat(32);
const NONCE = 42n;
const EXPIRES = 1000;
const PK_LEN = 1952; // ML-DSA-65, FIPS 204 table 2
const SIG_LEN = 3309;

const sha256 = (...parts: Uint8Array[]) => {
  const h = createHash('sha256');
  for (const p of parts) h.update(p);
  return h.digest();
};
const field = (name: string, val: xdr.ScVal) => new xdr.ScMapEntry({ key: xdr.ScVal.scvSymbol(name), val });
const address = (a: string) => Address.fromString(a).toScVal();
const bytes = (b: Uint8Array) => xdr.ScVal.scvBytes(Buffer.from(b));
const u32s = (ns: number[]) => xdr.ScVal.scvVec(ns.map((n) => xdr.ScVal.scvU32(n)));
const external = (verifier: string, keyData: Uint8Array) => xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('External'), address(verifier), bytes(keyData)]);

// ---- What the chain checks, built here from the OpenZeppelin 0.8 source and not with pq/oz.ts. ----

/** `AuthDigestPreimage::digest`: sha256 of the XDR of { account, context_rule_ids, signature_payload }. */
const digestByHand = (account: string, payload: Uint8Array, rules: number[]) =>
  sha256(xdr.ScVal.scvMap([field('account', address(account)), field('context_rule_ids', u32s(rules)), field('signature_payload', bytes(payload))]).toXDR());

/** The host's signature payload for an entry with (version 1) address credentials. */
const hostPayload = (call: ExpectedCall, passphrase: string = Networks.TESTNET) =>
  sha256(
    xdr.HashIdPreimage.envelopeTypeSorobanAuthorization(
      new xdr.HashIdPreimageSorobanAuthorization({ networkId: sha256(Buffer.from(passphrase)), nonce: NONCE, signatureExpirationLedger: EXPIRES, invocation: invocation(call) }),
    ).toXDR(),
  );
const digestOf = (call: ExpectedCall, passphrase?: string) => digestByHand(ACCOUNT, hostPayload(call, passphrase), [0]);

function invocation(c: ExpectedCall): xdr.SorobanAuthorizedInvocation {
  return new xdr.SorobanAuthorizedInvocation({
    function: xdr.SorobanAuthorizedFunction.sorobanAuthorizedFunctionTypeContractFn(
      new xdr.InvokeContractArgs({ contractAddress: new Address(c.contract).toScAddress(), functionName: c.fn, args: c.args }),
    ),
    subInvocations: (c.sub ?? []).map(invocation),
  });
}
/** Encoded and decoded again, as an entry that comes from the RPC. */
const decoded = (credentials: xdr.SorobanCredentials, c: ExpectedCall) =>
  xdr.SorobanAuthorizationEntry.fromXDR(new xdr.SorobanAuthorizationEntry({ credentials, rootInvocation: invocation(c) }).toXDR('base64'), 'base64');
const entry = (c: ExpectedCall, account = ACCOUNT) =>
  decoded(
    xdr.SorobanCredentials.sorobanCredentialsAddress(
      new xdr.SorobanAddressCredentials({ address: Address.fromString(account).toScAddress(), nonce: NONCE, signatureExpirationLedger: 0, signature: xdr.ScVal.scvVoid() }),
    ),
    c,
  );

const approved = issuerCall(WRAPPER, 'confidential_transfer', HASH);
const options = { account: ACCOUNT, validUntilLedger: EXPIRES, networkPassphrase: Networks.TESTNET };

/** A throwaway ML-DSA-65 key whose `sign` records every digest it is given. */
async function spySigner() {
  const { SoftwareMlDsaSigner } = await mldsaModule();
  const { mlDsaExternal } = await ozModule();
  const key = SoftwareMlDsaSigner.random('ML-DSA-65');
  const real = await mlDsaExternal(VERIFIER, key);
  const calls: Buffer[] = [];
  const signer = {
    verifier: real.verifier,
    keyData: real.keyData,
    sign: async (digest: Uint8Array) => {
      calls.push(Buffer.from(digest));
      return real.sign(digest);
    },
  };
  return { signer, calls, publicKey: await key.publicKey() };
}

function addressCredentials(e: xdr.SorobanAuthorizationEntry): xdr.SorobanAddressCredentials {
  assert.equal(e.credentials.type, 'sorobanCredentialsAddress');
  if (e.credentials.type !== 'sorobanCredentialsAddress') throw new Error('unreachable');
  return e.credentials.address;
}

/** The one signature in a signed entry, split into the public key and the ML-DSA signature. */
function signatureIn(e: xdr.SorobanAuthorizationEntry): { sigData: Buffer; publicKey: Buffer; signature: Buffer } {
  const payload = addressCredentials(e).signature;
  assert.ok(payload.type === 'scvMap');
  const signers = (payload.map ?? []).find((m) => m.key.type === 'scvSymbol' && m.key.sym.toString() === 'signers')?.val;
  assert.ok(signers?.type === 'scvMap');
  assert.equal(signers.map?.length, 1, 'exactly one signer');
  const val = signers.map![0]!.val;
  assert.ok(val.type === 'scvBytes');
  const sigData = Buffer.from(val.bytes.value);
  assert.equal(sigData.length, PK_LEN + SIG_LEN);
  return { sigData, publicKey: sigData.subarray(0, PK_LEN), signature: sigData.subarray(PK_LEN) };
}

// ---- Vectors published by pq-kit (commit 76bb8ef), which its Rust tests check against OpenZeppelin 0.8.0. ----

/** fixtures/vectors/oz-auth.json, scenario `ml-dsa-65-only`. */
const OZ_VECTOR = {
  account: 'CBRGV5HS2YTG3IYS2GC5EISFXPME7U27TTBZRWFYWK7IFC6U4LPDW2KS',
  signaturePayload: '80a8fe4d69b9c2e584a955a70f0ee5108e8fd34586b96dcffe2aa87ce115ae4e',
  contextRuleIds: [0],
  digest: 'afb54b70df7f909e1c74cb6a61a1505ad8ebc92901e03d63b7f903664533843e',
  verifier: 'CCEQFLBAUTP27KD4DOBWC6NWM4GGSW7NNX65BT2VJRFHZV5TBCUJILKZ',
  ruleSignersXdr:
    'AAAAEAAAAAEAAAABAAAAEAAAAAEAAAADAAAADwAAAAhFeHRlcm5hbAAAABIAAAABiQKsIKTfr6h8G4NhebZnDGlb7W390M9VTEp817MIqJQAAAANAAAAIWV/LjpQ/fcnQyg8Fk1FZX1AX3PE3gAh2uMoyprS63ZvygAAAA==',
};
/** fixtures/vectors/noble-mldsa.json, `ML-DSA-65` index 0. The seed is public: sha256 of a label. */
const KEY_VECTOR = {
  seedLabel: 'pq-kit/vector-seed/ML-DSA-65/0',
  message: '9942054182be9b91876db7a628ad4c9868cefc0ec0d088390db02c3f747104dd',
  keyData: '657f2e3a50fdf72743283c164d45657d405f73c4de0021dae328ca9ad2eb766fca',
  signatureSha256: 'b6ddede261133239ca3097a9b7c789b8fff81e3cffc877c01298b103c3158244',
};

test('the digest built in this file matches the published OpenZeppelin 0.8 vector', () => {
  assert.equal(digestByHand(OZ_VECTOR.account, Buffer.from(OZ_VECTOR.signaturePayload, 'hex'), OZ_VECTOR.contextRuleIds).toString('hex'), OZ_VECTOR.digest);
});

// ---- pq/mldsa.ts and pq/oz.ts ----

test('ozDigest gives the published OpenZeppelin 0.8 digest, bound to account, payload and rule', async () => {
  const { ozDigest } = await ozModule();
  const c = { account: OZ_VECTOR.account, signaturePayload: Buffer.from(OZ_VECTOR.signaturePayload, 'hex'), contextRuleIds: OZ_VECTOR.contextRuleIds };
  const digest = (over: Partial<typeof c> = {}) => Buffer.from(ozDigest('oz-0.8', { ...c, ...over })).toString('hex');
  assert.equal(digest(), OZ_VECTOR.digest);
  assert.notEqual(digest({ account: ACCOUNT }), OZ_VECTOR.digest);
  assert.notEqual(digest({ signaturePayload: Buffer.alloc(32) }), OZ_VECTOR.digest);
  assert.notEqual(digest({ contextRuleIds: [1] }), OZ_VECTOR.digest);
});

test('keyDataFor is the ML-DSA-65 tag and the hash of the public key, 33 bytes', async () => {
  const { ALGS, SoftwareMlDsaSigner, keyDataFor } = await mldsaModule();
  assert.deepEqual({ ...ALGS['ML-DSA-65'] }, { alg: 'ML-DSA-65', tag: 0x65, publicKeyLen: PK_LEN, signatureLen: SIG_LEN });
  const publicKey = await SoftwareMlDsaSigner.random('ML-DSA-65').publicKey();
  assert.equal(publicKey.length, PK_LEN);
  const keyData = keyDataFor(publicKey);
  assert.equal(keyData.length, 33);
  assert.equal(keyData[0], 0x65);
  assert.deepEqual(Buffer.from(keyData.subarray(1)), sha256(publicKey));
  assert.throws(() => keyDataFor(new Uint8Array(32)), 'an ed25519 public key has no ML-DSA key data');
});

test('the published ML-DSA-65 key and signature are reproduced', async () => {
  const { SoftwareMlDsaSigner, keyDataFor, sigDataFor, verifyLocal } = await mldsaModule();
  const { externalSignerScVal } = await ozModule();
  const key = new SoftwareMlDsaSigner('ML-DSA-65', sha256(Buffer.from(KEY_VECTOR.seedLabel)), { deterministic: true });
  const publicKey = await key.publicKey();
  const keyData = keyDataFor(publicKey);
  assert.equal(Buffer.from(keyData).toString('hex'), KEY_VECTOR.keyData);
  const message = Buffer.from(KEY_VECTOR.message, 'hex');
  const signature = await key.sign(message);
  assert.equal(sha256(signature).toString('hex'), KEY_VECTOR.signatureSha256);
  assert.equal(verifyLocal('ML-DSA-65', publicKey, message, signature), true);
  assert.deepEqual(Buffer.from(sigDataFor(publicKey, signature)), Buffer.concat([publicKey, signature]));
  assert.throws(() => sigDataFor(publicKey, signature.subarray(1)));
  assert.equal(xdr.ScVal.scvVec([externalSignerScVal(OZ_VECTOR.verifier, keyData)]).toXDR('base64'), OZ_VECTOR.ruleSignersXdr);
});

test('the copied files name their source', () => {
  for (const name of ['mldsa.ts', 'oz.ts']) {
    const head = readFileSync(new URL(`../pq/${name}`, import.meta.url), 'utf8').split('\n').slice(0, 20).join('\n');
    assert.match(head, /SPDX-License-Identifier: Apache-2\.0/, name);
    assert.match(head, /pq-kit/, name);
    assert.match(head, /76bb8ef/, name);
  }
});

// ---- signIssuerEntry ----

test('issuer: the approved call is signed for rule 0 with one ML-DSA signature that verifies', async () => {
  const { signIssuerEntry } = await issuerModule();
  const { verifyLocal } = await mldsaModule();
  const { signer, calls, publicKey } = await spySigner();
  const signed = await signIssuerEntry(entry(approved), approved, signer, options);

  const digest = digestOf(approved);
  assert.deepEqual(calls, [digest], 'signs the OpenZeppelin 0.8 digest, once');
  const got = signatureIn(signed);
  assert.deepEqual(got.publicKey, Buffer.from(publicKey));
  assert.equal(verifyLocal('ML-DSA-65', publicKey, digest, got.signature), true);
  assert.equal(verifyLocal('ML-DSA-65', publicKey, digestOf(approved, Networks.PUBLIC), got.signature), false, 'bound to testnet');

  const credentials = addressCredentials(signed);
  const payload = xdr.ScVal.scvMap([
    field('context_rule_ids', u32s([0])),
    field('signers', xdr.ScVal.scvMap([new xdr.ScMapEntry({ key: external(VERIFIER, signer.keyData), val: bytes(got.sigData) })])),
  ]);
  assert.equal(credentials.signature.toXDR('hex'), payload.toXDR('hex'), 'AuthPayload: rule 0 only, one signer');
  assert.equal(Address.fromScAddress(credentials.address).toString(), ACCOUNT);
  assert.equal(credentials.nonce, NONCE);
  assert.equal(credentials.signatureExpirationLedger, EXPIRES);
  assert.equal(signed.rootInvocation.toXDR('hex'), invocation(approved).toXDR('hex'));
});

test('issuer: signing does not change the entry it was given', async () => {
  const { signIssuerEntry } = await issuerModule();
  const { signer } = await spySigner();
  const e = entry(approved);
  const before = e.toXDR('hex');
  const signed = await signIssuerEntry(e, approved, signer, options);
  assert.equal(e.toXDR('hex'), before);
  assert.notEqual(signed.toXDR('hex'), before);
});

const transfer: ExpectedCall = { contract: TOKEN, fn: 'transfer', args: [address(ACCOUNT), address(WRAPPER)] };
const refusals: [string, () => xdr.SorobanAuthorizationEntry][] = [
  ['another contract', () => entry({ ...approved, contract: TOKEN })],
  ['another function', () => entry({ ...approved, fn: 'unwrap' })],
  ['another hash', () => entry(issuerCall(WRAPPER, 'confidential_transfer', OTHER_HASH))],
  ['no argument', () => entry({ ...approved, args: [] })],
  ['an extra argument', () => entry({ ...approved, args: [...approved.args, ...approved.args] })],
  ['an extra sub-call', () => entry({ ...approved, sub: [transfer] })],
  ['another account', () => entry(approved, contractId(5))],
  ['the source account instead of the issuer', () => decoded(xdr.SorobanCredentials.sorobanCredentialsSourceAccount(), approved)],
];
for (const [name, altered] of refusals) {
  test(`issuer: ${name} is refused before the key is used`, async () => {
    const { signIssuerEntry } = await issuerModule();
    const { signer, calls } = await spySigner();
    const e = altered();
    const before = e.toXDR('hex');
    await assert.rejects(async () => signIssuerEntry(e, approved, signer, options), /refusing to sign/);
    assert.equal(calls.length, 0, 'the signer was not called');
    assert.equal(e.toXDR('hex'), before);
    // The same signer does sign the approved entry, so the refusal is about the entry.
    await signIssuerEntry(entry(approved), approved, signer, options);
    assert.equal(calls.length, 1);
  });
}

// ---- Signatures that must not count as the issuer's approval ----

test("another key's signature does not verify for the issuer's key", async () => {
  const { signIssuerEntry } = await issuerModule();
  const { verifyLocal } = await mldsaModule();
  const issuer = await spySigner();
  const other = await spySigner();
  const digest = digestOf(approved);
  const { signature } = signatureIn(await signIssuerEntry(entry(approved), approved, other.signer, options));
  assert.equal(verifyLocal('ML-DSA-65', other.publicKey, digest, signature), true);
  assert.equal(verifyLocal('ML-DSA-65', issuer.publicKey, digest, signature), false);
  assert.notDeepEqual(other.signer.keyData, issuer.signer.keyData);
});

test('a signature with one bit flipped does not verify', async () => {
  const { signIssuerEntry } = await issuerModule();
  const { verifyLocal } = await mldsaModule();
  const { signer, publicKey } = await spySigner();
  const digest = digestOf(approved);
  const { signature } = signatureIn(await signIssuerEntry(entry(approved), approved, signer, options));
  assert.equal(verifyLocal('ML-DSA-65', publicKey, digest, signature), true);
  for (const at of [0, 47, 48, 1700, SIG_LEN - 1]) {
    const flipped = Buffer.from(signature);
    flipped[at]! ^= 1;
    assert.equal(verifyLocal('ML-DSA-65', publicKey, digest, flipped), false, `byte ${at}`);
  }
});

test('the approval of one payment does not verify for another', async () => {
  const { signIssuerEntry } = await issuerModule();
  const { verifyLocal } = await mldsaModule();
  const { signer, publicKey } = await spySigner();
  const other = issuerCall(WRAPPER, 'confidential_transfer', OTHER_HASH);
  const first = signatureIn(await signIssuerEntry(entry(approved), approved, signer, options)).signature;
  const second = signatureIn(await signIssuerEntry(entry(other), other, signer, options)).signature;
  const verifies = (call: ExpectedCall, signature: Uint8Array) => verifyLocal('ML-DSA-65', publicKey, digestOf(call), signature);
  assert.deepEqual([verifies(approved, first), verifies(other, second)], [true, true]);
  assert.deepEqual([verifies(other, first), verifies(approved, second)], [false, false]);
});

// ---- The account: constructor arguments and the rule read back ----

test('issuerAccountArgs: a name, the one ML-DSA signer, no policies', async () => {
  const { issuerAccountArgs } = await issuerModule();
  const keyData = Buffer.from(KEY_VECTOR.keyData, 'hex');
  const args = issuerAccountArgs({ verifier: VERIFIER, keyData });
  assert.equal(args.length, 3);
  const name = args[0]!;
  assert.equal(name.type, 'scvString');
  const text = String(scValToNative(name));
  assert.ok(text.length > 0 && Buffer.byteLength(text) <= 20, 'OpenZeppelin allows names of at most 20 bytes');
  assert.equal(args[1]!.toXDR('hex'), xdr.ScVal.scvVec([external(VERIFIER, keyData)]).toXDR('hex'));
  assert.equal(args[2]!.toXDR('hex'), xdr.ScVal.scvMap([]).toXDR('hex'));
});

const KEY = Buffer.from(KEY_VECTOR.keyData, 'hex');
const expected = { verifier: VERIFIER, keyData: new Uint8Array(KEY) };
const defaultType = xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('Default')]);

/** `ContextRule` of stellar-accounts 0.8.0 as the contract returns it, then as the SDK decodes it. */
function rule(o: { type?: xdr.ScVal; signers?: xdr.ScVal[]; policies?: string[]; validUntil?: number } = {}): Record<string, unknown> {
  const signers = o.signers ?? [external(VERIFIER, KEY)];
  const policies = o.policies ?? [];
  const value = xdr.ScVal.scvMap([
    field('context_type', o.type ?? defaultType),
    field('id', xdr.ScVal.scvU32(0)),
    field('name', xdr.ScVal.scvString('issuer')),
    field('policies', xdr.ScVal.scvVec(policies.map(address))),
    field('policy_ids', u32s(policies.map((_, i) => i))),
    field('signer_ids', u32s(signers.map((_, i) => i))),
    field('signers', xdr.ScVal.scvVec(signers)),
    field('valid_until', o.validUntil === undefined ? xdr.ScVal.scvVoid() : xdr.ScVal.scvU32(o.validUntil)),
  ]);
  return scValToNative(xdr.ScVal.fromXDR(value.toXDR('base64'), 'base64')) as Record<string, unknown>;
}

test('checkIssuerRule accepts the default rule with only the issuer key', async () => {
  const { checkIssuerRule } = await issuerModule();
  checkIssuerRule(rule(), expected);
});

const otherKey = Buffer.concat([Buffer.from([0x65]), Buffer.alloc(32, 7)]);
const delegated = xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('Delegated'), address(ACCOUNT)]);
const without = (name: string) => {
  const r = rule();
  delete r[name];
  return r;
};
const badRules: [string, () => unknown][] = [
  ['a second ML-DSA signer', () => rule({ signers: [external(VERIFIER, KEY), external(VERIFIER, otherKey)] })],
  ['a second signer listed first', () => rule({ signers: [external(VERIFIER, otherKey), external(VERIFIER, KEY)] })],
  ['an extra ed25519 signer', () => rule({ signers: [external(VERIFIER, KEY), external(contractId(6), Buffer.alloc(32, 7))] })],
  ['an extra Delegated signer', () => rule({ signers: [external(VERIFIER, KEY), delegated] })],
  ['only a Delegated signer', () => rule({ signers: [delegated] })],
  ['no signer', () => rule({ signers: [] })],
  ['another verifier', () => rule({ signers: [external(contractId(6), KEY)] })],
  ['another key', () => rule({ signers: [external(VERIFIER, otherKey)] })],
  ['the same hash under another ML-DSA tag', () => rule({ signers: [external(VERIFIER, Buffer.concat([Buffer.from([0x44]), KEY.subarray(1)]))] })],
  ['a shortened key', () => rule({ signers: [external(VERIFIER, KEY.subarray(0, 32))] })],
  ['a lengthened key', () => rule({ signers: [external(VERIFIER, Buffer.concat([KEY, Buffer.alloc(1)]))] })],
  ['a policy', () => rule({ policies: [contractId(7)] })],
  ['an expiry', () => rule({ validUntil: 9_000_000 })],
  ['an expiry at ledger 0', () => rule({ validUntil: 0 })],
  ['a rule for one contract', () => rule({ type: xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('CallContract'), address(WRAPPER)]) })],
  ['a rule for contract creation', () => rule({ type: xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('CreateContract'), bytes(Buffer.alloc(32))]) })],
  ['undefined', () => undefined],
  ['null', () => null],
  ['a string', () => 'Default'],
  ['an empty list', () => []],
  ['an empty object', () => ({})],
  ['no context_type field', () => without('context_type')],
  ['no signers field', () => without('signers')],
  ['no policies field', () => without('policies')],
  ['no valid_until field', () => without('valid_until')],
  ['signers that are not a list', () => ({ ...rule(), signers: 'External' })],
  ['a signer without key', () => ({ ...rule(), signers: [['External', VERIFIER]] })],
  ['a null signer', () => ({ ...rule(), signers: [null] })],
];
for (const [name, bad] of badRules) {
  test(`checkIssuerRule refuses ${name}`, async () => {
    const { checkIssuerRule } = await issuerModule();
    checkIssuerRule(rule(), expected);
    assert.throws(() => checkIssuerRule(bad(), expected), Error);
  });
}

test('PQ_TESTNET is what pq-kit put on testnet', async () => {
  const { PQ_TESTNET } = await issuerModule();
  assert.deepEqual({ ...PQ_TESTNET }, {
    accountWasmSha256: 'f83ced647f1556c75cee820ea6afdc644f828d4323b1d2e32a282dbf2a8e8072',
    verifierWasmSha256: '03086a6668d83331ea0d14e0ef172a21f846bfa9d95dfc8f380533c7a218d525',
    verifier: 'CC3EHXEGAV3SVMZPG7MXQPCF7LFIFSCXD5NOSYZXUYJCPAFAZLZZOXZ2',
  });
  assert.ok(StrKey.isValidContract(PQ_TESTNET.verifier));
});
