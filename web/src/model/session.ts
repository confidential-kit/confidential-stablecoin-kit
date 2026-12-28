// SPDX-License-Identifier: Apache-2.0
// The live session of `pnpm demo`: its answers, checked, and how they join the recorded run. The
// program on this computer holds the keys and signs; this page only asks (work/CSK-010/API.md).
import type { Accepted, AppData, NotSubmitted, Refused } from './data.ts';
import { tidyAmount } from './data.ts';
import { formatUnits } from './open.ts';

export type AuditorId = 1 | 2;
export interface LivePayment {
  tx: string;
  ledger: number;
  time: string;
  from: string;
  to: string;
  auditor: string | null;
  ciphertexts: string;
  eventXdr: string;
  amount: string;
}
export interface LiveRefused {
  tx: string;
  ledger: number;
  time: string;
  from: string;
  to: string;
  auditor: string | null;
  code: string;
}
export interface SessionState {
  contract: string;
  asset: string;
  /** Alice's, a decimal string. */
  balance: string;
  auditors: { id: AuditorId; address: string; allowed: boolean }[];
  payments: LivePayment[];
  refused: LiveRefused[];
  /** Why no more actions are taken. */
  stopped: string | null;
}
export type PayResult =
  | { outcome: 'accepted'; payment: LivePayment; balance: string }
  | { outcome: 'refused-by-contract'; refused: LiveRefused; balance: string }
  | { outcome: 'refused-by-issuer'; reason: 'over-balance' | 'other'; balance: string };
export interface AuditorResult {
  auditor: AuditorId;
  allowed: boolean;
  /** Null: it was already so. */
  tx: string | null;
}

// ---- amounts

const UNIT = 10_000_000n;
const MOST = 1_000_000n * UNIT;

/** A decimal string to the smallest unit; null if it is not one. */
export function parseUnits(text: string): bigint | null {
  const m = /^(\d{1,15})(?:\.(\d{1,7}))?$/.exec(text);
  return m && BigInt(m[1]!) * UNIT + BigInt((m[2] ?? '').padEnd(7, '0'));
}

export type AmountCheck = { ok: true; units: bigint } | { ok: false; error: string };

/** The same limits as the program that sends, so that a typing mistake is answered at once. */
export function checkAmount(text: string): AmountCheck {
  const no = (error: string): AmountCheck => ({ ok: false, error });
  const t = text.trim();
  if (!t) return no('Type an amount.');
  if (/^\d*\.\d{8,}$/.test(t)) return no('Use at most 7 digits after the point.');
  const units = parseUnits(t);
  if (units === null) return no('Type the amount in digits, with a point for decimals. For example 12.5');
  if (units === 0n) return no('The amount must be more than zero.');
  if (units > MOST) return no('The most you can send at once is 1,000,000 DUSD.');
  return { ok: true, units };
}

// ---- the program's answers. A wrong shape is never shown as a result.

const HASH = /^[0-9a-f]{64}$/;
const ADDRESS = /^[GC][A-Z2-7]{55}$/;
const wrong = (): never => {
  throw new Error('unexpected answer');
};
const object = (v: unknown) => (typeof v === 'object' && v !== null ? (v as Record<string, unknown>) : wrong());
const list = (v: unknown) => (Array.isArray(v) ? (v as unknown[]) : wrong());
const text = (v: unknown, form = /^[\s\S]*$/) => (typeof v === 'string' && form.test(v) ? v : wrong());
const amount = (v: unknown) => (parseUnits(text(v)) === null ? wrong() : (v as string));
const auditorId = (v: unknown): AuditorId => (v === 1 || v === 2 ? v : wrong());
const yesNo = (v: unknown) => (typeof v === 'boolean' ? v : wrong());

function onLedger(v: Record<string, unknown>) {
  return {
    tx: text(v.tx, HASH),
    ledger: Number.isSafeInteger(v.ledger) ? (v.ledger as number) : wrong(),
    time: text(v.time, /^\d{4}-\d\d-\d\dT\d\d:\d\d/),
    from: text(v.from, ADDRESS),
    to: text(v.to, ADDRESS),
    auditor: v.auditor === null ? null : text(v.auditor, ADDRESS),
  };
}
function payment(v: unknown): LivePayment {
  const o = object(v);
  return { ...onLedger(o), ciphertexts: text(o.ciphertexts, /^([0-9a-f]{2})+$/), eventXdr: text(o.eventXdr), amount: amount(o.amount) };
}
function refusal(v: unknown): LiveRefused {
  const o = object(v);
  return { ...onLedger(o), code: text(o.code) };
}
export function readState(v: unknown): SessionState {
  const o = object(v);
  return {
    contract: text(o.contract, ADDRESS),
    asset: text(o.asset),
    balance: amount(o.balance),
    auditors: list(o.auditors).map((a) => {
      const x = object(a);
      return { id: auditorId(x.id), address: text(x.address, ADDRESS), allowed: yesNo(x.allowed) };
    }),
    payments: list(o.payments).map(payment),
    refused: list(o.refused).map(refusal),
    stopped: o.stopped === null ? null : text(o.stopped),
  };
}
export function readPay(v: unknown): PayResult {
  const o = object(v);
  const balance = amount(o.balance);
  if (o.outcome === 'accepted') return { outcome: o.outcome, payment: payment(o.payment), balance };
  if (o.outcome === 'refused-by-contract') return { outcome: o.outcome, refused: refusal(o.refused), balance };
  if (o.outcome === 'refused-by-issuer') return { outcome: o.outcome, reason: o.reason === 'over-balance' ? o.reason : 'other', balance };
  return wrong();
}
export function readAuditor(v: unknown): AuditorResult {
  const o = object(v);
  return { auditor: auditorId(o.auditor), allowed: yesNo(o.allowed), tx: o.tx === null ? null : text(o.tx, HASH) };
}

