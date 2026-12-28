// SPDX-License-Identifier: Apache-2.0
// Landing view: one list of payments, read by four parties.
import { Fragment, useRef, useState, type ReactNode } from 'react';
import { Bank, Eye, MagnifyingGlass, PaperPlaneTilt } from '@phosphor-icons/react';
import type { Accepted, Refused, Role } from '../model/data';
import { ROLES, readable, reading } from '../model/view';
import { issuerSignature, nameOf, quantumIssuer, recorded, run } from '../run';
import { ProvenanceChip, UnknownValue, cn } from '../ui/kit';
import { Parties, TxLink, When, cipherPreview } from './common';
import { LiveButton, LiveNote, useLive } from './LiveRead';

const payer = nameOf(run.payer);
const auditor = nameOf(run.auditor);
const others = Object.values(run.names).filter((n) => n.startsWith('auditor') && n !== auditor);

const ROLE: Record<Role, { label: string; who: string; icon: ReactNode; says: ReactNode }> = {
  public: { label: 'Public', who: 'anyone', icon: <Eye aria-hidden />, says: 'Anyone sees who paid whom, when, and which auditor is named. Never the amount of a payment.' },
  payer: { label: 'Payer', who: payer, icon: <PaperPlaneTilt aria-hidden />, says: `The payer, ${payer}, reads every payment sent from this account, and chooses the auditor.` },
  auditor: {
    label: 'Auditor',
    who: auditor,
    icon: <MagnifyingGlass aria-hidden />,
    says: (
      <>
        {`The auditor reads only payments that name it. ${others.map((o) => `No accepted payment names ${o.replace(' ', '\u00a0')}, so it reads nothing. `).join('')}`}
        <a href="#/open" className="whitespace-nowrap text-accent underline">
          Try with a key
        </a>
      </>
    ),
  },
  issuer: {
    label: 'Issuer',
    who: quantumIssuer ? 'approves payments' : `issuer of ${run.asset}`, // with ML-DSA another account issues the asset
    icon: <Bank aria-hidden />,
    says: (
      <>
        {`The issuer reads every amount and must sign every payment before the contract accepts it. In this run it approved them with ${issuerSignature}.`}
        {quantumIssuer && (
          <>
            {' '}
            <a href="#/how" className="whitespace-nowrap text-accent underline">
              See the limits
            </a>
          </>
        )}
      </>
    ),
  },
};

