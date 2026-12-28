// SPDX-License-Identifier: Apache-2.0
// CryptoBackend: the ONLY place Grumpkin / Poseidon2 / ECDH / commitment arithmetic may live.
// The viewer contains no hand-written cryptography (gate G-CRYPTO). Implementations delegate to
// an upstream library behind this interface (decision D1: brozorec/stellar-confidential-token-sdk,
// pinned by commit; see PROVENANCE.md). Every implementation MUST pass the OZ primitive vectors
// (CV-005) before the viewer will use it (E_BACKEND_NONCONFORMANT).
import type { Hex } from '../model/events.ts';
import type { ViewKey } from '../keys/viewkey.ts';

/** A Pedersen opening. IN MEMORY ONLY: never serialise, log, export or put in a package. */
export interface Opening {
  v: bigint;
  r: bigint;
}

export interface BackendInfo {
  id: string; // e.g. "brozorec/stellar-confidential-token-sdk"
  version: string; // package version or commit
  commit: string | null;
  licence: string;
  /** Always false at v0.8.0 time: upstream says "not audited". Surfaces as warning W_UNAUDITED_BACKEND. */
  audited: false;
}

/** For a Transfer pass `sigma`; for a SpenderTransfer pass `sigmaANew` as `sigma` (the derivation is the same). */
export interface TransferCiphertext { rE: Hex; vTilde: Hex; sigma: Hex }
export interface CheckpointCiphertext { bTilde: Hex; sigma: Hex }
/** RevokeSpender event fields: the escrowed allowance opening is recoverable with the delegation key. */
export interface RevokeCiphertext { spender: string; aTilde: Hex; allowanceSalt: Hex }

export interface CryptoBackend {
  info(): BackendInfo;

  /** Recipient side: opening of the transfer commitment delta carried by an incoming Transfer or
   * SpenderTransfer event (wallet-state.md "Incoming transfer"). Returns null if the amount does
   * not pass the [0, 2^127) range check (decrypt_failed). */
  openIncoming(vk: ViewKey, ct: TransferCiphertext): Opening | null;

  /** Owner side: spendable opening as of a checkpoint (wallet-state.md Recovery steps 2-4). */
  openCheckpoint(vk: ViewKey, ct: CheckpointCiphertext): Opening | null;

  /** Allowance opening folded back into the spendable opening by RevokeSpender (wallet-state.md
   * "Revoke spender"); derives the delegation key from the viewing key and the spender. */
  openRevoked(vk: ViewKey, ct: RevokeCiphertext): Opening | null;

  /* Public deposits add (a, 0) to the receiving opening; that is plain bigint math in the replay layer. */

  /** Commitment C = v*G + r*H on Grumpkin as 64-byte hex (x||y). */
  commit(opening: Opening): Hex;

  /** wallet-state.md step 7: does `commitment` equal Com(opening)? */
  matches(commitment: Hex, opening: Opening): boolean;

  /** Scalar-field order r of Grumpkin / BN254 Fr, for reduction checks. */
  readonly fieldOrder: bigint;
}
