// SPDX-License-Identifier: Apache-2.0
// "Send a payment": Alice pays Bob on testnet, through `pnpm demo` on this computer. The keys are
// in that program. The result shows the same payment as the public and as Alice and the issuer see it.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { ArrowRight, Bank, CheckCircle, Eye, PaperPlaneTilt, Prohibit, Terminal } from '@phosphor-icons/react';
import { tidyAmount } from '../model/data';
import { formatUnits } from '../model/open';
import { checkAmount, issuerRefusalWords, parseUnits, refusalName, withHashes, type AuditorId } from '../model/session';
import { live, nameOf, run } from '../run';
import { chooseAuditor, pay, refresh, setAuditor, typeAmount, useSession, type Outcome, type Problem, type Session } from '../session';
import { Button, EmptyState, GateBadge, ProvenanceChip, UnknownValue, cn, formatLedger } from '../ui/kit';
import { TxLink } from './common';

const TOUCH = 'max-md:min-h-11';
const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const money = (decimal: string) => `${tidyAmount(decimal)} ${run.asset}`;
const Demo = () => <code className="whitespace-nowrap font-mono text-[0.92em] text-ink">pnpm demo</code>;

/** A sentence of the program. A transaction in it is a link, and short enough for a phone. */
const Said = ({ text }: { text: string }) => withHashes(text).map((part, i) => (typeof part === 'string' ? <span key={i}>{part}</span> : <TxLink key={i} hash={part.tx} />));

const Restart = () => (
  <>
    To send more, stop <Demo /> with Ctrl+C and start it again.
  </>
);
const ToPayments = () => (
  <a href="#/" className="text-accent underline">
    Payments
  </a>
);

/** Seconds since the action began. The number is not read out: a new one each second would be noise. */
function Elapsed({ since }: { since: number }) {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);
  const s = Math.max(0, Math.floor((now - since) / 1000));
  return (
    <span aria-hidden className="tabular">
      {s} {s === 1 ? 'second' : 'seconds'} so far.
    </span>
  );
}

function Working({ busy }: { busy: NonNullable<Session['busy']> }) {
  const what = busy.kind === 'pay' ? 'Sending, usually under a minute.' : `${busy.allowed ? 'Allowing' : 'Removing'} auditor ${busy.auditor} on testnet.`;
  return (
    <>
      {what} <Elapsed since={busy.since} />
    </>
  );
}

// ---- the form

function AuditorRow({ session, id }: { session: Session; id: AuditorId }) {
  const { busy, auditor } = session;
  const allowed = session.state!.auditors.find((a) => a.id === id)?.allowed ?? false;
  const mine = busy?.kind === 'auditor' && busy.auditor === id;
  return (
    <div className="flex items-center gap-1 border-t border-line pr-2 max-md:py-1.5">
      <Choice checked={auditor === id} onChange={() => chooseAuditor(id)}>
        <span className="whitespace-nowrap">Auditor {id}</span>
        <span className={cn('ml-auto inline-flex items-center gap-1 whitespace-nowrap text-xs', allowed ? 'text-good-ink' : 'text-ink-2')}>
          {allowed ? <CheckCircle weight="fill" aria-hidden className="text-sm text-good" /> : <Prohibit aria-hidden className="text-sm text-ink-3" />}
          {allowed ? 'Allowed' : 'Not allowed'}
        </span>
      </Choice>
      <Button
        id={`auditor-${id}`}
        onClick={() => setAuditor(id, !allowed)}
        disabled={busy !== null || session.state!.stopped !== null}
        aria-label={`${allowed ? 'Remove' : 'Allow'} auditor ${id}`}
        className={cn('w-20 justify-center', TOUCH)}
      >
        {mine ? (busy.allowed ? 'Allowing' : 'Removing') : allowed ? 'Remove' : 'Allow'}
      </Button>
    </div>
  );
}

function Choice({ checked, onChange, children }: { checked: boolean; onChange: () => void; children: ReactNode }) {
  return (
    <label className={cn('flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-2.5 px-3 text-sm', checked ? 'font-medium text-ink' : 'text-ink-2 hover:text-ink')}>
      <input type="radio" name="auditor" checked={checked} onChange={onChange} className="size-4 shrink-0 accent-accent" />
      {children}
    </label>
  );
}

const NOTE = 'break-words rounded-md border px-3.5 py-2.5 text-sm text-ink';

