// SPDX-License-Identifier: Apache-2.0
// Replay: EventLog -> BalanceTimeline (CV-010). SPEC.md section 8 is normative.
//
// Forward replay over the account's events (attributed by topics). Each balance (spendable,
// receiving) is tracked as a VALUE (known or unknown with a reason) plus, separately, its blinding
// factor when the holder's key lets us know it. Values can be known without the key when they
// follow from public data only (register starts at zero, public deposits, merges, public
// withdraw amounts); they turn unknown at the first confidential step the key would be needed for,
// and recover at the next anchor/checkpoint the key can open (OZ wallet-state.md "Recovery").
// Blinding factors and openings live in local variables only and never reach the output.
// Scalar addition modulo the field order is plain bigint arithmetic; every curve/hash operation
// goes through the CryptoBackend port (G-CRYPTO).
import { GZK_BANNER_LINE } from '../banner.ts';
import { ViewerError } from '../errors.ts';
import type { CryptoBackend, Opening } from '../crypto/port.ts';
import type { ViewKey } from '../keys/viewkey.ts';
import type { ConfidentialEvent } from '../model/events.ts';
import type { Amount, BalanceTimeline, Direction, TimelineEntry, TimelineWarning, UnknownReason } from '../model/timeline.ts';
import { eventsForAccount, orderAmbiguousLedgers } from './structure.ts';

export interface ReplayOptions {
  account: string;
  decimals: number;
  symbol: string;
  /** Required when `viewKey` is given. */
  backend: CryptoBackend | null;
  /** Without a key the replay still lists public events and marks every confidential amount unknown. */
  viewKey: ViewKey | null;
  /** Commitments read from `confidential_balance(account)`, if the caller fetched them (hex, 64 bytes). */
  onChain?: { ledger: number; spendable: string; receiving: string };
  /** Treat history before this ledger as unavailable (models a truncated archive / RPC window). */
  historyFrom?: number;
}

/** Already-decoded input, for callers (the web app) that ship decoded events instead of XDR. */
export interface DecodedInput {
  contractId: string;
  events: ConfidentialEvent[];
  /** Earliest ledger the source served (coverage); events before it are missing history. */
  servedFrom: number;
  complete: boolean;
  eventLogDigest: string;
}

interface Bal {
  value: Amount;
  /** Blinding factor if known (key present and every contribution opened). Never exported. */
  r: bigint | null;
}

const K = (value: bigint): Amount => ({ state: 'known', value });
const U = (reason: UnknownReason): Amount => ({ state: 'unknown', reason });
const zero = (): Bal => ({ value: K(0n), r: 0n });
const unknownBal = (reason: UnknownReason): Bal => ({ value: U(reason), r: null });

function addAmt(a: Amount, b: Amount): Amount {
  if (a.state === 'unknown') return a;
  if (b.state === 'unknown') return b;
  return K(a.value + b.value);
}
function subAmt(a: Amount, b: Amount): Amount {
  if (a.state === 'unknown') return a;
  if (b.state === 'unknown') return b;
  return K(a.value - b.value);
}

