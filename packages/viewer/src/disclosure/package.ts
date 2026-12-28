// SPDX-License-Identifier: Apache-2.0
// DisclosurePackage: build, integrity, scope checks, verification. Pure (no I/O, no XDR), so the
// web app runs the same code. Proof generation/verification for zk_disclosure statements needs a
// conformant CryptoBackend (CV-005) and fails closed until one is installed.
import { GZK_BANNER_LINE, hasBanner } from '../banner.ts';
import { digestOf } from '../canonical.ts';
import { ViewerError } from '../errors.ts';
import type { DisclosurePackage, DisclosureRequest, DisclosureScope, DisclosureStatement } from '../model/disclosure.ts';
import type { ConfidentialEvent, EventId, LedgerRange } from '../model/events.ts';
import type { BalanceTimeline, TimelineEntry } from '../model/timeline.ts';
import { fmtUnits } from '../units.ts';

export const CANONICALISATION = 'cvw-canonical-json/1' as const;

/** Things every package says it does NOT show (SPEC section 11.5). Not removable. */
export const MANDATORY_LIMITATIONS: readonly string[] = [
  GZK_BANNER_LINE,
  'Completeness is not proven: events outside this scope, or sent to other accounts, are not covered, and a holder can omit events.',
  'Statements prove facts about single on-chain events (or public amounts). They do not prove the account balance unless a balance statement is included.',
  'Amounts shown as "unknown amount" in the holder timeline are not part of any statement.',
  'Verification of zk_disclosure statements needs the recipient key and chain access; this package alone proves nothing about them.',
  'Testnet only; the disclosure tooling and the upstream SDK are unaudited.',
];

/** Package without its integrity block, as hashed. */
export type UnsealedPackage = Omit<DisclosurePackage, 'integrity'>;

export function seal(pkg: UnsealedPackage): DisclosurePackage {
  return { ...pkg, integrity: { sha256: digestOf(pkg), canonicalisation: CANONICALISATION } };
}

export function verifyIntegrity(pkg: DisclosurePackage): void {
  const { integrity, ...rest } = pkg;
  if (integrity.canonicalisation !== CANONICALISATION) throw new ViewerError('E_PACKAGE_INTEGRITY', `unknown canonicalisation ${String(integrity.canonicalisation)}`);
  if (digestOf(rest) !== integrity.sha256) throw new ViewerError('E_PACKAGE_INTEGRITY', 'package digest does not match its contents');
  if (!hasBanner(pkg.banner)) throw new ViewerError('E_PACKAGE_INTEGRITY', 'package lacks the G-ZK banner');
  for (const lim of MANDATORY_LIMITATIONS) {
    if (!pkg.limitations.includes(lim)) throw new ViewerError('E_PACKAGE_INTEGRITY', 'package omits a mandatory limitation');
  }
}

/** Is a statement inside the declared scope? (period by ledger, counterparty list, kinds). */
export function inScope(s: DisclosureStatement, scope: DisclosureScope): boolean {
  if (s.id.ledger < scope.period.fromLedger || s.id.ledger > scope.period.toLedger) return false;
  if (!scope.kinds.includes(s.kind)) return false;
  if (scope.counterparties !== null && (s.counterparty === null || !scope.counterparties.includes(s.counterparty))) return false;
  return true;
}

/** Every statement must be in scope, and no statement may be duplicated. */
export function checkScope(pkg: Pick<DisclosurePackage, 'scope' | 'statements'>): void {
  const seen = new Set<string>();
  for (const s of pkg.statements) {
    const k = `${s.id.ledger}:${s.id.txHash}:${s.id.eventIndex}`;
    if (seen.has(k)) throw new ViewerError('E_SCOPE', `duplicate statement ${k}`);
    seen.add(k);
    if (!inScope(s, pkg.scope)) throw new ViewerError('E_SCOPE', `statement ${k} is outside the declared scope`);
    if (s.provenBy === 'zk_disclosure' && (s.bundle === null || s.amount !== null)) {
      throw new ViewerError('E_SCOPE', `zk statement ${k} must carry a bundle and no plaintext amount`);
    }
    if (s.provenBy === 'chain_public' && (s.bundle !== null || s.amount === null)) {
      throw new ViewerError('E_SCOPE', `public statement ${k} must carry an amount and no bundle`);
    }
  }
}

export const TOOL_VERSION = 'confidential-viewer 0.1.0-mvp';

/** Extra limitation added while no conformant crypto backend is installed (CV-005). */
export const ZK_UNAVAILABLE_LIMITATION =
  'Transfer amounts (zk_disclosure statements) are not included: this build has no conformant crypto backend installed (CV-005), so D-recipient/D-sender proofs cannot be produced. Only amounts that are public on chain are stated.';

export interface BuildOptions {
  timeline: BalanceTimeline;
  /** Recipient request; null builds a public-facts-only package. */
  request: DisclosureRequest | null;
  scope: DisclosureScope;
  underlying: string | null;
  coverage: { range: LedgerRange; complete: boolean };
  generatedAt: string;
}

const PUBLIC_KINDS = new Set(['deposit', 'withdraw', 'clawback']);

function statementDirection(e: TimelineEntry): 'in' | 'out' | null {
  if (e.direction === 'in' || e.direction === 'out') return e.direction;
  if (e.direction === 'internal' && e.kind === 'deposit') return 'in';
  if (e.direction === 'internal' && e.kind === 'withdraw') return 'out';
  return null;
}

