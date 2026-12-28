// SPDX-License-Identifier: Apache-2.0
import type { ReactNode } from 'react';
import { ArrowRight, ArrowSquareOut } from '@phosphor-icons/react';
import type { Accepted } from '../model/data';
import { explorerTx, live, nameOf } from '../run';
import { useSession } from '../session';
import { cn, formatLedger, truncateMiddle } from '../ui/kit';

export function Section({ title, lede, children }: { title: string; lede?: ReactNode; children: ReactNode }) {
  return (
    <section className="mt-9 border-t border-line pt-7">
      <h2 className="text-lg font-semibold tracking-tight text-ink">{title}</h2>
      {lede && <p className="mt-1 max-w-prose text-sm text-ink-2">{lede}</p>}
      <div className="mt-4">{children}</div>
    </section>
  );
}

/** Transaction on stellar.expert. */
export function TxLink({ hash, className }: { hash: string; className?: string }) {
  return (
    <a
      href={explorerTx(hash)}
      target="_blank"
      rel="noreferrer noopener"
      title={`${hash} (opens stellar.expert)`}
      className={cn('inline-flex items-center gap-1 whitespace-nowrap font-mono text-xs text-accent underline-offset-2 hover:underline', className)}
    >
      <span aria-hidden>{truncateMiddle(hash, 6, 4)}</span>
      <span className="sr-only">Transaction {hash} on stellar.expert, opens a new tab</span>
      <ArrowSquareOut aria-hidden className="size-3.5 shrink-0" />
    </a>
  );
}

/** "alice → bob", with the addresses in the tooltip. */
export function Parties({ from, to, muted }: { from: string; to: string; muted?: boolean }) {
  return (
    <span className={cn('inline-flex items-center gap-1.5 whitespace-nowrap', muted ? 'text-ink-2' : 'font-medium text-ink')}>
      <span title={from}>{nameOf(from)}</span>
      <ArrowRight aria-hidden className="size-3 text-ink-3" />
      <span className="sr-only">to</span>
      <span title={to}>{nameOf(to)}</span>
    </span>
  );
}

export function When({ time, ledger }: { time: string; ledger: number }) {
  return (
    <span className="whitespace-nowrap tabular text-ink-2" title={`${time}, ledger ${formatLedger(ledger)}`}>
      {time.slice(11, 16)} UTC
      <span className="ml-2 text-xs text-ink-3">{formatLedger(ledger)}</span>
    </span>
  );
}

/** Marks a payment that was made through this page, not in the recorded run. */
export function SessionTag() {
  return <span className="whitespace-nowrap rounded-xs border border-line bg-sunken px-1.5 py-px text-xs text-ink-2">This session</span>;
}

/** Says that the session's payments are missing from a list, and why. Nothing without a live build. */
export function SessionGap() {
  const { link, said } = useSession();
  if (!live || link === 'ready' || link === 'loading') return null;
  return (
    <p role="status" className="border-t border-line bg-serious-wash px-4 py-2.5 text-sm text-ink">
      {link === 'other-run' ? 'Another demo is running now. Reload the page to see its payments.' : `${said ? 'The session of the demo cannot be read' : 'The demo on your computer does not answer'}, so payments of this session may be missing here.`}
    </p>
  );
}

/** The start of the bytes on the ledger. */
export const cipherPreview = (p: Accepted) => p.ciphertexts.slice(0, 8);
