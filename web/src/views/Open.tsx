// SPDX-License-Identifier: Apache-2.0
// Open payments with an auditor's key, in this page. The key is never put in React state: it goes
// from the file or the field into one byte array, into the Wasm module, and is overwritten.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { CheckCircle, FolderOpen, LockKey, MinusCircle, Prohibit } from '@phosphor-icons/react';
import wasmUrl from 'virtual:ce-web-url';
import { openedCsv } from '../model/csv';
import { tidyAmount, type AppData } from '../model/data';
import { parseKey } from '../model/key';
import { STATUS_TEXT, formatUnits, openAll, type CeWeb, type OpenResult, type OpenStatus } from '../model/open';
import { nameOf, recorded, run } from '../run';
import { forgetOpened, rememberOpened, useData } from '../session';
import { Button, EmptyState, ProvenanceChip, UnknownValue, cn, truncateMiddle } from '../ui/kit';
import { Parties, SessionGap, SessionTag, TxLink, cipherPreview } from './common';

/** What the page remembers after opening: never the key. */
interface Opened {
  address: string | null;
  otherContract: string | null;
  results: OpenResult[];
  /** The list that the key was tried on; a payment made later is not in it. */
  data: AppData;
}

let module: Promise<CeWeb> | null = null;
function ceWeb(): Promise<CeWeb> {
  module ??= WebAssembly.instantiateStreaming(fetch(wasmUrl), {}).then(
    (m) => m.instance.exports as unknown as CeWeb,
    () => {
      throw new Error('The part of this page that decrypts did not load. Reload the page and try again.');
    },
  );
  module.catch(() => (module = null)); // a failed load can be tried again
  return module;
}

const ICON: Record<OpenStatus, ReactNode> = {
  opened: <CheckCircle weight="fill" className="text-good" aria-hidden />,
  'another-auditor': <Prohibit className="text-ink-3" aria-hidden />,
  'no-auditor': <MinusCircle className="text-ink-3" aria-hidden />,
  'not-this-key': <LockKey className="text-serious-ink" aria-hidden />,
};
const NOT_THIS_KEY = 'Either the key is wrong, or a part of the amount is out of range. The page cannot tell which.';