function CheckAgain() {
  return (
    <Button onClick={() => void refresh()} className={cn('mt-2.5', TOUCH)}>
      Check again
    </Button>
  );
}

function ProblemNote({ problem }: { problem: Problem }) {
  const paying = problem.action.kind === 'pay';
  const text = {
    busy: <>Another payment or change is still running. Wait a few seconds, then try again.</>,
    stopped: (
      <>
        <Said text={problem.message} /> <Restart />
      </>
    ),
    refused: <Said text={problem.message} />,
    unsent: (
      <>
        {problem.message} Nothing was sent. See if <Demo /> is still running.
      </>
    ),
    lost:
      problem.found === 'others' ? (
        <>
          The connection was interrupted. The session has newer payments or refusals, and this page cannot tell if yours is one of them. See <ToPayments /> before you send again.
        </>
      ) : problem.found === 'nothing' ? (
        <>The connection was interrupted. The demo answers again and shows no new {paying ? 'payment' : 'change'} so far, but it may still be working. Check again before you repeat it.</>
      ) : (
        <>
          The connection to the demo on your computer was lost, so this page does not know if the {paying ? 'payment was sent' : 'change was made'}. See if <Demo /> is still running, then check again.
        </>
      ),
  }[problem.kind];
  return (
    <div role="alert" className={cn(NOTE, 'mt-2.5 border-critical-ring bg-critical-wash')}>
      <p>
        {text}
        {paying && ' Your amount is still in the field.'}
      </p>
      {(problem.kind === 'lost' || problem.kind === 'unsent') && <CheckAgain />}
    </div>
  );
}

/** Why the session takes no more actions. An action that was asked for and has no result may have been done. */
function StoppedNote({ why, problem }: { why: string; problem: Problem | null }) {
  const open = problem && problem.kind !== 'busy' && problem.kind !== 'unsent' ? problem.action.kind : null;
  const named = withHashes(why).length > 1; // it says which transaction: that link is the answer
  return (
    <p role="alert" className={cn(NOTE, 'mt-2.5 border-serious-ring bg-serious-wash')}>
      <Said text={why} />{' '}
      {open && !named && (
        <>
          {!/may have been (done|made)/i.test(why) && 'What you asked for may have been done. '}
          {open === 'pay' && (
            <>
              See if the payment is under <ToPayments />.{' '}
            </>
          )}
        </>
      )}
      <Restart />
    </p>
  );
}

