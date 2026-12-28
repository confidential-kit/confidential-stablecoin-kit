// SPDX-License-Identifier: Apache-2.0
// BalanceTimeline: the replay result. No blinding factors or keys are ever stored here.
import type { EventId, EventName, Hex, LedgerRange } from './events.ts';

/** Why an amount is not known. Every `unknown` renders as the literal text "unknown amount". */
export type UnknownReason =
  | 'no_viewing_key' // no key supplied for this run
  | 'not_decryptable_by_holder' // the holder is neither recipient nor sender channel for this field
  | 'missing_history' // events before the earliest served ledger are not available
  | 'decrypt_failed' // ciphertext did not decode to a plausible amount (range check)
  | 'opening_mismatch' // reconstructed opening failed the on-chain commitment check
  | 'order_ambiguous' // same-ledger ordering unknown (source gave no txApplicationOrder)
  | 'auditor_channel_only'; // only the auditor ciphertext carries the value

export type Amount =
  | { state: 'known'; value: bigint }
  | { state: 'unknown'; reason: UnknownReason };

export type Direction = 'in' | 'out' | 'internal' | 'none';

/** Result of comparing a reconstructed opening to the on-chain commitment (wallet-state.md step 7). */
export type Consistency = 'not_checked' | 'matches_chain' | 'mismatch' | 'not_applicable';

export interface TimelineEntry {
  id: EventId;
  ledgerCloseTime: string;
  kind: EventName;
  direction: Direction;
  counterparty: string | null;
  /** True when the amount is on chain in the clear (deposit, withdraw, clawback). */
  amountIsPublic: boolean;
  amount: Amount;
  spendableAfter: Amount;
  receivingAfter: Amount;
  consistency: Consistency;
  note: string;
}

export type WarningCode =
  | 'W_NO_KEY'
  | 'W_HISTORY_GAP'
  | 'W_ORDER'
  | 'W_MISMATCH'
  | 'W_UNSUPPORTED_EVENT'
  | 'W_SPENDER_ACTIVITY'
  | 'W_UNAUDITED_BACKEND';

export interface TimelineWarning { code: WarningCode; message: string; at?: EventId }

export interface OnChainCheck {
  ledger: number | null;
  spendableMatches: boolean | null;
  receivingMatches: boolean | null;
  /** Hex of the commitments read from `confidential_balance(account)`, for the audit trail. */
  spendableCommitment: Hex | null;
  receivingCommitment: Hex | null;
}

export interface BalanceTimeline {
  schema: 'cvw-balance-timeline/1';
  banner: string;
  network: 'testnet';
  contractId: string;
  account: string;
  decimals: number;
  symbol: string;
  window: LedgerRange | null;
  entries: TimelineEntry[];
  onChain: OnChainCheck;
  warnings: TimelineWarning[];
  /** SHA-256 of the canonical JSON of the input EventLog, so exports can be tied to their input. */
  eventLogDigest: Hex;
}