function saveCsv(data: AppData, results: OpenResult[]): void {
  const url = URL.createObjectURL(new Blob([openedCsv(data, results)], { type: 'text/csv;charset=utf-8' }));
  const a = document.createElement('a');
  a.href = url;
  a.download = 'opened-payments.csv';
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function whose(o: Opened): string {
  const named = [...new Set(o.data.accepted.flatMap((p) => (p.auditor ? [p.auditor] : [])))];
  if (o.address === null) return 'Address not known: a pasted key does not say whose it is.';
  const who = run.names[o.address] ? `${nameOf(o.address)} (${truncateMiddle(o.address)})` : truncateMiddle(o.address);
  return named.includes(o.address) ? `The key file says it is for ${who}, the auditor named on a payment below.` : `The key file says it is for ${who}. No payment below names this auditor.`;
}

/** "one payment opens", from the payments that name this auditor. */
function wouldOpen(data: AppData, name: string): string {
  const n = data.accepted.filter((p) => p.auditor && nameOf(p.auditor) === name).length;
  return n === 0 ? 'no payment opens' : n === 1 ? 'one payment opens' : `${n} payments open`;
}

function Results({ opened, onClear }: { opened: Opened; onClear: () => void }) {
  const { data } = opened;
  const session = data.accepted.some((p) => p.session);
  const count = opened.results.filter((r) => r.status === 'opened').length;
  return (
    <div className="overflow-hidden rounded-md border border-line bg-surface">
      <div className="flex flex-col justify-between gap-x-6 gap-y-3 px-4 py-3 md:flex-row md:items-start">
        <div role="status" className="min-w-0">
          <h2 className="text-base font-semibold text-ink">
            {count} of {opened.results.length} payments opened
          </h2>
          <p className="text-sm text-ink-2">{whose(opened)}</p>
        </div>
        <div className="flex shrink-0 gap-2">
          {count > 0 && <Button onClick={() => saveCsv(data, opened.results)}>Export CSV</Button>}
          <Button onClick={onClear}>Clear</Button>
        </div>
      </div>
      {opened.otherContract && (
        <p className="border-t border-line bg-serious-wash px-4 py-2.5 text-sm text-ink">
          This key file was made for another contract ({truncateMiddle(opened.otherContract)}). Payments on this page are from {truncateMiddle(run.contract)}.
        </p>
      )}
      <table className="w-full border-collapse text-sm">
        <caption className="sr-only">What this key opens</caption>
        <thead className="bg-sunken text-left text-xs text-ink-2">
          <tr className="border-t border-line">
            <th scope="col" className="px-4 py-1.5 font-medium">Payment</th>
            <th scope="col" className="px-4 py-1.5 text-right font-medium">Amount</th>
            <th scope="col" className="hidden px-4 py-1.5 font-medium md:table-cell">Result</th>
            <th scope="col" className="hidden px-4 py-1.5 text-right font-medium md:table-cell">Transaction</th>
          </tr>
        </thead>
        <tbody>
          {data.accepted.map((p) => {
            const r = opened.results.find((x) => x.tx === p.tx)!;
            const status = (
              <span className="inline-flex items-center gap-1.5" title={r.status === 'not-this-key' ? NOT_THIS_KEY : undefined}>
                <span className="text-base leading-none">{ICON[r.status]}</span>
                {STATUS_TEXT[r.status]}
              </span>
            );
            return (
              <tr key={p.tx} className="border-t border-line">
                <td className="px-4 py-3 align-middle">
                  <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                    <Parties from={p.from} to={p.to} />
                    {p.session && <SessionTag />}
                  </span>
                  <span className="mt-1 flex flex-col gap-0.5 text-xs text-ink-2 md:hidden">
                    {status}
                    <TxLink hash={p.tx} />
                  </span>
                </td>
                <td className="px-4 py-3 text-right align-middle">
                  {r.amount !== null ? (
                    <span className="reveal inline-block whitespace-nowrap text-md font-medium tabular text-ink">
                      {tidyAmount(formatUnits(r.amount))} <span className="text-sm font-normal text-ink-3">{run.asset}</span>
                    </span>
                  ) : (
                    <span className="inline-flex items-center gap-2">
                      <span aria-hidden className="hidden font-mono text-xs text-ink-3 sm:inline">{cipherPreview(p)}…</span>
                      <UnknownValue kind="encrypted" reason={STATUS_TEXT[r.status]} />
                    </span>
                  )}
                </td>
                <td className="hidden px-4 py-3 align-middle text-ink md:table-cell">{status}</td>
                <td className="hidden px-4 py-3 text-right align-middle md:table-cell">
                  <TxLink hash={p.tx} />
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <div className="flex flex-col gap-2 border-t border-line px-4 py-2.5 text-xs text-ink-3">
        <p className="max-w-prose">
          {opened.results.some((r) => r.status === 'not-this-key') ? `${NOT_THIS_KEY} ` : ''}
          {count > 0 ? 'This page decrypted the amount from the encrypted bytes.' : 'This page tried the key on the encrypted bytes.'} It did not keep the key.
        </p>
        <ProvenanceChip {...recorded(undefined, `The encrypted bytes come from the recorded run${session ? ' and from this session' : ''}; this page decrypted them.`)} className="self-start" />
      </div>
    </div>
  );
}

export function Open() {
  const data = useData();
  const [opened, setOpened] = useState<Opened | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [over, setOver] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  const picker = useRef<HTMLInputElement>(null);
  const attempt = useRef(0); // a newer attempt, or Clear, makes an older one that is still loading irrelevant

  const clear = () => {
    attempt.current++;
    if (field.current) field.current.value = '';
    if (picker.current) picker.current.value = '';
    setOpened(null);
    setError(null);
    forgetOpened();
  };
  useEffect(() => {
    window.addEventListener('pagehide', clear); // also when the page is kept for the back button
    // A key file dropped beside the box must not be opened by the browser as a page.
    const ignore = (e: DragEvent) => e.preventDefault();
    window.addEventListener('dragover', ignore);
    window.addEventListener('drop', ignore);
    return () => {
      window.removeEventListener('pagehide', clear);
      window.removeEventListener('dragover', ignore);
      window.removeEventListener('drop', ignore);
    };
  }, []);

  async function use(text: string) {
    clear();
    const parsed = parseKey(text);
    if (!parsed.ok) {
      setError(parsed.error);
      return;
    }
    const { key } = parsed;
    const mine = attempt.current;
    try {
      const ce = await ceWeb();
      if (mine !== attempt.current) return;
      const results = openAll(ce, key, data.accepted);
      const mineHere = new Set(data.accepted.flatMap((p) => (p.session ? [p.tx] : [])));
      rememberOpened(new Map(results.flatMap((r) => (r.amount !== null && mineHere.has(r.tx) ? [[r.tx, tidyAmount(formatUnits(r.amount))] as const] : []))));
      setOpened({ address: key.address, otherContract: key.contract !== null && key.contract !== run.contract ? key.contract : null, results, data });
    } catch (e) {
      if (mine === attempt.current) setError(e instanceof Error ? e.message : 'The browser module failed.');
    } finally {
      key.secret.fill(0);
    }
  }
  async function useFile(file: File | undefined) {
    if (!file) return;
    if (file.size > 4096) {
      clear();
      setError('This file is too large to be an auditor key file.');
      return;
    }
    await use(await file.text());
  }
  const usePasted = () => void use(field.current?.value ?? '');

  return (
    <>
      <div className="mb-6 max-w-prose">
        <h1 className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">Open as auditor</h1>
        <p className="mt-2 text-md text-ink-2">Load an auditor&rsquo;s key. This page then decrypts the payments that name that auditor, on this computer.</p>
      </div>

      <div className="mb-5 overflow-hidden rounded-md empty:hidden">
        <SessionGap />
      </div>

      <div className="grid items-start gap-5 lg:grid-cols-[19rem_minmax(0,1fr)]">
        <div className="flex flex-col gap-5">
          <div
            onDragOver={(e) => {
              e.preventDefault();
              setOver(true);
            }}
            onDragLeave={() => setOver(false)}
            onDrop={(e) => {
              e.preventDefault();
              setOver(false);
              void useFile(e.dataTransfer.files[0]);
            }}
            className={cn('rounded-md border border-dashed p-4 transition-colors duration-[120ms] ease-settle', over ? 'border-accent bg-accent-wash' : 'border-line-strong bg-surface')}
          >
            <input ref={picker} id="key-file" type="file" accept=".json,application/json" className="sr-only" tabIndex={-1} aria-label="Auditor key file" onChange={(e) => void useFile(e.target.files?.[0])} />
            <Button variant="primary" onClick={() => picker.current?.click()}>
              <FolderOpen aria-hidden className="text-base" />
              Choose key file
            </Button>
            <p className="mt-2 text-sm text-ink-2">or drop the file here</p>
          </div>
          <div>
            <label htmlFor="key-text" className="text-sm font-medium text-ink">
              Or paste a key
            </label>
            <div className="mt-1.5 flex gap-2">
              <input
                ref={field}
                id="key-text"
                type="password"
                autoComplete="off"
                spellCheck={false}
                data-1p-ignore=""
                data-lpignore="true"
                data-bwignore=""
                aria-describedby="key-help"
                onKeyDown={(e) => {
                  if (e.key === 'Enter') usePasted();
                }}
                className="h-8 min-w-0 flex-1 rounded-sm border border-line-strong bg-surface px-2.5 font-mono text-sm text-ink"
              />
              <Button onClick={usePasted}>Open</Button>
            </div>
            <p id="key-help" className="mt-2 text-xs text-ink-3">
              The page uses the key once, in memory, and does not keep it. It is not stored, sent or logged.
            </p>
          </div>
          {error && (
            <p role="alert" className="rounded-md border border-critical-ring bg-critical-wash px-3.5 py-2.5 text-sm text-ink">
              {error}
            </p>
          )}
        </div>

        {opened ? (
          <Results
            opened={opened}
            onClear={() => {
              clear();
              field.current?.focus(); // the button that had the focus is gone
            }}
          />
        ) : (
          <EmptyState icon={<LockKey weight="light" />} title="No key loaded">
            {run.demoKeys ? (
              <p>
                The run shown here wrote two keys into the folder <code className="font-mono text-xs text-ink">.demo-keys</code>. Load{' '}
                <code className="whitespace-nowrap font-mono text-xs text-ink">auditor-1.json</code> and {wouldOpen(data, 'auditor 1')}. Load{' '}
                <code className="whitespace-nowrap font-mono text-xs text-ink">auditor-2.json</code> and {wouldOpen(data, 'auditor 2')}.
              </p>
            ) : (
              <p>
                The keys of this recorded run were discarded, so nobody can open these payments here. Run <code className="font-mono text-xs text-ink">pnpm demo</code> in
                the repository: it makes new payments on testnet and gives you both auditors&rsquo; keys.
              </p>
            )}
          </EmptyState>
        )}
      </div>
    </>
  );
}