function PaymentForm({ session }: { session: Session }) {
  const { amount, amountError, busy, problem, changed } = session;
  const { balance, stopped } = session.state!;
  const field = useRef<HTMLInputElement>(null);
  const checked = checkAmount(amount);
  const tooMuch = checked.ok && checked.units > (parseUnits(balance) ?? 0n);

  // A button that is disabled while it works loses the focus. Give it back when there is no result to go to.
  const worked = useRef<string | null>(null);
  const status = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (busy) {
      worked.current = busy.kind === 'pay' ? 'send' : `auditor-${busy.auditor}`;
      status.current?.scrollIntoView({ block: 'nearest' }); // on a phone it can be just below the screen
    } else if (worked.current) {
      if (document.activeElement === document.body) document.getElementById(worked.current)?.focus();
      worked.current = null;
    }
  }, [busy]);

  return (
    <form
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        if (!checked.ok) field.current?.focus();
        pay();
      }}
      className="rounded-md border border-line bg-surface p-4 sm:p-5"
    >
      <h2 className="flex items-center gap-2 text-lg font-semibold tracking-tight text-ink">
        <span className="sr-only">From Alice to Bob</span>
        <span aria-hidden>From Alice</span>
        <ArrowRight aria-hidden className="size-4 text-ink-3" />
        <span aria-hidden>to Bob</span>
      </h2>
      <p className="text-sm text-ink-2">Test money, between throwaway accounts.</p>

      <div className="mt-5 flex items-baseline justify-between gap-3 text-sm">
        <label htmlFor="amount" className="font-medium text-ink">
          Amount
        </label>
        <span id="balance" className="tabular text-ink-2">
          Alice has <span className="font-medium text-ink">{money(balance)}</span>
        </span>
      </div>
      <div className="relative mt-1.5">
        <input
          ref={field}
          id="amount"
          type="text"
          inputMode="decimal"
          autoComplete="off"
          spellCheck={false}
          placeholder="12.5"
          value={amount}
          onChange={(e) => typeAmount(e.target.value)}
          readOnly={busy?.kind === 'pay'}
          aria-invalid={amountError !== null}
          aria-describedby="balance amount-help"
          className={cn('h-12 w-full rounded-sm border bg-surface pl-3 pr-16 text-lg font-medium tabular text-ink placeholder:font-normal placeholder:text-ink-3', amountError ? 'border-critical' : 'border-line-strong')}
        />
        <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-sm text-ink-3">{run.asset}</span>
      </div>
      {amountError && (
        <p role="alert" className="mt-1.5 text-sm text-critical-ink">
          {amountError}
        </p>
      )}
      <p id="amount-help" className="mt-1.5 text-xs text-ink-3">
        {tooMuch ? 'This is more than Alice has. The issuer should refuse it.' : 'Alice and the issuer can see this balance. The public cannot.'}
      </p>

      <fieldset className="mt-5 min-w-0">
        <legend className="text-sm font-medium text-ink">Auditor who can open this payment</legend>
        <div className="mt-1.5 rounded-sm border border-line-strong">
          <Choice checked={session.auditor === null} onChange={() => chooseAuditor(null)}>
            No auditor
          </Choice>
          <AuditorRow session={session} id={1} />
          <AuditorRow session={session} id={2} />
        </div>
        <p className="mt-1.5 text-xs text-ink-3">You can choose one that is not allowed, to see the contract refuse it.</p>
      </fieldset>

      <Button id="send" type="submit" variant="primary" disabled={busy !== null || stopped !== null} className="mt-5 min-h-11 w-full justify-center">
        <PaperPlaneTilt aria-hidden className="text-base" />
        Send on testnet
      </Button>
      <div ref={status} role="status" className="mt-2.5 scroll-mb-4 text-sm text-ink-2">
        {busy && <Working busy={busy} />}
        {!busy && changed && (
          <span className="flex flex-wrap items-center gap-x-2.5">
            <span>
              Auditor {changed.auditor} {changed.tx === null ? 'was already' : 'is now'} {changed.allowed ? 'allowed' : 'removed'}.{!changed.allowed && ' Payments made before stay open to it.'}
            </span>
            {changed.tx && <TxLink hash={changed.tx} className={TOUCH} />}
          </span>
        )}
      </div>
      {!busy && !changed && !problem && <GateBadge kind="testnet-only" />}
      {stopped !== null ? <StoppedNote why={stopped} problem={problem} /> : problem && <ProblemNote problem={problem} />}
      {session.link === 'down' && (stopped !== null || !problem) && (
        <div role="alert" className={cn(NOTE, 'mt-2.5 border-serious-ring bg-serious-wash')}>
          <p>
            {session.said ? <Said text={session.said} /> : 'The demo on your computer does not answer.'} See if <Demo /> is still running.
          </p>
          <CheckAgain />
        </div>
      )}
    </form>
  );
}

// ---- the result

const RESULT: Record<Outcome['kind'], { title: string; good: boolean }> = {
  accepted: { title: 'The contract accepted the payment', good: true },
  contract: { title: 'The contract refused it. No money moved.', good: false },
  issuer: { title: 'The issuer refused it. Nothing was signed or sent.', good: false },
};

function Facts({ rows }: { rows: [string, ReactNode][] }) {
  return (
    <dl className="border-t border-line px-4 py-1.5 text-sm sm:px-5">
      {rows.map(([name, value]) => (
        <div key={name} className="grid gap-x-4 border-t border-line py-2.5 first:border-t-0 sm:grid-cols-[9rem_minmax(0,1fr)] sm:items-center">
          <dt className="text-ink-2">{name}</dt>
          <dd className="min-w-0 text-ink">{value}</dd>
        </div>
      ))}
    </dl>
  );
}

function Seen({ icon, who, figure, children }: { icon: ReactNode; who: string; figure: ReactNode; children: ReactNode }) {
  return (
    <div className="flex min-w-0 flex-col px-4 py-5 sm:px-5">
      <h3 className="flex items-center gap-2 text-sm font-medium text-ink-2">
        <span aria-hidden className="text-base text-ink-3">
          {icon}
        </span>
        {who}
      </h3>
      <p className="mt-3 text-figure font-medium tracking-tight text-ink">{figure}</p>
      <div className="mt-2 text-sm text-ink-2">{children}</div>
    </div>
  );
}

