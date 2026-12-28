// SPDX-License-Identifier: Apache-2.0
// Copied from pq-kit, src/oz.ts at commit 76bb8ef (https://github.com/iamsenpaimarie/pq-kit, Apache-2.0),
// source sha256 a349afebf4388e842cd57c13eadae88549792c28a0c1b705dda85e2a1bd75dc6.
// Left out: delegated signers, and adding signers or rules to an account. Nothing else is changed. DEMO-ONLY: unaudited.
//
// Encodings for OpenZeppelin stellar-accounts smart accounts (SPEC §2):
// Signer, AuthPayload, the digest each OZ version asks external signers to
// sign, and signing a Soroban authorization entry whose credentials are the
// smart account. DEMO-ONLY: unaudited, testnet only.
import { Address, Keypair, authorizeEntry, hash, inspectAuthEntry, xdr } from '@stellar/stellar-sdk';
import { keyDataFor, sigDataFor, type MlDsaSigner } from './mldsa.ts';

/**
 * What an OZ external signer signs.
 * - `oz-0.8`: sha256(XDR(AuthDigestPreimage { account, signature_payload, context_rule_ids })), stellar-accounts 0.8.x.
 * - `oz-0.7`: sha256(signature_payload || XDR(Vec<u32> context_rule_ids)), stellar-accounts 0.7.2 and 0.7.3.
 * - `raw`: the host signature_payload itself, for accounts that pass it through unchanged.
 */
export type DigestMode = 'oz-0.8' | 'oz-0.7' | 'raw';

export interface AuthContext {
  account: string;
  signaturePayload: Uint8Array;
  contextRuleIds: number[];
}

function field(k: string, v: xdr.ScVal): xdr.ScMapEntry {
  return new xdr.ScMapEntry({ key: xdr.ScVal.scvSymbol(k), val: v });
}

export function u32VecScVal(ids: number[]): xdr.ScVal {
  return xdr.ScVal.scvVec(ids.map((i) => xdr.ScVal.scvU32(i)));
}

/** `AuthDigestPreimage` as a contracttype struct: an ScMap with symbol keys in sorted order. */
export function authDigestPreimageScVal(c: AuthContext): xdr.ScVal {
  if (c.signaturePayload.length !== 32) throw new Error('signature_payload must be 32 bytes');
  return xdr.ScVal.scvMap([
    field('account', Address.fromString(c.account).toScVal()),
    field('context_rule_ids', u32VecScVal(c.contextRuleIds)),
    field('signature_payload', xdr.ScVal.scvBytes(Buffer.from(c.signaturePayload))),
  ]);
}

export function ozDigest(mode: DigestMode, c: AuthContext): Uint8Array {
  switch (mode) {
    case 'oz-0.8':
      return hash(authDigestPreimageScVal(c).toXdr());
    case 'oz-0.7':
      return hash(Buffer.concat([c.signaturePayload, u32VecScVal(c.contextRuleIds).toXdr()]));
    case 'raw':
      return new Uint8Array(c.signaturePayload);
  }
}

/** An OZ `Signer::External(verifier, key_data)` plus a way to produce its sig_data over a digest. */
export interface ExternalSigner {
  verifier: string;
  keyData: Uint8Array;
  sign(digest: Uint8Array): Promise<Uint8Array>;
}

export async function mlDsaExternal(verifier: string, signer: MlDsaSigner): Promise<ExternalSigner> {
  const pk = await signer.publicKey();
  return {
    verifier,
    keyData: keyDataFor(pk),
    sign: async (digest) => sigDataFor(pk, await signer.sign(digest)),
  };
}

/** The classical signer for the OZ ed25519 verifier: key_data = 32-byte key, sig_data = 64-byte signature. */
export function ed25519External(verifier: string, kp: Keypair): ExternalSigner {
  return {
    verifier,
    keyData: new Uint8Array(kp.rawPublicKey()),
    sign: async (digest) => new Uint8Array(kp.sign(Buffer.from(digest))),
  };
}

export function externalSignerScVal(verifier: string, keyData: Uint8Array): xdr.ScVal {
  return xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('External'), Address.fromString(verifier).toScVal(), xdr.ScVal.scvBytes(Buffer.from(keyData))]);
}

function cmpBytes(a: Uint8Array, b: Uint8Array): number {
  const n = Math.min(a.length, b.length);
  for (let i = 0; i < n; i++) {
    const d = (a[i] as number) - (b[i] as number);
    if (d !== 0) return d < 0 ? -1 : 1;
  }
  return a.length === b.length ? 0 : a.length < b.length ? -1 : 1;
}

