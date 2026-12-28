// SPDX-License-Identifier: Apache-2.0
import type { ReactNode } from 'react';
import type { Cost } from '../model/data';
import { formatUnits } from '../model/open';
import { explorerContract, issuerSignature, quantumIssuer, recorded, run } from '../run';
import { DataTable, GateNotice, ProvenanceChip, UnknownValue, formatLedger, truncateMiddle } from '../ui/kit';
import { Section, TxLink } from './common';

const STEPS: [string, string][] = [
  ['The payer allows an auditor', 'The auditor registers a public key with the contract. The payer then allows that auditor, by name, on the ledger.'],
  ['The payer encrypts one amount several times', 'One copy each for the payer, the receiver and the issuer, and one for the auditor if the payment names one.'],
  ['The issuer checks and signs', `The issuer decrypts its copy, checks the amount against its own records, and signs this exact payment. In this run it used ${issuerSignature}.`],
  ['The contract checks', 'It verifies a proof that all copies hold the same amount, that the payer allowed the auditor, and that the issuer signed. Otherwise it refuses.'],
  ['The auditor opens', 'The encrypted copies are in the contract event. The auditor decrypts on its own computer; nobody has to be asked.'],
];

const READS: { data: string; cells: [string, string, string, string, string] }[] = [
  { data: 'Who paid whom', cells: ['yes', 'yes', 'yes', 'yes', 'yes'] },
  { data: 'Which auditor is named', cells: ['yes', 'yes', 'yes', 'yes', 'yes'] },
  { data: 'Amount of a payment', cells: ['no', 'sent', 'received', 'if named', 'all'] },
  { data: 'Amount wrapped or unwrapped', cells: ['yes', 'yes', 'yes', 'yes', 'yes'] },
  { data: 'Balance', cells: ['no', 'own', 'own', 'no', 'all'] },
];

const LIMITS: [string, string][] = [
  ['The issuer sees every amount.', 'The issuer could also sign a payment that it should refuse. The proof does not cover the size of the amount or the balance.'],
  ['The payer chooses the auditor.', 'This is disclosure by the payer. It is not supervision: a payer can also name no auditor.'],
  ['Money going in and out is public.', 'Wrapping and unwrapping tokens show their amounts. Only payments between registered accounts are encrypted.'],
  ['The auditor named is public.', 'So are the payer, the receiver and the time.'],
  ['Revoking affects future payments only.', 'It does not take back past payments that named the auditor.'],
  ['Unaudited, and testnet only.', 'No outside cryptographer has reviewed it. Do not hold value with it.'],
];

/** Shown when the issuer approved with ML-DSA: what that signature does not cover. */
const QUANTUM_LIMITS: [string, string][] = [
  ["Only the issuer's approval is quantum-resistant.", 'The amounts use elliptic-curve encryption, so a future quantum computer could read recorded ones. Payer, auditor and admin accounts, the account that issues DUSD, transaction fees and the network itself still use ed25519.'],
  ['The ML-DSA parts are unaudited too.', "The issuer's smart account and the contract that checks its signature come from pq-kit. Neither pq-kit nor this kit has been audited."],
];

const COSTS: { what: string; cost: Cost }[] = [
  { what: 'No auditor', cost: run.costs.without },
  { what: 'One auditor', cost: run.costs.with },
];

const ratio = (pick: (c: Cost) => number | null): string | null => {
  const a = pick(run.costs.without);
  const b = pick(run.costs.with);
  return a === null || b === null ? null : `${Math.round((b / a - 1) * 100)}%`;
};

function Added({ children, pick }: { children: ReactNode; pick: (c: Cost) => number | null }) {
  const r = ratio(pick);
  return r === null ? null : (
    <span className="whitespace-nowrap">
      {r} more {children}
    </span>
  );
}

function ContractLink({ id }: { id: string }) {
  return (
    <a href={explorerContract(id)} target="_blank" rel="noreferrer noopener" title={id} className="font-mono text-xs text-accent underline-offset-2 hover:underline">
      {truncateMiddle(id, 8, 6)}
    </a>
  );
}