const SHOWN_BYTES = 24;

function AcceptedResult({ payment: p, balance, opened }: { payment: Extract<Outcome, { kind: 'accepted' }>['payment']; balance: string; opened: boolean }) {
  const auditor = p.auditor && nameOf(p.auditor);
  return (
    <>
      <div className="grid divide-y divide-line sm:grid-cols-2 sm:divide-x sm:divide-y-0">
        <Seen icon={<Eye />} who="What the public sees" figure={<UnknownValue kind="encrypted" reason="The ledger holds only encrypted copies of the amount" />}>
          <p aria-hidden className="font-mono text-xs leading-5 text-ink">
            {p.ciphertexts.slice(0, SHOWN_BYTES * 2).match(/.{1,8}/g)!.join(' ')}…
          </p>
          <p className="mt-1.5 text-xs text-ink-3">
            The first {SHOWN_BYTES} of {formatLedger(p.ciphertexts.length / 2)} encrypted bytes on the ledger.
          </p>
        </Seen>
        <Seen
          icon={<Bank />}
          who="What Alice and the issuer see"
          figure={
            <span className="tabular">
              {tidyAmount(p.amount)} <span className="text-lg font-normal text-ink-3">{run.asset}</span>
            </span>
          }
        >
          <p>Alice asked for this amount. The issuer decrypted its copy and checked it before signing.</p>
        </Seen>
      </div>
      <Facts
        rows={[
          [
            'Auditor named',
            auditor ? (
              <span className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                <span>
                  {capital(auditor)}. <span className="text-ink-2">{opened ? 'Opened in this page with its key.' : 'Its key opens it.'}</span>
                </span>
                <a
                  href="#/open"
                  className={cn(
                    'inline-flex h-8 items-center gap-1.5 whitespace-nowrap rounded-sm border border-line-strong bg-surface px-3 text-sm font-medium text-ink transition-[background-color,transform] duration-[120ms] ease-settle hover:bg-sunken active:translate-y-px',
                    TOUCH,
                  )}
                >
                  Open it as {auditor}
                  <ArrowRight aria-hidden className="size-3.5" />
                </a>
              </span>
            ) : (
              <>
                None. <span className="text-ink-2">Alice, Bob and the issuer can read the amount.</span>
              </>
            ),
          ],
          ['Transaction', <TxLink hash={p.tx} className={TOUCH} />],
          ["Alice's balance now", <span className="tabular">{money(balance)}</span>],
        ]}
      />
    </>
  );
}