/**
 * Host ordering of ScVal for the value kinds that appear in OZ signer keys
 * (Vec, Symbol, Address, Bytes, U32). Map keys must be sorted and unique or
 * the host rejects the map. Different kinds compare by ScValType.
 */
export function compareScVal(a: xdr.ScVal, b: xdr.ScVal): number {
  const ta = a.toXdrObject().type;
  const tb = b.toXdrObject().type;
  if (ta !== tb) return ta < tb ? -1 : 1;
  if (a.type === 'scvU32' && b.type === 'scvU32') return Math.sign(a.u32 - b.u32);
  if (a.type === 'scvSymbol' && b.type === 'scvSymbol') return cmpBytes(a.sym.bytes, b.sym.bytes);
  if (a.type === 'scvBytes' && b.type === 'scvBytes') return cmpBytes(a.bytes.value, b.bytes.value);
  if (a.type === 'scvAddress' && b.type === 'scvAddress') return cmpBytes(a.address.toXdr(), b.address.toXdr());
  if (a.type === 'scvVec' && b.type === 'scvVec') {
    const va = a.vec ?? [];
    const vb = b.vec ?? [];
    for (let i = 0; i < Math.min(va.length, vb.length); i++) {
      const c = compareScVal(va[i] as xdr.ScVal, vb[i] as xdr.ScVal);
      if (c !== 0) return c;
    }
    return Math.sign(va.length - vb.length);
  }
  throw new Error(`compareScVal: unsupported ScVal kind ${a.type}`);
}

/** `AuthPayload { signers: Map<Signer, Bytes>, context_rule_ids: Vec<u32> }`. */
export function authPayloadScVal(signers: Array<{ signer: xdr.ScVal; sigData: Uint8Array }>, contextRuleIds: number[]): xdr.ScVal {
  const entries = signers
    .map((s) => new xdr.ScMapEntry({ key: s.signer, val: xdr.ScVal.scvBytes(Buffer.from(s.sigData)) }))
    .sort((x, y) => compareScVal(x.key, y.key));
  for (let i = 1; i < entries.length; i++) {
    if (compareScVal((entries[i - 1] as xdr.ScMapEntry).key, (entries[i] as xdr.ScMapEntry).key) === 0) throw new Error('duplicate signer in AuthPayload');
  }
  return xdr.ScVal.scvMap([field('context_rule_ids', u32VecScVal(contextRuleIds)), field('signers', xdr.ScVal.scvMap(entries))]);
}

export interface SignEntryOptions {
  signers: ExternalSigner[];
  contextRuleIds: number[];
  validUntilLedger: number;
  networkPassphrase: string;
  digestMode?: DigestMode;
}

/** The smart account an address-credential entry is for (any of the CAP-71 credential kinds). */
export function entryAccount(entry: xdr.SorobanAuthorizationEntry): string {
  const info = inspectAuthEntry(entry);
  if (info.address === null) throw new Error(`entry has ${info.credentialType} credentials, not an address`);
  return info.address;
}

/**
 * Signs one authorization entry whose credentials are an OZ smart account.
 * The SDK builds the host signature_payload for the entry's credential kind
 * (legacy address, or CAP-71 ADDRESS_V2 / WITH_DELEGATES); this function
 * turns it into the OZ digest, collects every signer's sig_data and returns a
 * new entry carrying the `AuthPayload`. One context rule id per auth context.
 */
export async function signSmartAccountEntry(entry: xdr.SorobanAuthorizationEntry, o: SignEntryOptions): Promise<xdr.SorobanAuthorizationEntry> {
  const account = entryAccount(entry);
  if (!account.startsWith('C')) throw new Error(`entry credentials are ${account}, not a contract account`);
  return authorizeEntry(
    entry,
    async (_preimage, payload) => {
      const digest = ozDigest(o.digestMode ?? 'oz-0.8', { account, signaturePayload: payload, contextRuleIds: o.contextRuleIds });
      const sigs = [];
      for (const s of o.signers) sigs.push({ signer: externalSignerScVal(s.verifier, s.keyData), sigData: await s.sign(digest) });
      return { signatureScVal: authPayloadScVal(sigs, o.contextRuleIds) };
    },
    o.validUntilLedger,
    o.networkPassphrase,
  );
}
