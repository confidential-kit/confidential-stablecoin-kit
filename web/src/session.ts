// SPDX-License-Identifier: Apache-2.0
// The live session as this page knows it. Kept outside React so that a payment that is still being
// sent, and the typed amount, survive a change of view. Holds no key: the page never has one here.
import { useEffect, useMemo, useSyncExternalStore } from 'react';
import type { AppData } from './model/data';
import { formatUnits } from './model/open';
import { Failure, ask, checkAmount, findAsked, readAuditor, readPay, readState, withSession, type Asked, type AuditorId, type FailureKind, type IssuerRefusal, type LivePayment, type LiveRefused, type SessionState } from './model/session';
import { live, run } from './run';

export type Action = ({ kind: 'pay' } & Asked) | { kind: 'auditor'; auditor: AuditorId; allowed: boolean };
export type Outcome =
  | { kind: 'accepted'; payment: LivePayment; balance: string }
  | { kind: 'contract'; refused: LiveRefused; balance: string }
  | { kind: 'issuer'; refusal: IssuerRefusal };
export interface Problem {
  kind: FailureKind;
  message: string;
  action: Action;
  /** After a lost connection: what the session shows since. Null: it has not answered again. */
  found: 'nothing' | 'others' | null;
}

export interface Session {
  /** `down`: it does not answer. `other-run`: the demo now running is not the one of this page. */
  link: 'loading' | 'ready' | 'down' | 'other-run';
  /** With `down`: it did answer, with this error. */
  said: string | null;
  state: SessionState | null;
  amount: string;
  auditor: AuditorId | null;
  amountError: string | null;
  busy: (Action & { since: number }) | null;
  outcome: Outcome | null;
  problem: Problem | null;
  /** Without `tx`: seen in the session after the answer was lost. */
  changed: { auditor: AuditorId; allowed: boolean; tx?: string | null } | null;
  /** Session payments that this page opened with an auditor's key: transaction to decrypted amount. */
  opened: ReadonlyMap<string, string>;
  issuerRefusals: IssuerRefusal[];
}

let now: Session = { link: 'loading', said: null, state: null, amount: '', auditor: null, amountError: null, busy: null, outcome: null, problem: null, changed: null, opened: new Map(), issuerRefusals: [] };
const listeners = new Set<() => void>();
function set(change: Partial<Session>): void {
  now = { ...now, ...change };
  for (const l of listeners) l();
}
const subscribe = (l: () => void) => {
  listeners.add(l);
  return () => void listeners.delete(l);
};

let actions = 0; // an answer to a read that started before an action must not undo what the action showed
let knownTx: ReadonlySet<string> = new Set(); // before the last payment was sent
const txs = (s: SessionState | null) => new Set([...(s?.payments ?? []), ...(s?.refused ?? [])].map((x) => x.tx));

/** What a fresh state says about an action that has no result yet. */
function settle(state: SessionState): Partial<Session> {
  const p = now.problem;
  if (p?.kind === 'unsent') return { problem: null };
  if (p?.kind !== 'lost') return {};
  if (p.action.kind === 'auditor') {
    const { auditor, allowed } = p.action;
    if (state.auditors.some((a) => a.id === auditor && a.allowed === allowed)) return { problem: null, changed: { auditor, allowed } };
    return { problem: { ...p, found: 'nothing' } };
  }
  const found = findAsked(state, knownTx, p.action);
  if (typeof found === 'string') return { problem: { ...p, found } };
  return { problem: null, outcome: { kind: 'accepted', payment: found, balance: state.balance } };
}

/** Read the session again. True if it answered and belongs to this page's run. */
export async function refresh(): Promise<boolean> {
  if (!live) return false;
  const started = actions;
  try {
    const state = await ask('session', readState);
    const ours = state.contract === run.contract;
    if (started === actions) set(ours ? { link: 'ready', said: null, state, ...settle(state) } : { link: 'other-run', said: null, state: null });
    return ours;
  } catch (e) {
    if (started === actions) set({ link: 'down', said: e instanceof Failure && e.kind !== 'lost' ? e.message : null });
    return false;
  }
}

async function act(action: Action, work: () => Promise<void>): Promise<void> {
  if (now.busy) return;
  actions++;
  set({ busy: { ...action, since: Date.now() }, problem: null, changed: null, amountError: null });
  let failed = false;
  try {
    // The demo behind this address can have been started again since: never send to another run.
    if (await refresh()) {
      if (now.state!.stopped === null) await work();
    } else if (now.link === 'down') throw new Failure('unsent', now.said ?? 'The demo on your computer does not answer.');
  } catch (e) {
    const f = e instanceof Failure ? e : new Failure('lost', String(e));
    failed = f.kind !== 'unsent';
    set({ problem: { kind: f.kind, message: f.message, action, found: null } });
  } finally {
    actions++;
    set({ busy: null });
  }
  if (failed) await refresh();
}

export function pay(): void {
  const checked = checkAmount(now.amount);
  if (!checked.ok) return set({ amountError: checked.error, outcome: null, problem: null });
  const { auditor } = now;
  const { units } = checked;
  void act({ kind: 'pay', units, auditor }, async () => {
    knownTx = txs(now.state);
    set({ outcome: null });
    const r = await ask('pay', readPay, { amount: formatUnits(units), auditor });
    const state = now.state && { ...now.state, balance: r.balance };
    if (r.outcome === 'accepted') {
      set({ outcome: { kind: 'accepted', payment: r.payment, balance: r.balance }, state: state && { ...state, payments: [r.payment, ...state.payments] } });
    } else if (r.outcome === 'refused-by-contract') {
      set({ outcome: { kind: 'contract', refused: r.refused, balance: r.balance }, state: state && { ...state, refused: [r.refused, ...state.refused] } });
    } else {
      const refusal: IssuerRefusal = { units, auditor, reason: r.reason, balance: r.balance };
      set({ outcome: { kind: 'issuer', refusal }, state, issuerRefusals: [refusal, ...now.issuerRefusals] });
    }
  });
}

export function setAuditor(auditor: AuditorId, allowed: boolean): void {
  void act({ kind: 'auditor', auditor, allowed }, async () => {
    const r = await ask('auditor', readAuditor, { auditor, allowed });
    const state = now.state && { ...now.state, auditors: now.state.auditors.map((a) => (a.id === r.auditor ? { ...a, allowed: r.allowed } : a)) };
    set({ state, changed: r });
  });
}

export const typeAmount = (amount: string): void => set({ amount, amountError: null });
export const chooseAuditor = (auditor: AuditorId | null): void => set({ auditor });

/** The page decrypted these with a key. Cleared with the results under "Open as auditor". */
export const rememberOpened = (opened: ReadonlyMap<string, string>): void => set({ opened });
export const forgetOpened = (): void => {
  if (now.opened.size > 0) set({ opened: new Map() });
};
if (live) window.addEventListener('pagehide', forgetOpened);

export const useSession = (): Session => useSyncExternalStore(subscribe, () => now);

/** The recorded run, and before it what this session added. */
export function useData(): AppData {
  const { state, opened, issuerRefusals } = useSession();
  useEffect(() => void refresh(), []);
  return useMemo(() => withSession(run, state, opened, issuerRefusals), [state, opened, issuerRefusals]);
}
