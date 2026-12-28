// SPDX-License-Identifier: Apache-2.0
// Approvals that the issuer's smart account must refuse (CSK-009). DEMO-ONLY. Each is made for the
// same authorisation entry as the right approval, so only the signature differs.
import { Address, Keypair, xdr } from '@stellar/stellar-sdk';
import type { ExpectedCall } from '../auth-check.ts';
import { signIssuerEntry } from './issuer.ts';
import { ALGS, SoftwareMlDsaSigner, keyDataFor, verifyLocal } from './mldsa.ts';
import { ed25519External, mlDsaExternal, type ExternalSigner } from './oz.ts';

/** pq-kit's copy of OpenZeppelin's ed25519 verifier on testnet. The account is never told about it. */
const ED25519_VERIFIER = 'CDTH43G4GYVGE3PQVY35QNFOT2N6UROIGD5YOGHO22OK3EQRITBMH6H6';

export interface BadApproval {
  label: string;
  entry: xdr.SorobanAuthorizationEntry;
  /** The error inside the account that must cause the refusal: a code, then its name. */
  cause: string;
  /** Set when the signature is a valid approval of another payment: that payment's context hash. */
  signedFor?: string;
}

const ALG = 'ML-DSA-65';
const PK_LEN = ALGS[ALG].publicKeyLen;

/** True when `sigData` holds the key that `keyData` commits to, and its valid signature of `digest`. */
export function isValidApproval(keyData: Uint8Array, digest: Uint8Array, sigData: Uint8Array): boolean {
  const publicKey = sigData.subarray(0, PK_LEN);
  if (sigData.length !== PK_LEN + ALGS[ALG].signatureLen || !Buffer.from(keyDataFor(publicKey)).equals(keyData)) return false;
  return verifyLocal(ALG, publicKey, digest, sigData.subarray(PK_LEN));
}

/** The context hash in a call that asks for the issuer's approval. */
function contextHash(call: ExpectedCall): string {
  const [arg] = call.args;
  if (call.args.length !== 1 || arg?.type !== 'scvBytes') throw new Error('not a call for the issuer');
  return Buffer.from(arg.bytes.value).toString('hex');
}

/**
 * `want` is the call that `entry` asks for; `other` is the approved call of another payment. Throws
 * unless the issuer's signature for `other` is valid there and not here: the chain reports the same
 * error for any signature that does not verify, so this is what tells the two cases apart.
 */
export async function badApprovals(
  entry: xdr.SorobanAuthorizationEntry,
  want: ExpectedCall,
  other: ExpectedCall,
  issuer: ExternalSigner,
  o: { account: string; validUntilLedger: number; networkPassphrase: string },
): Promise<BadApproval[]> {
  const sign = (by: ExternalSigner['sign'], as: ExternalSigner = issuer) => signIssuerEntry(entry, want, { ...as, sign: by }, o);

  // A valid signature by a fresh ML-DSA key, presented as the issuer's.
  const otherKey = await mlDsaExternal(issuer.verifier, SoftwareMlDsaSigner.random(ALG));

  const flipBit = async (digest: Uint8Array) => {
    const sigData = Uint8Array.from(await issuer.sign(digest));
    sigData[PK_LEN + 17]! ^= 0x01; // after the public key, so inside the signature
    return sigData;
  };

  // The issuer's own approval of the other payment, with the same nonce and expiry.
  const root = new xdr.SorobanAuthorizedInvocation({
    function: xdr.SorobanAuthorizedFunction.sorobanAuthorizedFunctionTypeContractFn(
      new xdr.InvokeContractArgs({ contractAddress: new Address(other.contract).toScAddress(), functionName: other.fn, args: other.args }),
    ),
    subInvocations: [],
  });
  let otherDigest = new Uint8Array();
  let otherApproval = new Uint8Array();
  const keep = async (digest: Uint8Array) => {
    otherDigest = Uint8Array.from(digest);
    return (otherApproval = Uint8Array.from(await issuer.sign(digest)));
  };
  await signIssuerEntry(new xdr.SorobanAuthorizationEntry({ credentials: entry.credentials, rootInvocation: root }), other, { ...issuer, sign: keep }, o);

  if (!isValidApproval(issuer.keyData, otherDigest, otherApproval)) throw new Error("the issuer's signature for the other payment is not valid; nothing was sent");
  const moveApproval = async (digest: Uint8Array) => {
    if (isValidApproval(issuer.keyData, digest, otherApproval)) throw new Error("the other payment's signature is valid for this payment too; nothing was sent");
    return otherApproval;
  };

  const ed25519 = ed25519External(ED25519_VERIFIER, Keypair.random());
  return [
    { label: 'REJECT: approved with another ML-DSA key', entry: await sign(otherKey.sign), cause: 'Error(Contract, #3003) ExternalVerificationFailed' },
    { label: "REJECT: one bit of the issuer's ML-DSA signature flipped", entry: await sign(flipBit), cause: 'Error(Crypto, InvalidInput) ML-DSA signature does not verify' },
    { label: "REJECT: issuer's ML-DSA signature taken from another payment", entry: await sign(moveApproval), cause: 'Error(Crypto, InvalidInput) ML-DSA signature does not verify', signedFor: contextHash(other) },
    { label: 'REJECT: approved with an ed25519 key', entry: await sign(ed25519.sign, ed25519), cause: 'Error(Contract, #3002) UnvalidatedContext: the rule does not list this signer' },
  ];
}
