// SPDX-License-Identifier: Apache-2.0
// DisclosurePackage: self-contained, verifiable statement for an accountant or auditor.
// Protocol basis: OZ docs/selective-disclosure (D-recipient, D-sender), v0.8.0.
// SPEC.md section 11 is normative.
import type { EventId, Hex, LedgerRange } from './events.ts';

/** Which disclosure circuit produced a proof. Both are off-chain, ZK-mode proofs verified by the
 * recipient (the on-chain verifier gap does not affect them). VK identity is pinned per package. */
export type DisclosureCircuit = 'disclose_recipient' | 'disclose_sender';

export interface JsonPoint { x: Hex; y: Hex }

/** Request the recipient (accountant/auditor) creates with THEIR key. The holder never sees r_R. */
export interface DisclosureRequest {
  schema: 'cvw-disclosure-request/1';
  banner: string;
  /** Recipient public key P_R = r_R * H (Grumpkin). */
  pR: JsonPoint;
  /** Fresh per-request nonce (field element, hex). */
  nu: Hex;
  createdAt: string;
  label: string;
}

/** Scope selected by the holder. Everything outside it is excluded from the package. */
export interface DisclosureScope {
  period: { fromLedger: number; toLedger: number; fromTime: string; toTime: string };
  /** Account addresses (G.../C...) the holder agrees to name; null = any counterparty. */
  counterparties: string[] | null;
  /** Event names included (subset of transfer, spender_transfer, deposit, withdraw, clawback). */
  kinds: string[];
  /** Whether to include a balance statement (needs D-balance circuit: not available yet, CV-030). */
  includeBalance: boolean;
}

/** One statement. `provenBy` says how the recipient can check it. */
export interface DisclosureStatement {
  id: EventId;
  kind: string;
  counterparty: string | null;
  direction: 'in' | 'out';
  /** Decimal whole units. For `provenBy: 'zk_disclosure'` this is NOT included in the package
   * (the recipient opens it from the sealed ciphertext); `null` then. */
  amount: string | null;
  provenBy: 'chain_public' | 'zk_disclosure';
  /** Present iff provenBy === 'zk_disclosure'. */
  bundle: DisclosureBundle | null;
  /** Human-readable line for the accountant; carries no secret. */
  text: string;
}

/** Proof bundle as in OZ's protocol (and brozorec SDK `DisclosureBundle`): the event payload and
 * public inputs are NOT included; the verifier rebuilds them from chain state. */
export interface DisclosureBundle {
  circuitId: DisclosureCircuit;
  refE: EventId;
  proofHex: Hex;
  rDisc: JsonPoint;
  vTildeDisc: Hex;
  /** SHA-256 of the verification key the proof was made against (VK pinning). */
  vkSha256: Hex;
}

export interface DisclosurePackage {
  schema: 'cvw-disclosure-package/1';
  banner: string;
  network: 'testnet';
  contractId: string;
  generatedAt: string;
  toolVersion: string;
  /** Public account address of the holder (no key material). */
  holder: string;
  /** Asset the amounts are denominated in (whole units with `decimals`). */
  asset: { symbol: string; decimals: number; underlying: string | null };
  /** Echo of the request this package answers (public key + nonce only). Null for a package that
   * carries only chain_public statements: public facts need no recipient binding. */
  request: DisclosureRequest | null;
  scope: DisclosureScope;
  /** Ledger range actually covered by the holder's EventLog when building (honest completeness). */
  coverage: { range: LedgerRange; complete: boolean };
  statements: DisclosureStatement[];
  /** Totals the holder asserts; only chain_public rows are checkable without opening bundles. */
  claims: { publicIn: string; publicOut: string; zkStatements: number; unknownAmountEvents: number };
  /** Explicit list of things this package does NOT prove (completeness, other accounts, balance...). */
  limitations: string[];
  /** SHA-256 of canonicalJson(package without `integrity`). */
  integrity: { sha256: Hex; canonicalisation: 'cvw-canonical-json/1' };
}
