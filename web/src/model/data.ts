// SPDX-License-Identifier: Apache-2.0
// Turns a testnet run file into what the page shows. Runs once, at build time (vite.config.ts).
// Every amount keeps the party that decrypted it during the run. Nothing is typed in by hand; a run
// file that does not hold what the page needs stops the build.

export type Role = 'public' | 'payer' | 'auditor' | 'issuer';

export interface Accepted {
  tx: string;
  ledger: number;
  time: string;
  from: string;
  to: string;
  /** Address of the auditor named on the payment. Public. */
  auditor: string | null;
  /** Hex, from the contract's event. */
  ciphertexts: string;
  /** The event value as recorded, base64 XDR; compared with testnet by model/live.ts. */
  eventXdr: string;
  /**
   * Decrypted during the recorded run, by the party named. Null: that party did not open it. For a
   * payment of this session see withSession (model/session.ts).
   */
  opened: { payer: string; auditor: string | null; issuer: string };
  /** Made through this page, not part of the recorded run. */
  session?: true;
}

export interface Refused {
  tx: string;
  ledger: number;
  time: string;
  from: string;
  to: string;
  why: string;
  error: string;
  /** As the network reports it, e.g. `Error(Contract, #602)`; with its cause when the issuer's smart account refused. */
  code: string;
  session?: true;
}

/** The signature with which the issuer approved registrations, payments and unwraps. */
export interface Approval {
  signature: 'ed25519' | 'ML-DSA-65';
  account: string;
  /** The contract that checks an ML-DSA signature. */
  verifier: string | null;
}

export interface NotSubmitted {
  what: string;
  why: string;
  session?: true;
}

export interface Cost {
  tx: string;
  ledger: number;
  instructions: number | null;
  txBytes: number;
  feeStroops: string;
}

export interface AppData {
  contract: string;
  asset: string;
  startedAt: string;
  finalLedger: number;
  /** The run wrote its two auditor keys to files that can be loaded in the page. */
  demoKeys: boolean;
  approval: Approval;
  /** Address to name: alice, bob, mallory, auditor 1, auditor 2. */
  names: Record<string, string>;
  payer: string;
  /** The auditor named by the audited payment. */
  auditor: string;
  accepted: Accepted[];
  refused: Refused[];
  notSubmitted: NotSubmitted[];
  costs: { without: Cost; with: Cost };
}

interface RawTx {
  label: string;
  hash: string;
  ledger: number;
  created_at: string;
  expected_rejection?: string;
  rejection_cause?: string;
}
interface RawCost {
  tx: string;
  ledger: number;
  actual_cpu_instructions: number | null;
  tx_size_bytes: number;
  fee_charged_stroops: string;
}
/** The parts of `sik-ce/testnet-run/v2` that the page reads (packages/engine-testnet/run.ts). */
export interface RawRun {
  schema: string;
  provenance: { started_at: string; final_ledger: number; demo_auditor_keys_written?: boolean };
  contract: string;
  asset: { code: string; decimals: number };
  /** Missing in older recordings: the issuer then signed with ed25519. */
  issuer_approval?: { signature: string; account: string; verifier?: string };
  parties: Record<string, { account: string }>;
  transactions: RawTx[];
  issuer_log: { decision: string; step: string; decrypted_amount?: string | null; shadow_balance?: string; tx?: string | null }[];
  holder_log: { holder: string; step: string; decrypted_amount?: string | null }[];
  auditor_log: { event: { tx: string }; auditor_1: { opened: boolean; amount: string | null } };
  costs: { transfer_without_auditor: RawCost; transfer_with_auditor: RawCost };
  events: { tx: string; ledger: number; topics: string[]; value_xdr: string; value: unknown }[];
}

/**
 * Plain words for each refusal, by the runner's label. The two labels of the replaced proof mean the
 * same transaction: only the proof was replaced, the ciphertexts stayed those of the right payment.
 */
const REFUSALS: Record<string, { why: string; from?: string }> = {
  'transfer without issuer co-signature': { why: 'The issuer did not sign it.' },
  'one proof bit flipped after the issuer signed': { why: 'Proof changed after the issuer signed.' },
  'replay of an already-applied payload': { why: 'This payment was already made.' },
  'transfer from an unregistered account': { why: 'mallory never registered.', from: 'mallory' },
  'payment naming an auditor without a grant': { why: 'Names an auditor not allowed yet.' },
  "proof made for another auditor's key": { why: 'The proof is from another payment.' },
  "proof taken from another payload (made for auditor_2's key)": { why: 'The proof is from another payment.' },
  'auditor swapped after the issuer signed': { why: 'Auditor swapped after the issuer signed.' },
  'payment naming a revoked auditor': { why: 'The auditor it names was revoked.' },
  'approved with another ML-DSA key': { why: "Signed with a key that is not the issuer's." },
  "one bit of the issuer's ML-DSA signature flipped": { why: "One bit of the issuer's signature was changed." },
  "issuer's ML-DSA signature taken from another payment": { why: "The issuer's signature is from another payment." },
  'approved with an ed25519 key': { why: 'Signed with ed25519 instead of ML-DSA.' },
};

const fail = (what: string): never => {
  throw new Error(`run file: ${what}`);
};

/** "250.5000000" -> "250.5", "1000.0000000" -> "1,000". */
export function tidyAmount(a: string): string {
  const [whole = '0', fraction = ''] = a.split('.');
  const f = fraction.replace(/0+$/, '');
  return whole.replace(/\B(?=(\d{3})+$)/g, ',') + (f ? `.${f}` : '');
}