function RoleSwitch({ role, onChange }: { role: Role; onChange: (r: Role) => void }) {
  return (
    <fieldset className="rounded-lg border border-line bg-sunken p-1.5">
      <legend className="sr-only">Read the payments as</legend>
      <div className="grid grid-cols-2 gap-1 md:grid-cols-4">
        {ROLES.map((r) => (
          <label
            key={r}
            className={cn(
              'cursor-pointer rounded-[8px] border px-3.5 py-2.5 transition-[background-color,border-color,box-shadow,color] duration-200 ease-settle sm:px-4',
              'has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-1 has-[:focus-visible]:outline-focus',
              r === role ? 'border-line bg-raised shadow-1' : 'border-transparent text-ink-2 hover:bg-surface/60',
            )}
          >
            <input type="radio" name="reader" value={r} checked={r === role} onChange={() => onChange(r)} className="sr-only" />
            <span className="flex items-center gap-2">
              <span className={cn('text-md leading-none', r === role ? 'text-accent' : 'text-ink-3')}>{ROLE[r].icon}</span>
              <span className={cn('text-base font-semibold', r === role && 'text-ink')}>{ROLE[r].label}</span>
              <span className="ml-auto hidden truncate text-xs text-ink-3 lg:block">{ROLE[r].who}</span>
            </span>
            <span className="mt-0.5 block text-sm tabular text-ink-2">
              reads {readable(run, r)} of {run.accepted.length} amounts
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}

function Amount({ payment, role, animate }: { payment: Accepted; role: Role; animate: boolean }) {
  const { amount, why } = reading(run, payment, role);
  // The key remounts the cell only when what can be read changes, so only those cells move.
  return (
    <span key={amount ?? 'encrypted'} className={cn('inline-block', animate && 'reveal')}>
      {amount === null ? (
        <span className="inline-flex items-center gap-2">
          <span aria-hidden className="hidden font-mono text-xs text-ink-3 sm:inline" title="Start of the encrypted bytes on the ledger">
            {cipherPreview(payment)}…
          </span>
          <UnknownValue kind="encrypted" reason={why} />
        </span>
      ) : (
        <span className="whitespace-nowrap text-md font-medium tabular text-ink">
          {amount} <span className="text-sm font-normal text-ink-3">{run.asset}</span>
        </span>
      )}
    </span>
  );
}

const td = 'px-4 align-middle';

function AcceptedRow({ p, role, animate }: { p: Accepted; role: Role; animate: boolean }) {
  const { why } = reading(run, p, role);
  const named = p.auditor ? nameOf(p.auditor) : null;
  return (
    <tr className="border-t border-line transition-colors duration-[120ms] ease-settle hover:bg-sunken/60">
      <td className={cn(td, 'py-2.5')}>
        <Parties from={p.from} to={p.to} />
        <span className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-0.5 text-xs text-ink-2 md:hidden">
          <span>{named ? `Names ${named}` : 'Names no auditor'}</span>
          <TxLink hash={p.tx} />
        </span>
      </td>
      <td className={cn(td, 'h-11 text-right')}>
        <Amount payment={p} role={role} animate={animate} />
      </td>
      <td className={cn(td, 'hidden whitespace-nowrap md:table-cell', named ? 'text-ink' : 'text-ink-3')} title={p.auditor ?? undefined}>
        {named ?? 'none'}
      </td>
      <td className={cn(td, 'hidden text-ink-2 md:table-cell')}>{why}</td>
      <td className={cn(td, 'hidden xl:table-cell')}>
        <When time={p.time} ledger={p.ledger} />
      </td>
      <td className={cn(td, 'hidden text-right md:table-cell')}>
        <TxLink hash={p.tx} />
      </td>
    </tr>
  );
}

function RefusedRow({ r }: { r: Refused }) {
  return (
    <tr className="border-t border-line transition-colors duration-[120ms] ease-settle hover:bg-sunken/60">
      <td className={cn(td, 'hidden py-2 md:table-cell')}>
        <Parties from={r.from} to={r.to} muted />
      </td>
      <td colSpan={2} className={cn(td, 'py-2 text-ink')}>
        {r.why}
        <span className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-0.5 text-xs text-ink-2 md:hidden">
          <Parties from={r.from} to={r.to} muted />
          <span className="font-mono">{r.error}</span>
          <TxLink hash={r.tx} />
        </span>
      </td>
      <td className={cn(td, 'hidden font-mono text-xs text-ink-2 md:table-cell')} title={r.code}>
        {r.error.split(/(?<=[a-z])(?=[A-Z])/).map((part, i) => (
          <Fragment key={i}>
            {i > 0 && <wbr />}
            {part}
          </Fragment>
        ))}
      </td>
      <td className={cn(td, 'hidden xl:table-cell')}>
        <When time={r.time} ledger={r.ledger} />
      </td>
      <td className={cn(td, 'hidden text-right md:table-cell')}>
        <TxLink hash={r.tx} />
      </td>
    </tr>
  );
}

function Head({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <th scope="col" className={cn('px-4 py-1.5 text-xs font-medium whitespace-nowrap text-ink-2', className)}>
      {children}
    </th>
  );
}

function Group({ children }: { children: ReactNode }) {
  return (
    <tr className="border-t border-line bg-sunken/50">
      <th scope="rowgroup" colSpan={6} className="px-4 py-1.5 text-left text-xs font-medium text-ink-2">
        {children}
      </th>
    </tr>
  );
}

export function Payments() {
  const [role, setRole] = useState<Role>('public');
  const switched = useRef(false);
  const live = useLive();
  const change = (r: Role) => {
    switched.current = true;
    setRole(r);
  };
  return (
    <>
      <div className="mb-5 flex items-end justify-between gap-6">
        <h1 className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">
          Encrypt the amount from the public. <br className="hidden sm:block" />
          Choose which auditor can open each payment.
        </h1>
        <a
          href="#/open"
          className="hidden h-8 shrink-0 items-center rounded-sm bg-accent px-3 text-sm font-medium text-ink-inverse inset-shadow-highlight transition-[filter,transform] duration-[120ms] ease-settle hover:brightness-110 active:translate-y-px md:inline-flex"
        >
          Open as auditor
        </a>
      </div>

      <RoleSwitch role={role} onChange={change} />

      <div className="mt-3 overflow-hidden rounded-md border border-line bg-surface">
        <div className="flex flex-col gap-2.5 px-4 py-2.5 lg:flex-row lg:items-center lg:justify-between lg:gap-6">
          <p aria-live="polite" className="text-sm text-ink lg:min-h-10 lg:content-center">
            {ROLE[role].says}
          </p>
          <div className="flex shrink-0 flex-wrap items-center gap-2">
            <ProvenanceChip {...recorded()} />
            <LiveButton live={live} />
          </div>
        </div>
        <LiveNote state={live.state} />
        <table className="w-full border-collapse text-sm md:table-fixed">
          <caption className="sr-only">Payments of the recorded testnet run, read as: {ROLE[role].label}</caption>
          <thead className="bg-sunken text-left">
            <tr className="border-t border-line">
              <Head className="md:w-[14%]">Payment</Head>
              <Head className="text-right md:w-[21%]">Amount</Head>
              <Head className="hidden md:table-cell md:w-[13%]">Auditor named</Head>
              <Head className="hidden md:table-cell md:w-[20%]">Why</Head>
              <Head className="hidden xl:table-cell xl:w-[17.5%]">Time and ledger</Head>
              <Head className="hidden text-right md:table-cell md:w-[14.5%]">Transaction</Head>
            </tr>
          </thead>
          <tbody>
            <Group>Accepted by the contract.</Group>
            {run.accepted.map((p) => (
              <AcceptedRow key={p.tx} p={p} role={role} animate={switched.current} />
            ))}
          </tbody>
          <tbody>
            <Group>Refused by the contract. No amount moved.</Group>
            {run.refused.map((r) => (
              <RefusedRow key={r.tx} r={r} />
            ))}
          </tbody>
          {role === 'issuer' && run.notSubmitted.length > 0 && (
            <tbody>
              <Group>Refused by the issuer before signing. Never sent to the network.</Group>
              {run.notSubmitted.map((n) => (
                <tr key={n.what} className="border-t border-line">
                  <td colSpan={6} className={cn(td, 'py-2 text-ink')}>
                    {n.what}. <span className="text-ink-2">{n.why}</span>
                  </td>
                </tr>
              ))}
            </tbody>
          )}
        </table>
        <p className="border-t border-line px-4 py-2.5 text-xs text-ink-3">
          Amounts in the payer, auditor and issuer views are what each party decrypted during the recorded run. This page shows the recording; it did not decrypt them.
        </p>
      </div>
    </>
  );
}
