// SPDX-License-Identifier: Apache-2.0
// Payments that the page asks for after the run (CSK-010). DEMO-ONLY, TESTNET-ONLY.
// It decides the order of the steps and what counts as done. The steps themselves (build and prove,
// the issuer's check, signing, sending, reading) are the run's own functions, passed in by run.ts,
// which also keeps the keys. Nothing here prints an amount.
import { errorMessage } from '../net.ts';
import { formatAmount } from './requests.ts';
import { UnknownOutcome, type LivePayment, type LiveRefused, type LiveSession } from './server.ts';

type AuditorId = 1 | 2;
/** A transaction on the ledger. */
interface Landed {
  hash: string;
  ledger: number;
  created_at: string;
}
interface Payment {
  ct: string;
  from_version: number;
}

export const NOT_GRANTED = 'Error(Contract, #602) AuditorNotGranted';

export interface SessionSteps<B extends Payment> {
  contract: string;
  from: string;
  to: string;
  auditors: Record<AuditorId, string>;
  /** Alice's balance in the issuer's record, in stroops. */
  balance(): bigint;
  /** Change the issuer's record for one payment that is on the ledger. */
  record(amount: bigint): void;
  /** Does the contract hold a grant from Alice for this auditor? */
  isAllowed(auditor: string): Promise<boolean>;
  build(amount: bigint, auditor: string | null): Promise<B>;
  /** The issuer decrypts and checks. It signs nothing yet. */
  check(b: B): Promise<{ approve: boolean; sufficient: boolean; amount: string | null; hash: string }>;
  /** The contract's answer in a simulation that assumes every signature: null, or its error text. */
  refusal(b: B): Promise<string | null>;
  /** The issuer signs `hash`, Alice signs and sends. Throws unless the ledger accepted it. */
  send(b: B, hash: string): Promise<Landed>;
  /** Alice sends a payment that the contract must refuse with NOT_GRANTED. Throws unless it did. */
  sendRefused(b: B, auditor: string): Promise<Landed>;
  /** The payment's event, read from testnet. */
  event(tx: Landed): Promise<{ ciphertexts: string; auditor: unknown; value_xdr: string }>;
  /** Alice's account in the contract, once it has reached `version`: does it hold this balance? */
  holds(version: number, balance: bigint): Promise<boolean>;
  setAllowed(auditor: string, allowed: boolean): Promise<Landed>;
  /** Print the reason of a failure, unless it holds a key. */
  report(e: unknown): void;
}

/** The longest that a check of a payment on the ledger may take. */
const CHECK_MS = 60_000;
const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** `work`, or an error when it takes longer than `ms`. Only for reads: the work itself is not stopped. */
function within<T>(ms: number, work: Promise<T>): Promise<T> {
  let timer: NodeJS.Timeout;
  const late = new Promise<never>((_, reject) => (timer = setTimeout(() => reject(new Error(`no answer from testnet in ${Math.ceil(ms / 1000)} s`)), ms)));
  return Promise.race([work, late]).finally(() => clearTimeout(timer));
}

/**
 * What is done with a transaction after it was found on the ledger. If that fails, the transaction
 * is still there, so the error must not look like one after which nothing was changed.
 */
export function afterLanding<T>(hash: string, succeeded: boolean, run: () => T): T {
  try {
    return run();
  } catch (e) {
    throw new UnknownOutcome(`transaction ${hash} is on the ledger, but: ${errorMessage(e)}`, { cause: e, tx: succeeded ? hash : undefined });
  }
}

/**
 * After sending failed: is the transaction on the ledger? `look` gives what testnet found, and the
 * close time of the ledger up to which it looked. Past `validUntil` (seconds) no ledger can include
 * the transaction any more, so "not found" is then certain and an ordinary error. Without an answer
 * by then, the outcome is unknown. It looks at least once, for `leastMs`, however late it is.
 */
export async function settle<R>(look: () => Promise<{ found: R | null; closeTime: number }>, validUntil: number, why: string, { pollMs = 2000, graceMs = 60_000, leastMs = 15_000 } = {}): Promise<R> {
  const end = Math.max(validUntil * 1000 + graceMs, Date.now() + leastMs);
  do {
    const seen = await within(end - Date.now(), look()).catch(() => null);
    if (seen?.found) return seen.found;
    if (seen && seen.closeTime > validUntil) throw new Error(`${why}. It expired and is not on the ledger`);
    await pause(pollMs);
  } while (Date.now() < end);
  throw new UnknownOutcome(why);
}