// ---- requests

export type FailureKind = 'busy' | 'stopped' | 'lost' | 'refused' | 'unsent';
/**
 * Why there is no result. `lost`: nobody answered, so whether the action happened is not known.
 * `unsent`: the session could not be read before the action, so it was not asked for.
 */
export class Failure extends Error {
  kind: FailureKind;
  constructor(kind: FailureKind, message: string) {
    super(message);
    this.kind = kind;
  }
}

const lost = () => new Failure('lost', 'The demo on this computer did not answer.');

/** One request to the page's own address. An action has a body. */
export async function ask<T>(path: 'session' | 'pay' | 'auditor', read: (v: unknown) => T, body?: object, get: typeof fetch = fetch): Promise<T> {
  // No `mode`: with `same-origin` the page's no-referrer policy would turn the Origin header into "null".
  const init: RequestInit = body
    ? { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }
    : { signal: AbortSignal.timeout(10_000) }; // a read is answered from memory
  let status: number;
  let answer: unknown;
  try {
    const res = await get(`/api/${path}`, { cache: 'no-store', ...init });
    status = res.status;
    answer = await res.json(); // the page server answers in plain text when the program behind it is gone
  } catch {
    throw lost();
  }
  if (status === 200) {
    try {
      return read(answer);
    } catch {
      throw lost();
    }
  }
  const said = typeof answer === 'object' && answer !== null && 'error' in answer && typeof answer.error === 'string' ? answer.error.slice(0, 500) : null;
  if (said === null) throw lost();
  throw new Failure(status === 409 ? 'busy' : status === 503 ? 'stopped' : 'refused', said);
}

// ---- joining the recorded run

/** `Error(Contract, #602) AuditorNotGranted`, or only the code, to a name. An unknown form is shown as it is. */
export function refusalName(code: string): string {
  const named = /^Error\(Contract, #\d+\)\s*(\w+)/.exec(code);
  if (named) return named[1]!;
  return /#602\b/.test(code) ? 'AuditorNotGranted' : code;
}

/** What was asked for, to tell its transaction from one of another tab. */
export interface Asked {
  units: bigint;
  auditor: AuditorId | null;
}

/**
 * After a lost connection: is what was asked for among the payments that are new since? `others`:
 * there is something new, but not surely this. A refusal on the ledger does not say its amount.
 */
export function findAsked(state: SessionState, known: ReadonlySet<string>, asked: Asked): LivePayment | 'others' | 'nothing' {
  const address = asked.auditor && state.auditors.find((a) => a.id === asked.auditor)?.address;
  const fresh = state.payments.filter((p) => !known.has(p.tx));
  const mine = fresh.find((p) => parseUnits(p.amount) === asked.units && p.auditor === address);
  return mine ?? (fresh.length > 0 || state.refused.some((r) => !known.has(r.tx)) ? 'others' : 'nothing');
}

/** Text of the program in parts; a part with a transaction hash is `{ tx }`, to be shown as a link. */
export const withHashes = (said: string): (string | { tx: string })[] =>
  said.split(/\b([0-9a-f]{64})\b/).flatMap((part, i): (string | { tx: string })[] => (i % 2 ? [{ tx: part }] : part ? [part] : []));

/**
 * A payment that was stopped before it was signed. `over-balance`: by the issuer's check. `other`: by
 * another check, which can also be the contract's answer in a simulation. Never on the ledger, so a
 * reload forgets it.
 */
export interface IssuerRefusal extends Asked {
  reason: 'over-balance' | 'other';
  balance: string;
}

export function issuerRefusalWords(r: IssuerRefusal, asset: string): NotSubmitted {
  const naming = r.auditor ? `, naming auditor ${r.auditor}` : '';
  return {
    what: `alice to bob, ${tidyAmount(formatUnits(r.units))} ${asset}${naming}`,
    why: r.reason === 'over-balance' ? `The issuer's record showed ${tidyAmount(r.balance)} ${asset} for alice.` : 'A check before signing did not pass.',
  };
}

/**
 * The recorded run with the session's payments and refusals before it, newest first. Payer and
 * issuer know the amount of a session payment: one asked for it, the other checked it before
 * signing. The auditor's amount is there only if this page opened the payment with that key.
 */
export function withSession(run: AppData, state: SessionState | null, openedHere: ReadonlyMap<string, string>, notSubmitted: IssuerRefusal[] = []): AppData {
  if (!state) return run;
  const nameOf = (address: string) => run.names[address] ?? address;
  const known = new Set([...run.accepted, ...run.refused].map((x) => x.tx));
  const fresh = <T extends { tx: string; ledger: number }>(xs: T[]) => xs.filter((x) => !known.has(x.tx)).sort((a, b) => b.ledger - a.ledger);
  const accepted = fresh(state.payments).map(({ amount: a, ...p }): Accepted => ({ ...p, session: true, opened: { payer: tidyAmount(a), auditor: openedHere.get(p.tx) ?? null, issuer: tidyAmount(a) } }));
  const refused = fresh(state.refused).map(({ auditor, ...r }): Refused => {
    const error = refusalName(r.code);
    const why = error === 'AuditorNotGranted' && auditor ? `Names ${nameOf(auditor)}, who is not allowed.` : 'The contract did not accept it.';
    return { ...r, session: true, why, error };
  });
  return {
    ...run,
    accepted: [...accepted, ...run.accepted],
    refused: [...refused, ...run.refused],
    notSubmitted: [...notSubmitted.map((r) => ({ ...issuerRefusalWords(r, run.asset), session: true as const })), ...run.notSubmitted],
  };
}