/** `fresh`: it arrived while this view was open, so it takes the focus. */
function Result({ outcome, opened, fresh }: { outcome: Outcome; opened: ReadonlyMap<string, string>; fresh: boolean }) {
  const box = useRef<HTMLElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (!fresh || !box.current) return;
    heading.current?.focus({ preventScroll: true });
    const { top, bottom } = box.current.getBoundingClientRect();
    if (top < 0 || bottom > window.innerHeight) box.current.scrollIntoView({ block: 'start' });
  }, [outcome, fresh]);
  const stopped = outcome.kind === 'issuer' && outcome.refusal.reason === 'other'; // not by the issuer, or not surely
  const { title, good } = stopped ? { title: 'Stopped before signing. Nothing was signed or sent.', good: false } : RESULT[outcome.kind];
  const onLedger = outcome.kind === 'accepted' ? outcome.payment : outcome.kind === 'contract' ? outcome.refused : null;
  return (
    <section ref={box} aria-labelledby="result" className="reveal scroll-mt-40 overflow-hidden lg:scroll-mt-20 rounded-md border border-line bg-surface">
      <div className={cn('flex items-start gap-2.5 border-b px-4 py-3 sm:px-5', good ? 'border-good-ring bg-good-wash' : 'border-serious-ring bg-serious-wash')}>
        <span aria-hidden className={cn('mt-1 text-lg leading-none', good ? 'text-good-ink' : 'text-serious-ink')}>
          {good ? <CheckCircle weight="fill" /> : <Prohibit weight="bold" />}
        </span>
        <h2 ref={heading} id="result" tabIndex={-1} className="text-lg font-semibold tracking-tight text-ink outline-none">
          {title}
        </h2>
      </div>
      {outcome.kind === 'accepted' && <AcceptedResult payment={outcome.payment} balance={outcome.balance} opened={opened.has(outcome.payment.tx)} />}
      {outcome.kind === 'contract' && (
        <>
          <p className="px-4 py-4 text-md text-ink sm:px-5">
            {refusalName(outcome.refused.code) === 'AuditorNotGranted' && outcome.refused.auditor
              ? `The payment names ${nameOf(outcome.refused.auditor)}, who is not allowed.`
              : 'The payment did not pass a check of the contract.'}{' '}
            <span className="text-ink-2">The refused transaction is on the ledger, and anyone can look it up.</span>
          </p>
          <Facts
            rows={[
              ['Error', <span className="break-words font-mono text-xs" title={outcome.refused.code}>{refusalName(outcome.refused.code)}</span>],
              ['Transaction', <TxLink hash={outcome.refused.tx} className={TOUCH} />],
              ["Alice's balance", <span className="tabular">{money(outcome.balance)}</span>],
            ]}
          />
        </>
      )}
      {outcome.kind === 'issuer' && (
        <>
          <p className="px-4 py-4 text-md text-ink sm:px-5">
            {!stopped && 'The amount is more than Alice has. '}
            <span className={stopped ? undefined : 'text-ink-2'}>{issuerRefusalWords(outcome.refusal, run.asset).why.replace('for alice', 'for Alice')}</span>
            {stopped && (
              <span className="text-ink-2">
                {' '}
                The terminal that runs <Demo /> shows which one.
              </span>
            )}
          </p>
          <Facts
            rows={[
              ['Alice asked for', <span className="tabular">{money(formatUnits(outcome.refusal.units))}</span>],
              ["Alice's balance", <span className="tabular">{money(outcome.refusal.balance)}</span>],
              ['Transaction', stopped ? 'None.' : 'None. The network never saw this payment.'],
            ]}
          />
        </>
      )}
      {onLedger && (
        <div className="border-t border-line px-4 py-2.5 sm:px-5">
          <ProvenanceChip kind="testnet" ledger={onLedger.ledger} date={onLedger.time} source="made in this session" />
        </div>
      )}
    </section>
  );
}

// ---- the view

export function Send() {
  const session = useSession();
  useEffect(() => void refresh(), []);
  const { state, link, outcome } = session;
  const atOpen = useRef(outcome);
  return (
    <>
      <div className="mb-6 max-w-prose">
        <h1 className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">Send a payment</h1>
        <p className="mt-2 text-md text-ink-2">Pay from Alice to Bob on Stellar testnet, and see who can read the amount.</p>
      </div>
      {!live ? (
        <EmptyState icon={<Terminal weight="light" />} title="Sending works on your own computer">
          <p>
            This page has no program behind it that can sign. Run <Demo /> in the repository: it makes throwaway accounts on testnet and prints the address of this page with sending switched on.
          </p>
        </EmptyState>
      ) : state ? (
        <div className="grid items-start gap-5 xl:grid-cols-[22rem_minmax(0,1fr)]">
          <PaymentForm session={session} />
          {outcome ? (
            <Result outcome={outcome} opened={session.opened} fresh={outcome !== atOpen.current} />
          ) : (
            <EmptyState icon={<Eye weight="light" />} title="The result shows here">
              <p>The same payment twice: what the public sees, and what Alice and the issuer see.</p>
            </EmptyState>
          )}
        </div>
      ) : link === 'loading' ? (
        <p role="status" className="text-sm text-ink-2">
          Asking the demo on your computer.
        </p>
      ) : (
        <EmptyState
          tone="error"
          title={link === 'other-run' ? 'Another demo is running now' : session.said ? 'The session cannot be shown' : 'The demo does not answer'}
          action={
            <Button onClick={() => (link === 'other-run' ? window.location.reload() : void refresh())} className={TOUCH}>
              {link === 'other-run' ? 'Reload page' : 'Check again'}
            </Button>
          }
        >
          {link === 'other-run' ? (
            <p>This page belongs to an earlier run, with other accounts. Reload it to see the run that is active.</p>
          ) : (
            <p>
              {session.said && (
                <>
                  <Said text={session.said} />{' '}
                </>
              )}
              Sending needs <Demo /> to keep running on your computer. If it has ended, start it again and open the address it prints.
            </p>
          )}
        </EmptyState>
      )}
    </>
  );
}