export async function liveSession<B extends Payment>(s: SessionSteps<B>, waitMs = 1000): Promise<LiveSession> {
  const payments: LivePayment[] = [];
  const refused: LiveRefused[] = [];
  /** As last read from the contract, or as last set there. */
  const allowed: Record<AuditorId, boolean> = { 1: await s.isAllowed(s.auditors[1]), 2: await s.isAllowed(s.auditors[2]) };
  const balance = () => formatAmount(s.balance());
  const facts = (tx: Landed, auditor: string | null) => ({ tx: tx.hash, ledger: tx.ledger, time: tx.created_at, from: s.from, to: s.to, auditor });

  /** Print why an action failed, and pass it on. */
  const reported = <A extends unknown[], T>(run: (...args: A) => Promise<T>) => async (...args: A): Promise<T> => {
    try {
      return await run(...args);
    } catch (e) {
      s.report(e);
      throw e;
    }
  };

  const pay: LiveSession['pay'] = async ({ amount, auditor: id }) => {
    const auditor = id && s.auditors[id];
    if (id) allowed[id] = await s.isAllowed(s.auditors[id]);
    const built = await s.build(amount, auditor);

    // Off the ledger: nothing is signed or sent before both of these.
    const decision = await s.check(built);
    if (!decision.approve) return { outcome: 'refused-by-issuer', reason: decision.sufficient ? 'other' : 'over-balance', balance: balance() };
    if (decision.amount !== amount.toString()) throw new Error('the issuer read another amount than the one asked for');
    const error = await s.refusal(built);
    const notGranted = error?.includes('Error(Contract, #602)') ?? false;
    if (error && !notGranted) {
      // A limit of the contract, such as 255 payments that Bob has not merged yet.
      s.report(new Error(`the contract would refuse this payment: ${error}. Nothing was signed or sent`));
      return { outcome: 'refused-by-issuer', reason: 'other', balance: balance() };
    }
    if (notGranted !== (id !== null && !allowed[id])) throw new Error('testnet gave two different answers about the auditor. Nothing was signed or sent');

    if (notGranted) {
      const refusal = { ...facts(await s.sendRefused(built, auditor!), auditor), code: NOT_GRANTED };
      refused.unshift(refusal);
      return { outcome: 'refused-by-contract', refused: refusal, balance: balance() };
    }

    // The contract must hold what the issuer's record says, or an earlier payment was missed.
    if (!(await s.holds(built.from_version, s.balance()))) throw new UnknownOutcome("the contract holds another balance for alice than the issuer's record. This payment was not signed or sent");

    const tx = await s.send(built, decision.hash);
    s.record(amount); // only now: the ledger has it
    try {
      const event = await within(CHECK_MS, s.event(tx));
      if (event.ciphertexts !== built.ct || (event.auditor ?? null) !== auditor) throw new Error('the event on testnet is not the payment that was sent');
      if (!(await within(CHECK_MS, s.holds(built.from_version + 1, s.balance())))) throw new Error("the contract holds another balance for alice than the issuer's record");
      const payment = { ...facts(tx, auditor), ciphertexts: event.ciphertexts, eventXdr: event.value_xdr, amount: formatAmount(amount) };
      payments.unshift(payment);
      return { outcome: 'accepted', payment, balance: balance() };
    } catch (e) {
      // The payment is made, so this must not look like one that can be tried again.
      throw new UnknownOutcome(`payment ${tx.hash} is on the ledger, but could not be checked: ${errorMessage(e)}`, { cause: e, tx: tx.hash });
    }
  };

  const setAuditor: LiveSession['setAuditor'] = async ({ auditor: id, allowed: want }) => {
    const address = s.auditors[id];
    allowed[id] = await s.isAllowed(address);
    if (allowed[id] === want) return { auditor: id, allowed: want, tx: null };
    const tx = await s.setAllowed(address, want);
    allowed[id] = want;
    // An RPC node may lag behind the ledger: let the next payment find the new state.
    for (let i = 0; i < 10 && (await within(CHECK_MS / 10, s.isAllowed(address)).catch(() => null)) !== want; i++) await pause(waitMs);
    return { auditor: id, allowed: want, tx: tx.hash };
  };

  return {
    state: async () => ({
      contract: s.contract,
      asset: 'DUSD',
      balance: balance(),
      auditors: ([1, 2] as const).map((id) => ({ id, address: s.auditors[id], allowed: allowed[id] })),
      payments,
      refused,
      stopped: null,
    }),
    pay: reported(pay),
    setAuditor: reported(setAuditor),
  };
}