/** Build a package from a timeline (CV-031). Public amounts become `chain_public` statements.
 * Confidential transfers in scope are counted, not stated, until a conformant backend can prove
 * them (`zk_disclosure`, CV-005); the package says so in its limitations. Async for the CLI/API
 * shape that proof generation will need. */
export async function buildPackage(o: BuildOptions): Promise<DisclosurePackage> {
  const tl = o.timeline;
  const statements: DisclosureStatement[] = [];
  let publicIn = 0n;
  let publicOut = 0n;
  let unknownInScope = 0;
  for (const e of tl.entries) {
    const dir = statementDirection(e);
    if (dir === null) continue;
    const probe: DisclosureStatement = { id: e.id, kind: e.kind, counterparty: e.counterparty, direction: dir, amount: '0', provenBy: 'chain_public', bundle: null, text: '' };
    if (!inScope(probe, o.scope)) continue;
    if (PUBLIC_KINDS.has(e.kind) && e.amountIsPublic && e.amount.state === 'known') {
      const amount = fmtUnits(e.amount.value, tl.decimals);
      if (dir === 'in') publicIn += e.amount.value;
      else publicOut += e.amount.value;
      const what = e.direction === 'internal' ? (e.kind === 'deposit' ? 'wrap into own confidential balance' : 'unwrap to own underlying') : dir === 'in' ? `received from ${e.counterparty}` : `sent to ${e.counterparty}`;
      statements.push({
        ...probe,
        amount,
        text: `${e.kind} of ${amount} ${tl.symbol} (${what}) at ledger ${e.id.ledger}, tx ${e.id.txHash}, event ${e.id.eventIndex}; public on chain`,
      });
    } else if (e.amount.state === 'unknown' || !e.amountIsPublic) {
      unknownInScope++;
    }
  }
  const pkg: UnsealedPackage = {
    schema: 'cvw-disclosure-package/1',
    banner: GZK_BANNER_LINE,
    network: 'testnet',
    contractId: tl.contractId,
    generatedAt: o.generatedAt,
    toolVersion: TOOL_VERSION,
    holder: tl.account,
    asset: { symbol: tl.symbol, decimals: tl.decimals, underlying: o.underlying },
    request: o.request,
    scope: o.scope,
    coverage: o.coverage,
    statements,
    claims: { publicIn: fmtUnits(publicIn, tl.decimals), publicOut: fmtUnits(publicOut, tl.decimals), zkStatements: 0, unknownAmountEvents: unknownInScope },
    limitations: [...MANDATORY_LIMITATIONS, ZK_UNAVAILABLE_LIMITATION],
  };
  checkScope(pkg);
  return seal(pkg);
}

export interface VerifyResult {
  ok: boolean;
  /** Statements that verified, as their `text`. Only these may be shown as verified. */
  verified: string[];
  findings: string[];
}

/** Verify a package (CV-032) against chain events the recipient obtained independently (RPC
 * read or their own captured EventLog). `lookup` returns the decoded event for an id. Steps (SPEC
 * 11.6): integrity, banner and limitations, scope, then every statement against chain data.
 * zk_disclosure statements fail closed while no conformant backend is installed. */
export async function verifyPackage(pkg: DisclosurePackage, lookup: (id: EventId) => ConfidentialEvent | undefined): Promise<VerifyResult> {
  const findings: string[] = [];
  const verified: string[] = [];
  try {
    verifyIntegrity(pkg);
    checkScope(pkg);
  } catch (e) {
    return { ok: false, verified, findings: [(e as Error).message] };
  }
  if (pkg.network !== 'testnet') return { ok: false, verified, findings: ['E_NETWORK_NOT_TESTNET: package is not for testnet'] };
  for (const s of pkg.statements) {
    const k = `${s.id.ledger}:${s.id.txHash.slice(0, 12)}:${s.id.eventIndex}`;
    if (s.provenBy === 'zk_disclosure') {
      findings.push(`E_PROOF_INVALID: ${k} is a zk_disclosure statement and this build cannot verify proofs (no conformant crypto backend, CV-005)`);
      continue;
    }
    const ev = lookup(s.id);
    if (!ev) {
      findings.push(`E_PROOF_INVALID: ${k} not found in the recipient's chain data`);
      continue;
    }
    if (ev.contractId !== pkg.contractId) {
      findings.push(`E_PROOF_INVALID: ${k} belongs to another contract`);
      continue;
    }
    if (ev.name !== s.kind || !(ev.name === 'deposit' || ev.name === 'withdraw' || ev.name === 'clawback')) {
      findings.push(`E_PROOF_INVALID: ${k} is a ${ev.name} event on chain, statement says ${s.kind}`);
      continue;
    }
    const holderInvolved = ev.name === 'clawback' ? ev.account === pkg.holder : ev.name === 'deposit' ? ev.to === pkg.holder || ev.from === pkg.holder : ev.from === pkg.holder || ev.to === pkg.holder;
    if (!holderInvolved) {
      findings.push(`E_PROOF_INVALID: ${k} does not involve the holder ${pkg.holder}`);
      continue;
    }
    const onChain = fmtUnits(ev.amount, pkg.asset.decimals);
    if (onChain !== s.amount) {
      findings.push(`E_PROOF_INVALID: ${k} amount on chain is ${onChain}, statement says ${String(s.amount)}`);
      continue;
    }
    verified.push(s.text);
  }
  return { ok: findings.length === 0, verified, findings };
}