export function How() {
  const measured = run.costs.without.instructions !== null && run.costs.with.instructions !== null;
  return (
    <>
      <div className="mb-6 max-w-prose">
        <h1 className="text-xl font-semibold tracking-tight text-ink sm:text-2xl">How it works, and its limits</h1>
        <p className="mt-2 text-md text-ink-2">The amount is encrypted for the parties that may read it, and the contract checks that every copy is the same.</p>
      </div>
      <GateNotice title="Amounts hidden from the public; issuer-visible; not zero-knowledge." reference="Gate G-ZK (sigma proofs), docs/GATES.md">
        The issuer reads every amount and signs every payment. Use testnet tokens only.
      </GateNotice>

      <Section title="One payment, step by step">
        <ol className="max-w-3xl">
          {STEPS.map(([title, text], i) => (
            <li key={title} className="grid grid-cols-[2rem_minmax(0,1fr)] border-t border-line py-3 first:border-t-0 first:pt-0 md:grid-cols-[2rem_17rem_minmax(0,1fr)] md:gap-x-4">
              <span aria-hidden className="font-mono text-sm text-ink-3">
                {i + 1}
              </span>
              <span className="text-sm font-medium text-ink">{title}</span>
              <span className="col-start-2 text-sm text-ink-2 md:col-start-3">{text}</span>
            </li>
          ))}
        </ol>
      </Section>

      <Section title="Sending one yourself">
        <p className="max-w-prose text-sm text-ink-2">
          Under{' '}
          <a href="#/send" className="text-accent underline">
            Send a payment
          </a>{' '}
          you can take these steps yourself on testnet, with test money and throwaway accounts. It needs <code className="font-mono text-xs text-ink">pnpm demo</code> running on your own computer.
          That program holds the keys and signs; this page only tells it the amount and the auditor.
        </p>
      </Section>

      <Section title="Who can read what">
        <p className="mb-2 text-xs text-ink-3 sm:hidden">Scroll the table sideways to see every reader.</p>
        <div className="overflow-x-auto rounded-md border border-line bg-surface" tabIndex={0} role="region" aria-label="Who can read what">
          <table className="w-full min-w-[36rem] border-collapse text-sm">
            <thead className="bg-sunken text-left text-xs text-ink-2">
              <tr>
                {['On the ledger', 'Public', 'Payer', 'Receiver', 'Auditor', 'Issuer'].map((h) => (
                  <th key={h} scope="col" className="px-4 py-2 font-medium">
                    {h}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {READS.map((r) => (
                <tr key={r.data} className="border-t border-line">
                  <th scope="row" className="px-4 py-2.5 text-left font-medium text-ink">
                    {r.data}
                  </th>
                  {r.cells.map((c, i) => (
                    <td key={i} className={c === 'no' ? 'px-4 py-2.5 text-ink-3' : 'px-4 py-2.5 text-ink'}>
                      {c}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>

      <Section
        title="What an auditor adds to the cost"
        lede={
          measured ? (
            <>
              Compared with the payment that names no auditor: <Added pick={(c) => c.instructions}>instructions</Added>,{' '}
              <Added pick={(c) => c.txBytes}>bytes</Added> and <Added pick={(c) => Number(c.feeStroops)}>in fees</Added>.
            </>
          ) : (
            'One payment of each kind, from the same run.'
          )
        }
      >
        <DataTable
          dense
          caption="Two payments of the recorded run"
          meta={<ProvenanceChip {...recorded(undefined, 'Instructions from the RPC diagnostic events; fee as charged on the ledger.')} />}
          rows={COSTS}
          rowKey={(r) => r.what}
          columns={[
            { key: 'what', header: 'Payment names', cell: (r) => r.what },
            { key: 'cpu', header: 'Instructions', numeric: true, cell: (r) => (r.cost.instructions === null ? <UnknownValue reason="The RPC did not return diagnostic events for this transaction." /> : formatLedger(r.cost.instructions)) },
            { key: 'bytes', header: 'Transaction size', numeric: true, cell: (r) => `${formatLedger(r.cost.txBytes)} bytes` },
            { key: 'fee', header: 'Fee charged', numeric: true, cell: (r) => `${formatUnits(BigInt(r.cost.feeStroops))} XLM` },
            { key: 'tx', header: 'Transaction', align: 'right', hideOnMobile: true, cell: (r) => <TxLink hash={r.cost.tx} /> },
          ]}
        />
      </Section>

      <Section title="Limits">
        <dl className="max-w-3xl">
          {[...(quantumIssuer ? QUANTUM_LIMITS : []), ...LIMITS].map(([title, text]) => (
            <div key={title} className="grid gap-x-4 gap-y-0.5 border-t border-line py-3 text-sm first:border-t-0 first:pt-0 md:grid-cols-[19rem_minmax(0,1fr)]">
              <dt className="font-medium text-ink">{title}</dt>
              <dd className="text-ink-2">{text}</dd>
            </div>
          ))}
        </dl>
        <p className="mt-5 text-sm text-ink-2">
          Contract <ContractLink id={run.contract} /> on Stellar testnet.
          {run.approval.verifier && (
            <>
              {' '}
              The issuer approves from the smart account <ContractLink id={run.approval.account} />, which asks the verifier contract <ContractLink id={run.approval.verifier} /> to check its ML-DSA signature.
            </>
          )}
        </p>
      </Section>
    </>
  );
}