/** Replay over decoded events. Pure and deterministic; no network, no I/O. */
export function replayDecoded(input: DecodedInput, opts: ReplayOptions): BalanceTimeline {
  if (opts.viewKey && !opts.backend) throw new ViewerError('E_USAGE', 'a viewing key needs a conformant CryptoBackend');
  const A = opts.account;
  const key = opts.viewKey;
  const be = opts.viewKey ? opts.backend : null;
  const n = be?.fieldOrder ?? 0n;
  const addR = (a: bigint | null, b: bigint | null): bigint | null => (a === null || b === null || be === null ? null : (a + b) % n);
  const warnings: TimelineWarning[] = [];
  const noKey: UnknownReason = 'no_viewing_key';

  const historyFrom = Math.max(input.servedFrom, opts.historyFrom ?? -Infinity);
  const all = eventsForAccount(input.events, A);
  const mine = all.filter((e) => e.id.ledger >= historyFrom);
  const ambiguous = new Set(orderAmbiguousLedgers(mine.map((e) => e.order)));
  const hasRegister = mine.some((e) => e.name === 'register' && e.account === A);

  let spend: Bal = unknownBal('missing_history');
  let recv: Bal = unknownBal('missing_history');
  if (!hasRegister) {
    warnings.push({ code: 'W_HISTORY_GAP', message: `no register event for ${A} at or after ledger ${historyFrom}: balances start as "unknown amount" (missing history) and recover only at a merge/checkpoint the key can open` });
  }
  if (!key) warnings.push({ code: 'W_NO_KEY', message: 'no viewing key supplied: confidential amounts are "unknown amount"; public amounts (deposit, withdraw, clawback) are shown' });
  else warnings.push({ code: 'W_UNAUDITED_BACKEND', message: `crypto backend ${be!.info().id}@${be!.info().version} is unaudited` });

  const entries: TimelineEntry[] = [];
  const push = (e: ConfidentialEvent, direction: Direction, counterparty: string | null, amountIsPublic: boolean, amount: Amount, note: string): void => {
    entries.push({
      id: e.id,
      ledgerCloseTime: e.ledgerCloseTime,
      kind: e.name,
      direction,
      counterparty,
      amountIsPublic,
      amount,
      spendableAfter: spend.value,
      receivingAfter: recv.value,
      consistency: 'not_checked',
      note,
    });
  };

  /** Open an incoming transfer to A; updates recv; returns the entry amount. */
  const incoming = (ct: { rE: string; vTilde?: string; sigma?: string }): Amount => {
    if (!key || !be) {
      recv = unknownBal(noKey);
      return U(noKey);
    }
    const o: Opening | null = ct.vTilde && ct.sigma ? be.openIncoming(key, { rE: ct.rE, vTilde: ct.vTilde, sigma: ct.sigma }) : null;
    if (!o) {
      recv = unknownBal('opening_mismatch');
      return U('decrypt_failed');
    }
    recv = { value: addAmt(recv.value, K(o.v)), r: addR(recv.r, o.r) };
    return K(o.v);
  };

  /** Spendable checkpoint for A; returns (previous spendable value, new value). */
  const checkpoint = (ct: { bTilde?: string; sigma?: string }): { prev: Amount; next: Amount } => {
    const prev = spend.value;
    if (!key || !be) return { prev, next: U(noKey) };
    const o = ct.bTilde && ct.sigma ? be.openCheckpoint(key, { bTilde: ct.bTilde, sigma: ct.sigma }) : null;
    if (!o) {
      spend = unknownBal('decrypt_failed');
      return { prev, next: spend.value };
    }
    spend = { value: K(o.v), r: o.r };
    return { prev, next: spend.value };
  };

  for (const e of mine) {
    if (ambiguous.has(e.id.ledger)) warnings.push({ code: 'W_ORDER', message: `same-ledger order unknown in ledger ${e.id.ledger}`, at: e.id });
    switch (e.name) {
      case 'register':
        if (e.account === A) {
          spend = zero();
          recv = zero();
          push(e, 'none', null, true, K(0n), `account registered (auditor id ${e.auditorId})`);
        }
        break;
      case 'deposit': {
        if (e.to === A) {
          recv = { value: addAmt(recv.value, K(e.amount)), r: recv.r };
          push(e, e.from === A ? 'internal' : 'in', e.from === A ? null : e.from, true, K(e.amount), e.from === A ? 'wrap: underlying moved into own confidential balance (receiving)' : 'deposit by another address into this receiving balance');
        } else {
          push(e, 'out', e.to, true, K(e.amount), 'paid underlying into another account\'s confidential balance; own confidential balance unchanged');
        }
        break;
      }
      case 'merge': {
        if (e.account !== A) break;
        const moved = recv.value;
        spend = { value: addAmt(spend.value, recv.value), r: addR(spend.r, recv.r) };
        recv = zero();
        push(e, 'internal', null, false, moved, 'receiving balance merged into spendable');
        break;
      }
      case 'transfer': {
        if (e.from === A && e.to === A) {
          checkpoint(e.c);
          if (!key) spend = unknownBal(noKey);
          const amt = incoming(e.c);
          push(e, 'internal', null, false, amt, 'self-transfer');
        } else if (e.to === A) {
          const amt = incoming(e.c);
          push(e, 'in', e.from, false, amt, key ? 'incoming transfer opened with the viewing key' : 'incoming transfer: amount encrypted on chain');
        } else {
          const { prev, next } = checkpoint(e.c);
          const amt = key ? (prev.state === 'unknown' ? U(prev.reason) : subAmt(prev, next)) : U(noKey);
          if (!key) spend = unknownBal(noKey);
          push(e, 'out', e.to, false, amt, key ? 'outgoing transfer: spendable before minus after (checkpoint)' : 'outgoing transfer: amount encrypted on chain');
        }
        break;
      }
      case 'withdraw': {
        if (e.from !== A) {
          push(e, 'in', e.from, true, K(e.amount), 'received underlying from another account\'s confidential balance; own confidential balance unchanged');
          break;
        }
        const prev = spend.value;
        if (key && be) {
          const { next } = checkpoint(e.c);
          if (prev.state === 'known' && next.state === 'known' && prev.value - next.value !== e.amount) {
            warnings.push({ code: 'W_MISMATCH', message: `withdraw ${e.id.txHash.slice(0, 12)}: spendable fell by ${prev.value - next.value}, public amount is ${e.amount}`, at: e.id });
          }
        } else {
          // The new value follows from public data; the new blinding factor does not.
          spend = { value: subAmt(prev, K(e.amount)), r: null };
        }
        push(e, e.to === A ? 'internal' : 'out', e.to === A ? null : e.to, true, K(e.amount), e.to === A ? 'unwrap: confidential spendable back to own underlying' : 'withdraw to another address');
        break;
      }
      case 'set_spender': {
        if (e.account !== A) {
          push(e, 'none', e.account, false, U('not_decryptable_by_holder'), 'this account was named as a spender');
          break;
        }
        const { prev, next } = checkpoint(e.c);
        const amt = key ? (prev.state === 'unknown' ? U(prev.reason) : subAmt(prev, next)) : U(noKey);
        if (!key) spend = unknownBal(noKey);
        push(e, 'internal', e.spender, false, amt, `allowance escrowed for spender until ledger ${e.liveUntilLedger}`);
        break;
      }
      case 'revoke_spender': {
        if (e.account !== A) {
          push(e, 'none', e.account, false, U('not_decryptable_by_holder'), 'delegation to this account revoked');
          break;
        }
        let amt: Amount = U(noKey);
        if (key && be) {
          const o = be.openRevoked(key, { spender: e.spender, aTilde: e.aTilde, allowanceSalt: e.allowanceSalt });
          if (o) {
            spend = { value: addAmt(spend.value, K(o.v)), r: addR(spend.r, o.r) };
            amt = K(o.v);
          } else {
            spend = unknownBal('decrypt_failed');
            amt = U('decrypt_failed');
          }
        } else spend = unknownBal(noKey);
        push(e, 'internal', e.spender, false, amt, 'remaining allowance returned to spendable');
        break;
      }
      case 'spender_transfer': {
        if (e.to === A) {
          const amt = incoming({ rE: e.c.rE, vTilde: e.c.vTilde, sigma: e.c.sigmaANew });
          push(e, 'in', e.from, false, amt, `incoming transfer sent by spender ${e.spender}`);
        } else if (e.from === A) {
          warnings.push({ code: 'W_SPENDER_ACTIVITY', message: `spender ${e.spender} moved part of the allowance; only the spender can disclose the amount`, at: e.id });
          push(e, 'out', e.to, false, U('not_decryptable_by_holder'), 'spent from the allowance by the spender; spendable unchanged');
        } else {
          push(e, 'none', e.from, false, U('not_decryptable_by_holder'), 'this account acted as spender');
        }
        break;
      }
      case 'clawback': {
        if (e.account !== A) break;
        // C_spend' = C_spend + C_recv - amount*G: the blinding is spend.r + recv.r (amount*G carries none).
        spend = { value: subAmt(addAmt(spend.value, recv.value), K(e.amount)), r: addR(spend.r, recv.r) };
        recv = zero();
        push(e, 'out', e.destination, true, K(e.amount), 'compliance clawback (public amount)');
        break;
      }
    }
  }

  const onChain: BalanceTimeline['onChain'] = { ledger: null, spendableMatches: null, receivingMatches: null, spendableCommitment: null, receivingCommitment: null };
  if (opts.onChain) {
    onChain.ledger = opts.onChain.ledger;
    onChain.spendableCommitment = opts.onChain.spendable;
    onChain.receivingCommitment = opts.onChain.receiving;
    if (be && spend.value.state === 'known' && spend.r !== null) onChain.spendableMatches = be.matches(opts.onChain.spendable, { v: spend.value.value, r: spend.r });
    if (be && recv.value.state === 'known' && recv.r !== null) onChain.receivingMatches = be.matches(opts.onChain.receiving, { v: recv.value.value, r: recv.r });
    const last = entries[entries.length - 1];
    if (last) {
      if (onChain.spendableMatches === false || onChain.receivingMatches === false) {
        last.consistency = 'mismatch';
        warnings.push({ code: 'W_MISMATCH', message: 'reconstructed openings do not match the on-chain commitments (E_CONSISTENCY_MISMATCH)', at: last.id });
      } else if (onChain.spendableMatches && onChain.receivingMatches) last.consistency = 'matches_chain';
    }
  }

  const first = mine[0];
  const lastEv = mine[mine.length - 1];
  return {
    schema: 'cvw-balance-timeline/1',
    banner: GZK_BANNER_LINE,
    network: 'testnet',
    contractId: input.contractId,
    account: A,
    decimals: opts.decimals,
    symbol: opts.symbol,
    window: first && lastEv ? { from: first.id.ledger, to: lastEv.id.ledger } : null,
    entries,
    onChain,
    warnings,
    eventLogDigest: input.eventLogDigest,
  };
}
