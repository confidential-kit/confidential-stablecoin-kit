// SPDX-License-Identifier: Apache-2.0
// EventLog: the first stage of the pipeline  EventLog -> BalanceTimeline -> BooksExport / DisclosurePackage.
// Shapes mirror OZ stellar-contracts v0.8.0 (commit ddc327eb92d63709436da3a8455f641c2d5476c5),
// packages/confidential/src/lib.rs and src/compliance/mod.rs. SPEC.md section 4.1 is normative.

/** Lowercase hex, no 0x prefix. */
export type Hex = string;
/** Base-unit integer as a decimal string in JSON, bigint in memory. */
export type Stroops = bigint;

/** Where a record came from. */
export type SourceKind = 'rpc' | 'lake' | 'indexer' | 'file';

/** Unique id of an event per OZ indexer.md: (ledger_seq, tx_hash, event_index). */
export interface EventId {
  ledger: number;
  txHash: Hex;
  eventIndex: number;
}

/** Total replay order key: (ledger, txApplicationOrder, eventIndex). `txApplicationOrder` can be
 * null only for sources that do not supply it; same-ledger ordering is then NOT guaranteed and
 * the timeline marks affected entries (E_INCOMPLETE_HISTORY / warning W_ORDER). */
export interface EventOrderKey extends EventId {
  txApplicationOrder: number | null;
}

/** Event as emitted on chain, verbatim, before decoding. */
export interface RawChainEvent extends EventOrderKey {
  contractId: string;
  /** ISO-8601 UTC close time of the ledger. */
  ledgerCloseTime: string;
  /** Base64 XDR of each topic ScVal. topics[0] is the event-name Symbol. */
  topicsXdr: string[];
  /** Base64 XDR of the data ScVal. */
  dataXdr: string;
  source: SourceKind;
}

/** Names of the events the viewer understands (topic[0] Symbol). */
export const EVENT_NAMES = [
  'register',
  'deposit',
  'merge',
  'withdraw',
  'transfer',
  'spender_transfer',
  'set_spender',
  'revoke_spender',
  'clawback',
] as const;
export type EventName = (typeof EVENT_NAMES)[number];

/** Configuration / compliance events archived for forensics but not used for balances. */
export const CONFIG_EVENT_NAMES = [
  'underlying_asset_set',
  'verifier_set',
  'auditor_set',
  'address_as_field_set',
  'frozen',
  'unfrozen',
  'compliance_config_changed',
] as const;
export type ConfigEventName = (typeof CONFIG_EVENT_NAMES)[number];

/** A 32-byte or 64-byte value kept as hex. Points are flat 64-byte `x||y`. */
export interface Ciphertexts {
  rE: Hex; // R_e, 64 bytes
  vTilde?: Hex; // 32 bytes (transfer, spender_transfer)
  sigma?: Hex; // 32 bytes (withdraw, transfer, set_spender)
  sigmaANew?: Hex; // 32 bytes (spender_transfer, replaces sigma)
  bTilde?: Hex; // 32 bytes (withdraw, transfer, set_spender): checkpoint balance ciphertext
  auditor: Record<string, Hex>; // *_aud_* fields, archived but never needed by the holder
}

interface Base {
  id: EventId;
  order: EventOrderKey;
  contractId: string;
  ledgerCloseTime: string;
}

export interface RegisterEvent extends Base { name: 'register'; account: string; auditorId: number }
export interface DepositEvent extends Base { name: 'deposit'; from: string; to: string; amount: Stroops }
export interface MergeEvent extends Base { name: 'merge'; account: string }
export interface WithdrawEvent extends Base { name: 'withdraw'; from: string; to: string; amount: Stroops; c: Ciphertexts }
export interface TransferEvent extends Base { name: 'transfer'; from: string; to: string; c: Ciphertexts }
export interface SpenderTransferEvent extends Base { name: 'spender_transfer'; spender: string; from: string; to: string; c: Ciphertexts }
export interface SetSpenderEvent extends Base { name: 'set_spender'; account: string; spender: string; liveUntilLedger: number; c: Ciphertexts }
export interface RevokeSpenderEvent extends Base { name: 'revoke_spender'; account: string; spender: string; aTilde: Hex; allowanceSalt: Hex }
export interface ClawbackEvent extends Base { name: 'clawback'; account: string; amount: Stroops; destination: string | null }

export type ConfidentialEvent =
  | RegisterEvent
  | DepositEvent
  | MergeEvent
  | WithdrawEvent
  | TransferEvent
  | SpenderTransferEvent
  | SetSpenderEvent
  | RevokeSpenderEvent
  | ClawbackEvent;

/** Inclusive ledger interval. */
export interface LedgerRange { from: number; to: number }

/** What a fetch covered and what it could not. `complete` is true only if every ledger in
 * `requested` was served by a source that vouched for gap-free history (indexer C3) or by RPC
 * inside its retention window. */
export interface Coverage {
  requested: LedgerRange;
  served: LedgerRange[];
  gaps: LedgerRange[];
  complete: boolean;
  rpcOldestLedger: number | null;
  indexerIngestedThrough: number | null;
  /** Ledger where RPC takes over from the archive (indexer.md "seam"), if a hybrid read was made. */
  seam: number | null;
}

export interface EventLog {
  schema: 'cvw-event-log/1';
  banner: string;
  network: 'testnet';
  contractId: string;
  /** Holder account (G... or C...) the log was attributed to; null for a whole-contract log. */
  account: string | null;
  sources: { kind: SourceKind; url: string | null; fetchedAt: string }[];
  coverage: Coverage;
  /** Sorted by the total order. Duplicates (same EventId) removed. */
  events: RawChainEvent[];
}