/** `Error(Contract, #602) AuditorNotGranted` -> `AuditorNotGranted`; a host error has no name of its own. */
export function errorName(expected: string): string {
  const contract = /^Error\(Contract, #\d+\) (\w+)/.exec(expected);
  if (contract) return contract[1]!;
  const host = /^Error\((\w+), (\w+)\)/.exec(expected);
  return host ? `${host[1]}: ${host[2]}` : fail(`unknown error form "${expected}"`);
}

/** `Error(Auth, InvalidAction)`, and the cause if there is one. */
const errorCodes = (t: RawTx): string =>
  [t.expected_rejection, t.rejection_cause].flatMap((e) => /^Error\([^)]+\)/.exec(e ?? '')?.[0] ?? []).join(', caused by ');

const cost = (c: RawCost): Cost => ({ tx: c.tx, ledger: c.ledger, instructions: c.actual_cpu_instructions, txBytes: c.tx_size_bytes, feeStroops: c.fee_charged_stroops });

function approval(run: RawRun, issuer: string): Approval {
  const a = run.issuer_approval;
  if (!a) return { signature: 'ed25519', account: issuer, verifier: null };
  if (a.signature === 'ed25519') return { signature: a.signature, account: a.account, verifier: null };
  if (a.signature === 'ML-DSA-65') return { signature: a.signature, account: a.account, verifier: a.verifier ?? fail('no verifier for the ML-DSA signature') };
  return fail(`unknown issuer signature "${a.signature}"`);
}

export function buildData(run: RawRun): AppData {
  if (run.schema !== 'sik-ce/testnet-run/v2') fail(`schema ${run.schema} is not sik-ce/testnet-run/v2`);
  const account = (name: string) => run.parties[name]?.account ?? fail(`no party ${name}`);
  const names = Object.fromEntries(Object.entries(run.parties).map(([n, p]) => [p.account, n.replace('_', ' ')]));
  const byHash = new Map(run.transactions.map((t) => [t.hash, t]));

  const accepted = run.events
    .filter((e) => e.topics[0] === 'confidential_transfer')
    .map((e): Accepted => {
      const value = e.value as { ciphertexts: string; auditor?: string };
      const id = e.tx.slice(0, 8);
      const issuer = run.issuer_log.find((l) => l.tx === e.tx)?.decrypted_amount ?? fail(`the issuer did not open ${id}`);
      const payer = run.holder_log.find((l) => l.holder === names[e.topics[1]!] && l.step === `outgoing transfer ${id}`)?.decrypted_amount ?? fail(`the payer did not open ${id}`);
      const a = run.auditor_log;
      const auditor = a.event.tx === e.tx && a.auditor_1.opened ? (a.auditor_1.amount ?? fail(`no auditor amount for ${id}`)) : null;
      if (payer !== issuer || (auditor !== null && auditor !== issuer)) fail(`the parties read different amounts for ${id}`);
      return {
        tx: e.tx,
        ledger: e.ledger,
        time: byHash.get(e.tx)?.created_at ?? fail(`no transaction ${id}`),
        from: e.topics[1]!,
        to: e.topics[2]!,
        auditor: value.auditor ?? null,
        ciphertexts: value.ciphertexts,
        eventXdr: e.value_xdr,
        opened: { payer: tidyAmount(payer), auditor: auditor && tidyAmount(auditor), issuer: tidyAmount(issuer) },
      };
    });
  const audited = accepted.find((p) => p.auditor) ?? fail('no payment names an auditor');

  const refused = run.transactions
    .filter((t) => t.expected_rejection)
    .map((t): Refused => {
      const label = t.label.replace(/^REJECT: /, '');
      const r = REFUSALS[label] ?? fail(`no plain words for the refusal "${label}" (src/model/data.ts)`);
      return { tx: t.hash, ledger: t.ledger, time: t.created_at, from: account(r.from ?? 'alice'), to: account('bob'), why: r.why, error: errorName(t.rejection_cause ?? t.expected_rejection!), code: errorCodes(t) };
    });

  const notSubmitted = run.issuer_log
    .filter((l) => l.decision === 'refused')
    .map((l): NotSubmitted =>
      l.decrypted_amount && l.shadow_balance
        ? { what: `alice to bob, ${tidyAmount(l.decrypted_amount)} ${run.asset.code}`, why: `The issuer's record showed ${tidyAmount(l.shadow_balance)} ${run.asset.code} for alice.` }
        : { what: 'alice to bob, naming auditor 1', why: "It was encrypted for auditor 2's key, so the proof did not match." },
    );

  const newestFirst = (a: { ledger: number }, b: { ledger: number }) => b.ledger - a.ledger;
  return {
    contract: run.contract,
    asset: run.asset.code,
    startedAt: run.provenance.started_at,
    finalLedger: run.provenance.final_ledger,
    demoKeys: run.provenance.demo_auditor_keys_written ?? false,
    approval: approval(run, account('issuer')),
    names,
    payer: account('alice'),
    auditor: audited.auditor!,
    accepted: accepted.sort(newestFirst),
    refused: refused.sort(newestFirst),
    notSubmitted,
    costs: { without: cost(run.costs.transfer_without_auditor), with: cost(run.costs.transfer_with_auditor) },
  };
}
