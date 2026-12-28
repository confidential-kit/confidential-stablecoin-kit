// SPDX-License-Identifier: Apache-2.0
// confidential-engine testnet run (CE-002 partial, CE-007, CE-038 subset). DEMO-ONLY.
//
// What it does, on Stellar TESTNET only (G-VALUE: no mainnet; the passphrase is asserted):
//   1. generates throwaway Stellar keypairs and encryption keys in memory (G-SECRETS: never
//      logged, and never written except the two auditor keys when --demo-keys asks for them),
//      funds them with friendbot;
//   2. issues a demo asset DUSD, deploys its SAC, uploads and deploys the wrapper contract;
//   3. registers Alice and Bob (key proof of knowledge + issuer co-signature), wraps, merges,
//      runs two confidential transfers (issuer re-verifies, decrypts, checks, then co-signs),
//      merges Bob, unwraps;
//   4. payer-chosen auditor (interface version 2, SPEC.md section 14): two auditors register,
//      Alice grants, pays naming auditor 1, revokes; auditor 1 opens the payment from the contract
//      event, auditor 2 cannot;
//   5. submits eight transactions the chain must reject (no issuer co-signature, a proof bit
//      flipped after signing, a replayed payload, an unregistered sender, an auditor without a
//      grant, a proof taken from another payload (made for another auditor's key), an auditor swapped
//      after signing, a revoked auditor) and checks the error code of each;
//   6. records hashes, ledgers, fees, CPU, events, and final account entries to
//      fixtures/confidential-engine/testnet-run-v2/run-<UTC date and time>.json and latest.json.
//      Amounts decrypted during the run are recorded with the party that decrypted them; the keys
//      are discarded when the process exits. (testnet-run/ is the version 1 recording: never written.)
//
// With --quantum-issuer, the wrapper's issuer is an OpenZeppelin smart account whose only signer is an
// ML-DSA-65 key (pq/, from pq-kit): every registration, payment and unwrap is approved with it, and
// four more transactions with a wrong approval must be rejected. The classic asset DUSD is still
// issued by an ed25519 account, which approves nothing in the wrapper.
//
// Amounts are encrypted from the public; visible to the issuer; not zero-knowledge (G-ZK).
//
// Usage: (pnpm install at the repo root; cd packages/engine-testnet && node run.ts)  [needs ../../target/debug/ce and the wasm]
//   --out <file>        write the run there and leave the committed recording alone
//   --demo-keys <dir>   also write the two auditor encryption keys (never a Stellar, issuer or
//                       holder key) for the web page; needs --out. Without it every key is discarded.
//   --quantum-issuer    the issuer approves with ML-DSA-65; without --out the run is recorded in
//                       fixtures/confidential-engine/testnet-run-ml-dsa/
//   --live <port> --page-port <port>
//                       after the run, keep the keys in memory and take payments from the page at
//                       127.0.0.1:<page-port> (live/), until SIGINT or SIGTERM; needs --demo-keys

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync, copyFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  Address,
  Asset,
  Keypair,
  Networks,
  Operation,
  TransactionBuilder,
  authorizeEntry,
  inspectAuthEntry,
  nativeToScVal,
  rpc,
  scValToNative,
  xdr,
  type Transaction,
} from '@stellar/stellar-sdk';
import { parseOptions, writeDemoKeys } from './options.ts';
import { approveUnwrap, checkAuthEntry, issuerCall, type ExpectedCall } from './auth-check.ts';
import { NOT_GRANTED, afterLanding, liveSession, settle } from './live/session.ts';
import { UnknownOutcome, startLive } from './live/server.ts';
import { errorMessage, land, rpcClient, withRetry } from './net.ts';
import { SecretCheck } from './secrets.ts';
import { checkPqContracts, wrapperIssuer } from './pq/chain.ts';
import { ISSUER_RULE, PQ_TESTNET, checkIssuerRule, issuerAccountArgs, signIssuerEntry } from './pq/issuer.ts';
import { SoftwareMlDsaSigner } from './pq/mldsa.ts';
import { mlDsaExternal, type ExternalSigner } from './pq/oz.ts';
import { badApprovals, type BadApproval } from './pq/refusals.ts';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..', '..');
const CE_BIN = process.env.CE_BIN ?? join(ROOT, 'target/debug/ce');
const WASM = process.env.CE_WASM ?? join(ROOT, 'target/wasm32v1-none/release-wasm/sik_ce_contract.wasm');
const RPC_URL = process.env.CE_RPC_URL ?? 'https://soroban-testnet.stellar.org';
const FRIENDBOT = 'https://friendbot.stellar.org';
const PASSPHRASE = Networks.TESTNET;
if (PASSPHRASE !== 'Test SDF Network ; September 2015') throw new Error('testnet only (G-VALUE)');
// Allow-list, not deny-list: the host must say testnet (or be a local node). The passphrase check in
// main() is the binding guard and runs before any key is funded or any transaction is sent.
const RPC_HOST = new URL(RPC_URL).hostname;
if (!/(^|[.-])testnet([.-]|$)/i.test(RPC_HOST) && !['localhost', '127.0.0.1'].includes(RPC_HOST)) throw new Error(`refusing an RPC host that is not a testnet host: ${RPC_HOST} (G-VALUE)`);

const OPTIONS = parseOptions(process.argv.slice(2), ROOT);

const server = rpcClient(RPC_URL);
/** The most we offer per transaction to be included, in stroops, on top of the resource fee. The network charges what the ledger needs, usually 100. */
const MAX_BID = '1000000';
const NETWORK_ID = createHash('sha256').update(PASSPHRASE).digest('hex');
const DEC = 10_000_000n; // DUSD has 7 decimals (classic asset)
const INTERFACE_VERSION = 2;
const MAX_AUDITED_CPU = 400_000_000;

/** The keys of this run. Every line that the runner prints and the run file are checked for them. */
const SECRETS = new SecretCheck();
function say(line: string): void {
  SECRETS.assertAbsent(line, 'a line to print');
  console.log(line);
}
/** Why something failed, fit to print. */
function reason(e: unknown): string {
  const why = errorMessage(e);
  return SECRETS.foundIn(why) ? 'stopped; the reason is not shown because it holds a secret key of this run (G-SECRETS)' : why;
}
/** Set when the run is over and the page can ask for payments. */
let live = false;

// ------------------------------------------------------------------ helpers

type Json = Record<string, unknown>;

function ce(op: string, req: Json): Json {
  const r = spawnSync(CE_BIN, [op], { input: JSON.stringify(req), encoding: 'utf8', maxBuffer: 1 << 24 });
  const out = (r.stdout ?? '').trim();
  let parsed: Json;
  try {
    parsed = JSON.parse(out) as Json;
  } catch {
    throw new Error(`ce ${op}: unparseable output (status ${r.status}) ${r.stderr}`);
  }
  if (r.status !== 0 || parsed.error) throw new Error(`ce ${op}: ${String(parsed.error)}`);
  return parsed;
}

const str = (v: unknown): string => {
  if (typeof v !== 'string') throw new Error(`expected string, got ${typeof v}`);
  return v;
};
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const addrXdrHex = (a: string): string => new Address(a).toScVal().toXDR('hex');
const bytesVal = (hex: string) => xdr.ScVal.scvBytes(Buffer.from(hex, 'hex'));
const u32 = (n: number) => xdr.ScVal.scvU32(n);
const i128 = (n: bigint) => nativeToScVal(n, { type: 'i128' });
/** contracttype struct = ScMap with symbol keys in sorted order. */
function struct(fields: Record<string, xdr.ScVal>): xdr.ScVal {
  const keys = Object.keys(fields).sort();
  return xdr.ScVal.scvMap(
    keys.map((k) => new xdr.ScMapEntry({ key: xdr.ScVal.scvSymbol(k), val: fields[k]! })),
  );
}
const hex = (b: unknown): string => Buffer.from(b as Uint8Array).toString('hex');
const addr = (a: string) => new Address(a).toScVal();
const fmt = (stroops: bigint): string => {
  const neg = stroops < 0n;
  const s = (neg ? -stroops : stroops).toString().padStart(8, '0');
  return `${neg ? '-' : ''}${s.slice(0, -7)}.${s.slice(-7)}`;
};

async function friendbot(pub: string): Promise<void> {
  for (let i = 0; i < 4; i++) {
    const r = await withRetry(() => fetch(`${FRIENDBOT}?addr=${encodeURIComponent(pub)}`));
    if (r.ok) return;
    await sleep(1500);
    // A repeat after a dropped answer is refused because the account already has its test XLM.
    if (await server.getAccount(pub).then(() => true, () => false)) return;
  }
  throw new Error(`friendbot failed for ${pub}`);
}

interface TxRecord {
  label: string;
  hash: string;
  status: 'SUCCESS' | 'FAILED';
  ledger: number;
  created_at: string;
  fee_charged_stroops: string;
  declared_resource_fee_stroops?: string;
  simulated_cpu_instructions?: number;
  simulated_read_bytes?: number;
  simulated_write_bytes?: number;
  simulated_min_resource_fee_stroops?: string;
  tx_size_bytes: number;
  /** From the RPC's diagnostic events; null when the RPC does not return them. */
  actual_cpu_instructions: number | null;
  actual_memory_bytes: number | null;
  onchain_errors: string[] | null;
  result_code: string;
  simulation_error?: string;
  expected_rejection?: string;
  /** The error inside the issuer's smart account that led to `expected_rejection`. */
  rejection_cause?: string;
  /** The context hash of the other payment for which the attached issuer signature is valid. */
  signature_made_for_context_hash?: string;
}

const txs: TxRecord[] = [];

/** `Error(Contract, #602)`, `Error(Auth, InvalidAction)`: the form the RPC uses in simulation errors. */
function errorText(e: xdr.ScError): string {
  return e.type === 'sceContract' ? `Error(Contract, #${e.contractCode})` : `Error(${e.type.slice(3)}, ${e.code.name.slice(4)})`;
}

/** The errors and the cost figures in diagnostic events, from the ledger or from a simulation. */
function diagnostics(events: xdr.DiagnosticEvent[]): { errors: string[]; metrics: Record<string, number> } {
  const errors = new Set<string>();
  const metrics: Record<string, number> = {};
  for (const d of events) {
    const { topics, data } = d.event.body.v0;
    const [a, b] = topics;
    if (a?.type !== 'scvSymbol' || !b) continue;
    const kind = scValToNative(a) as string;
    if (kind === 'error' && b.type === 'scvError') errors.add(errorText(b.error));
    if (kind === 'core_metrics') metrics[String(scValToNative(b))] = Number(scValToNative(data));
  }
  return { errors: [...errors], metrics };
}

/** What the ledger says about a transaction beyond success or failure. */
function onChain(r: rpc.Api.GetTransactionResponse): Pick<TxRecord, 'actual_cpu_instructions' | 'actual_memory_bytes' | 'onchain_errors' | 'result_code'> {
  const diag = 'diagnosticEventsXdr' in r && r.diagnosticEventsXdr?.length ? r.diagnosticEventsXdr : null;
  const { errors, metrics } = diagnostics(diag ?? []);
  let result_code = 'unknown';
  if ('resultXdr' in r) {
    const res = r.resultXdr.result;
    result_code = res.type;
    if (res.type === 'txSuccess' || res.type === 'txFailed') {
      const op = res.results[0];
      if (op?.type === 'opInner' && op.tr.type === 'invokeHostFunction') result_code = op.tr.invokeHostFunctionResult.type;
    }
  }
  return {
    actual_cpu_instructions: metrics.cpu_insn ?? null,
    actual_memory_bytes: metrics.mem_byte ?? null,
    onchain_errors: diag ? errors : null,
    result_code,
  };
}

async function submit(tx: Transaction, kp: Keypair[], label: string, extra: Partial<TxRecord> = {}): Promise<TxRecord> {
  for (const k of kp) tx.sign(k);
  const hash = Buffer.from(tx.hash()).toString('hex');
  const look = async () => {
    const got = await server.getTransaction(hash);
    return { found: got.status === rpc.Api.GetTransactionStatus.NOT_FOUND ? null : got, closeTime: Number(got.latestLedgerCloseTime) };
  };
  const r = await land({
    send: () => server.sendTransaction(tx),
    refused: (s) => (s.status === 'ERROR' ? `send error ${s.errorResult?.toXDR('base64') ?? ''}` : null),
    find: async () => (await look()).found,
  }).catch((e: unknown) => {
    const why = `${label} (${hash}): ${errorMessage(e)}`;
    if (live) return settle(look, Number(tx.timeBounds!.maxTime), why); // the run stops here; a session goes on, so it must know
    throw new Error(why, { cause: e });
  });
  const ok = r.status === rpc.Api.GetTransactionStatus.SUCCESS;
  return afterLanding(hash, ok, () => {
    const res = 'resultXdr' in r && r.resultXdr ? r.resultXdr : undefined;
    const rec: TxRecord = {
      label,
      hash,
      status: ok ? 'SUCCESS' : 'FAILED',
      ledger: 'ledger' in r ? Number(r.ledger) : 0,
      created_at: 'createdAt' in r ? new Date(Number(r.createdAt) * 1000).toISOString() : '',
      fee_charged_stroops: res ? res.feeCharged.toString() : 'unknown',
      tx_size_bytes: tx.toEnvelope().toXDR().length,
      ...onChain(r),
      ...extra,
    };
    txs.push(rec);
    say(`  ${rec.status.padEnd(7)} ${label}  ledger ${rec.ledger}  fee ${rec.fee_charged_stroops}  ${rec.hash}`);
    return rec;
  });
}

async function classic(source: Keypair, ops: xdr.Operation[], label: string, signers: Keypair[] = [source]): Promise<TxRecord> {
  const acct = await server.getAccount(source.publicKey());
  const b = new TransactionBuilder(acct, { fee: '1000', networkPassphrase: PASSPHRASE });
  for (const o of ops) b.addOperation(o);
  const rec = await submit(b.setTimeout(120).build(), signers, label);
  if (rec.status !== 'SUCCESS') throw new Error(`${label} failed`);
  return rec;
}

function resources(sim: rpc.Api.SimulateTransactionSuccessResponse) {
  const r = sim.transactionData.build().resources;
  return {
    simulated_cpu_instructions: r.instructions,
    simulated_read_bytes: r.diskReadBytes,
    simulated_write_bytes: r.writeBytes,
    simulated_min_resource_fee_stroops: sim.minResourceFee,
  };
}

/** Who approves for the wrapper: an ed25519 account, or a smart account with an ML-DSA key. */
interface Approver {
  address: string;
  /** Sign the entry; throws, and signs nothing, unless it asks for exactly `want`. */
  sign(e: xdr.SorobanAuthorizationEntry, want: ExpectedCall, validUntilLedger: number): Promise<xdr.SorobanAuthorizationEntry>;
}

const ed25519Approver = (key: Keypair): Approver => ({
  address: key.publicKey(),
  sign: async (e, want, until) => {
    checkAuthEntry(e, want);
    return authorizeEntry(e, key, until, PASSPHRASE);
  },
});

const mlDsaApprover = (account: string, signer: ExternalSigner): Approver => ({
  address: account,
  sign: (e, want, until) => signIssuerEntry(e, want, signer, { account, validUntilLedger: until, networkPassphrase: PASSPHRASE }),
});

/** The issuer's approval of one context hash. */
interface Cosign {
  issuer: Approver;
  hash: string;
}

/** Sign the issuer's auth entry, only if it asks for the approved hash, for this contract and function. */
async function cosignEntry(e: xdr.SorobanAuthorizationEntry, c: Cosign, contract: string, fn: string): Promise<xdr.SorobanAuthorizationEntry> {
  const latest = await server.getLatestLedger();
  return c.issuer.sign(e, issuerCall(contract, fn, c.hash), latest.sequence + 60);
}

/**
 * Simulate, sign the issuer's auth entries (if any), re-simulate with signed auth, submit. Every
 * entry is checked first, also those that the source signs with the transaction itself. `sub`: the
 * calls that `source` allows below this one.
 */
async function invoke(
  source: Keypair,
  contract: string,
  fn: string,
  args: xdr.ScVal[],
  label: string,
  cosign?: Cosign,
  sub: ExpectedCall[] = [],
): Promise<{ rec: TxRecord; sim: rpc.Api.SimulateTransactionSuccessResponse; auth: xdr.SorobanAuthorizationEntry[] }> {
  const acct = await server.getAccount(source.publicKey());
  const op0 = Operation.invokeContractFunction({ contract, function: fn, args });
  const tx0 = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
    .addOperation(op0)
    .setTimeout(120)
    .build();
  const sim0 = await server.simulateTransaction(tx0);
  if (!rpc.Api.isSimulationSuccess(sim0)) throw new Error(`${label}: simulation failed: ${simError(sim0)}`);
  const latest = await server.getLatestLedger();
  const auth: xdr.SorobanAuthorizationEntry[] = [];
  for (const e of sim0.result?.auth ?? []) {
    const info = inspectAuthEntry(e);
    if (info.address !== null) {
      const who = info.address;
      if (cosign && who === cosign.issuer.address) auth.push(await cosignEntry(e, cosign, contract, fn));
      else if (who === source.publicKey()) {
        checkAuthEntry(e, { contract, fn, args, sub });
        auth.push(await authorizeEntry(e, source, latest.sequence + 60, PASSPHRASE));
      } else throw new Error(`${label}: unexpected signer ${who}`);
    } else {
      checkAuthEntry(e, { contract, fn, args, sub });
      auth.push(e);
    }
  }
  if (auth.length === 0) throw new Error(`${label}: the contract asked for no authorisation`); // else assembleTransaction would add unchecked entries
  const acct1 = await server.getAccount(source.publicKey());
  const op1 = Operation.invokeContractFunction({ contract, function: fn, args, auth });
  const tx1 = new TransactionBuilder(acct1, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
    .addOperation(op1)
    .setTimeout(120)
    .build();
  const sim1 = await server.simulateTransaction(tx1);
  if (!rpc.Api.isSimulationSuccess(sim1)) throw new Error(`${label}: signed simulation failed: ${simError(sim1)}`);
  const tx = rpc.assembleTransaction(tx1, sim1).build();
  const rec = await submit(tx, [source], label, resources(sim1));
  if (rec.status !== 'SUCCESS') throw new Error(`${label} failed on chain`);
  return { rec, sim: sim1, auth };
}

function simError(s: rpc.Api.SimulateTransactionResponse): string {
  return 'error' in s ? String(s.error).split('\n')[0]!.slice(0, 300) : 'unknown';
}

/** `Error(Contract, #602) AuditorNotGranted` -> `Error(Contract, #602)`. */
function errorCode(text: string): string {
  return /^Error\([^)]+\)/.exec(text)?.[0] ?? fail(`no error code in "${text}"`);
}
function fail(why: string): never {
  throw new Error(why);
}

/**
 * Submit a transaction the chain is expected to reject, using the footprint and resources of a
 * comparable valid simulation (a failing simulation returns none). First simulates it to record
 * the RPC's error text, then submits it so the rejection is on the ledger. `expected` starts with
 * the error code, `Error(...)`: any other outcome, in simulation or on chain, fails the run.
 * `bad`: the wrong approval attached, if any; the code of its cause must also be reported, in
 * simulation and on chain.
 */
async function submitRejected(
  source: Keypair,
  contract: string,
  fn: string,
  args: xdr.ScVal[],
  auth: xdr.SorobanAuthorizationEntry[],
  like: rpc.Api.SimulateTransactionSuccessResponse,
  label: string,
  expected: string,
  extraReadOnly: xdr.LedgerKey[] = [],
  bad?: BadApproval,
): Promise<TxRecord> {
  const acct = await server.getAccount(source.publicKey());
  const op = Operation.invokeContractFunction({ contract, function: fn, args, auth });
  const probe = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
    .addOperation(op)
    .setTimeout(120)
    .build();
  const sim = await server.simulateTransaction(probe);
  const simulation_error = rpc.Api.isSimulationSuccess(sim) ? 'simulation unexpectedly succeeded' : simError(sim);
  const code = errorCode(expected);
  if (!simulation_error.includes(code)) throw new Error(`${label}: expected ${code}, got: ${simulation_error}`);
  const causeCode = bad && errorCode(bad.cause);
  if (causeCode) {
    const { errors } = diagnostics(sim.events);
    if (!errors.includes(causeCode)) throw new Error(`${label}: expected ${causeCode} in simulation, got: ${errors.join(', ')}`);
  }
  const base = like.transactionData.build();
  const fp = base.resources.footprint;
  const resourceFee = BigInt(like.minResourceFee) * 2n;
  const data = new xdr.SorobanTransactionData({
    ext: base.ext,
    resources: new xdr.SorobanResources({
      footprint: new xdr.LedgerFootprint({ readOnly: [...fp.readOnly, ...extraReadOnly], readWrite: fp.readWrite }),
      instructions: base.resources.instructions,
      diskReadBytes: base.resources.diskReadBytes,
      writeBytes: base.resources.writeBytes,
    }),
    resourceFee,
  });
  const acct2 = await server.getAccount(source.publicKey());
  const tx = new TransactionBuilder(acct2, {
    fee: (BigInt(MAX_BID) + resourceFee).toString(),
    networkPassphrase: PASSPHRASE,
  })
    .addOperation(op)
    .setSorobanData(data)
    .setTimeout(120)
    .build();
  const rec = await submit(tx, [source], label, {
    simulation_error,
    expected_rejection: expected,
    ...(bad ? { rejection_cause: bad.cause } : {}),
    ...(bad?.signedFor ? { signature_made_for_context_hash: bad.signedFor } : {}),
    declared_resource_fee_stroops: resourceFee.toString(),
  });
  if (rec.status !== 'FAILED') throw new UnknownOutcome(`${label}: expected the chain to reject it`, { tx: rec.hash }); // a payment was made
  if (rec.result_code !== 'invokeHostFunctionTrapped') throw new Error(`${label}: failed on chain with ${rec.result_code}, not in the contract`);
  if (rec.onchain_errors && !rec.onchain_errors.includes(code)) throw new Error(`${label}: expected ${code} on chain, got: ${rec.onchain_errors.join(', ')}`);
  if (causeCode && !rec.onchain_errors?.includes(causeCode)) throw new Error(`${label}: expected ${causeCode} on chain, got: ${rec.onchain_errors?.join(', ') ?? 'no diagnostic events'}`);
  return rec;
}

/** Auth entry for the transaction source account (no signature needed beyond the envelope). */
function sourceAuth(contract: string, fn: string, args: xdr.ScVal[]): xdr.SorobanAuthorizationEntry {
  return new xdr.SorobanAuthorizationEntry({
    credentials: xdr.SorobanCredentials.sorobanCredentialsSourceAccount(),
    rootInvocation: new xdr.SorobanAuthorizedInvocation({
      function: xdr.SorobanAuthorizedFunction.sorobanAuthorizedFunctionTypeContractFn(
        new xdr.InvokeContractArgs({
          contractAddress: new Address(contract).toScAddress(),
          functionName: fn,
          args,
        }),
      ),
      subInvocations: [],
    }),
  });
}

/** Key of a persistent contract entry, e.g. `Account(who)` or `AuditorGrant(account, auditor)`. */
function dataKey(contract: string, name: string, ...who: string[]): xdr.LedgerKey {
  return xdr.LedgerKey.contractData(
    new xdr.LedgerKeyContractData({
      contract: new Address(contract).toScAddress(),
      key: xdr.ScVal.scvVec([xdr.ScVal.scvSymbol(name), ...who.map(addr)]),
      durability: xdr.ContractDataDurability.fromName('persistent'),
    }),
  );
}

const accountKey = (contract: string, who: string) => dataKey(contract, 'Account', who);

async function accountState(contract: string, who: string): Promise<Json> {
  const r = await server.getLedgerEntries(accountKey(contract, who));
  const e = r.entries[0];
  if (!e) throw new Error(`no account entry for ${who}`);
  const d = e.val;
  if (d.type !== 'contractData') throw new Error('unexpected ledger entry type');
  const v = scValToNative(d.contractData.val) as Record<string, unknown>;
  return {
    ledger_key_xdr: accountKey(contract, who).toXDR('base64'),
    entry_data_xdr: d.toXDR('base64'),
    last_modified_ledger: e.lastModifiedLedgerSeq,
    read_at_ledger: r.latestLedger,
    key: hex(v.key),
    available: hex(v.available),
    pending: hex(v.pending),
    pending_public: String(v.pending_public),
    pending_credits: Number(v.pending_credits),
    version: Number(v.version),
    frozen: Boolean(v.frozen),
  };
}

async function view(source: string, contract: string, fn: string, args: xdr.ScVal[] = []): Promise<unknown> {
  const acct = await server.getAccount(source);
  const tx = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
    .addOperation(Operation.invokeContractFunction({ contract, function: fn, args }))
    .setTimeout(60)
    .build();
  const sim = await server.simulateTransaction(tx);
  if (!rpc.Api.isSimulationSuccess(sim) || !sim.result) throw new Error(`view ${fn} failed`);
  return scValToNative(sim.result.retval);
}

/** The `ConfidentialTransfer` event of a transaction, read back from the RPC. */
async function transferEvent(contract: string, rec: Pick<TxRecord, 'hash' | 'ledger'>): Promise<{ ciphertexts: string; auditor: unknown; auditor_epoch: unknown; value_xdr: string }> {
  let why = 'not returned';
  for (let i = 0; i < 20; i++) {
    try {
      const { events } = await server.getEvents({ startLedger: rec.ledger, filters: [{ type: 'contract', contractIds: [contract] }], limit: 100 });
      const e = events.find((x) => x.txHash === rec.hash && scValToNative(x.topic[0]!) === 'confidential_transfer');
      if (e) {
        const v = scValToNative(e.value) as Record<string, unknown>;
        return { ciphertexts: hex(v.ciphertexts), auditor: v.auditor, auditor_epoch: v.auditor_epoch, value_xdr: e.value.toXDR('base64') };
      }
    } catch (e) {
      why = errorMessage(e); // an RPC node may lag behind the ledger
    }
    await sleep(1500);
  }
  throw new Error(`no transfer event for ${rec.hash}: ${why}`);
}

/** The issuer's smart account, created from pq-kit's code on testnet, with a fresh ML-DSA-65 key. */
async function createQuantumIssuer(deployer: Keypair): Promise<{ approver: Approver; signer: ExternalSigner; approval: Json; readRule: () => Promise<Json> }> {
  const seed = crypto.getRandomValues(new Uint8Array(32)); // in memory only (G-SECRETS)
  SECRETS.add(seed);
  const signer = await mlDsaExternal(PQ_TESTNET.verifier, new SoftwareMlDsaSigner('ML-DSA-65', seed));
  const acct = await server.getAccount(deployer.publicKey());
  const tx = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
    .addOperation(
      Operation.createCustomContract({
        address: new Address(deployer.publicKey()),
        wasmHash: Buffer.from(PQ_TESTNET.accountWasmSha256, 'hex'),
        constructorArgs: issuerAccountArgs(signer),
      }),
    )
    .setTimeout(120)
    .build();
  const sim = await server.simulateTransaction(tx);
  if (!rpc.Api.isSimulationSuccess(sim) || !sim.result) throw new Error(`issuer account sim: ${simError(sim)}`);
  const account = Address.fromScVal(sim.result.retval).toString();
  const rec = await submit(rpc.assembleTransaction(tx, sim).build(), [deployer], "create the issuer's smart account (one ML-DSA-65 signer)", resources(sim));
  if (rec.status !== 'SUCCESS') throw new Error("the issuer's smart account was not created");
  /** Read from the chain: one rule, and in it only our key. Throws if anything else is there. */
  const readRule = async (): Promise<Json> => {
    const { sequence } = await server.getLatestLedger();
    const rules = await view(deployer.publicKey(), account, 'get_context_rules_count');
    if (rules !== 1) throw new Error(`the issuer's account has ${String(rules)} rules, expected 1`);
    checkIssuerRule(await view(deployer.publicKey(), account, 'get_context_rule', [u32(ISSUER_RULE)]), signer);
    return { from_ledger: sequence, rules, only_signer_is_the_ml_dsa_key: true };
  };
  const created = await readRule();
  say(`issuer account ${account}: its only signer is an ML-DSA-65 key (read back)`);
  const approval = { signature: 'ML-DSA-65', account, verifier: signer.verifier, account_wasm_sha256: PQ_TESTNET.accountWasmSha256, key_commitment: hex(signer.keyData), rule_after_creation: created };
  return { approver: mlDsaApprover(account, signer), signer, approval, readRule };
}

// ------------------------------------------------------------------ run

async function main(): Promise<void> {
  if (OPTIONS.live && process.channel) process.on('disconnect', () => process.exit(1)); // scripts/demo.mjs is gone
  const started = new Date().toISOString();
  const version = await server.getVersionInfo();
  const network = await server.getNetwork();
  if (network.passphrase !== PASSPHRASE) throw new Error('RPC is not testnet (G-VALUE)');
  say(`testnet RPC ${RPC_URL} protocol ${network.protocolVersion}`);

  if (OPTIONS.quantumIssuer) await checkPqContracts(server);

  // Throwaway identities (G-SECRETS): in memory only.
  const assetIssuer = Keypair.random(); // issues the classic asset DUSD; always ed25519
  const admin = Keypair.random();
  const alice = Keypair.random();
  const bob = Keypair.random();
  const mallory = Keypair.random();
  const auditor1 = Keypair.random();
  const auditor2 = Keypair.random();
  const stellarKeys = [assetIssuer, admin, alice, bob, mallory, auditor1, auditor2];
  SECRETS.add(...stellarKeys.map((k) => k.rawSecretKey()));
  say('funding throwaway accounts with friendbot');
  for (const k of stellarKeys) await friendbot(k.publicKey());

  const issuerEnc = ce('keygen', { kind: 'issuer' });
  const aliceEnc = ce('keygen', { kind: 'holder' });
  const bobEnc = ce('keygen', { kind: 'holder' });
  const auditor1Enc = ce('keygen', { kind: 'auditor' });
  const auditor2Enc = ce('keygen', { kind: 'auditor' });
  SECRETS.add(...[issuerEnc, aliceEnc, bobEnc, auditor1Enc, auditor2Enc].map((e) => Buffer.from(str(e.secret), 'hex')));

  // Demo asset DUSD, issued by the issuer account; SAC deployed.
  const dusd = new Asset('DUSD', assetIssuer.publicKey());
  say('issuing DUSD and deploying its SAC');
  await classic(alice, [Operation.changeTrust({ asset: dusd })], 'alice trustline DUSD');
  await classic(bob, [Operation.changeTrust({ asset: dusd })], 'bob trustline DUSD');
  await classic(
    assetIssuer,
    [Operation.payment({ destination: alice.publicKey(), asset: dusd, amount: '2500' })],
    'issuer pays alice 2,500 DUSD (public)',
  );
  const sac = dusd.contractId(PASSPHRASE);
  {
    const acct = await server.getAccount(assetIssuer.publicKey());
    const tx0 = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
      .addOperation(Operation.createStellarAssetContract({ asset: dusd }))
      .setTimeout(120)
      .build();
    const sim = await server.simulateTransaction(tx0);
    if (!rpc.Api.isSimulationSuccess(sim)) throw new Error(`SAC deploy sim: ${simError(sim)}`);
    await submit(rpc.assembleTransaction(tx0, sim).build(), [assetIssuer], 'deploy DUSD SAC', resources(sim));
  }

  // The wrapper's issuer: approves registrations, payments and unwraps. By default the asset issuer.
  const quantum = OPTIONS.quantumIssuer ? await createQuantumIssuer(admin) : null;
  const issuer = quantum?.approver ?? ed25519Approver(assetIssuer);

  // Upload and deploy the wrapper.
  const wasm = readFileSync(WASM);
  const wasmHash = createHash('sha256').update(wasm).digest();
  say(`uploading wasm (${wasm.length} B, sha256 ${wasmHash.toString('hex')})`);
  {
    const acct = await server.getAccount(admin.publicKey());
    const tx0 = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
      .addOperation(Operation.uploadContractWasm({ wasm }))
      .setTimeout(120)
      .build();
    const sim = await server.simulateTransaction(tx0);
    if (!rpc.Api.isSimulationSuccess(sim)) throw new Error(`upload sim: ${simError(sim)}`);
    await submit(rpc.assembleTransaction(tx0, sim).build(), [admin], 'upload wrapper wasm', resources(sim));
  }
  const initParams = {
    admin: admin.publicKey(),
    issuer: issuer.address,
    underlying: sac,
    issuer_key: str(issuerEnc.public),
    max_pending_credits: 255,
    max_total_wrapped: 1_000_000n * DEC,
    unwrap_window_ledgers: 17_280,
    max_unwrap_per_window: 500n * DEC,
    large_unwrap_threshold: 0n,
    large_unwrap_delay_ledgers: 0,
    key_activation_delay_ledgers: 17_280,
    clawback_enabled: false,
  };
  const initVal = struct({
    admin: new Address(initParams.admin).toScVal(),
    issuer: new Address(initParams.issuer).toScVal(),
    underlying: new Address(initParams.underlying).toScVal(),
    issuer_key: bytesVal(initParams.issuer_key),
    max_pending_credits: u32(initParams.max_pending_credits),
    max_total_wrapped: i128(initParams.max_total_wrapped),
    unwrap_window_ledgers: u32(initParams.unwrap_window_ledgers),
    max_unwrap_per_window: i128(initParams.max_unwrap_per_window),
    large_unwrap_threshold: i128(initParams.large_unwrap_threshold),
    large_unwrap_delay_ledgers: u32(initParams.large_unwrap_delay_ledgers),
    key_activation_delay_ledgers: u32(initParams.key_activation_delay_ledgers),
    clawback_enabled: xdr.ScVal.scvBool(initParams.clawback_enabled),
  });
  let contract = '';
  {
    const acct = await server.getAccount(admin.publicKey());
    const tx0 = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
      .addOperation(
        Operation.createCustomContract({
          address: new Address(admin.publicKey()),
          wasmHash,
          constructorArgs: [initVal],
        }),
      )
      .setTimeout(120)
      .build();
    const sim = await server.simulateTransaction(tx0);
    if (!rpc.Api.isSimulationSuccess(sim) || !sim.result) throw new Error(`deploy sim: ${simError(sim)}`);
    contract = Address.fromScVal(sim.result.retval).toString();
    await submit(rpc.assembleTransaction(tx0, sim).build(), [admin], 'deploy wrapper (constructor)', resources(sim));
  }
  say(`wrapper contract ${contract}`);
  const interfaceVersion = await view(admin.publicKey(), contract, 'version');
  if (interfaceVersion !== INTERFACE_VERSION) throw new Error(`the contract has interface version ${String(interfaceVersion)}, expected ${INTERFACE_VERSION}: rebuild the wasm`);
  if (quantum && (await wrapperIssuer(server, contract)) !== issuer.address) throw new Error('the wrapper has another issuer than the smart account');
  const C = addrXdrHex(contract);
  const baseCtx = { contract: C, network: NETWORK_ID, issuer_epoch: 1, auditor_epoch: 0, range_mode: 0 };

  // Issuer shadow ledger (what the issuer tracks off-chain; stroops).
  const shadow: Record<string, bigint> = { alice: 0n, bob: 0n };
  const issuerLog: Json[] = [];
  const holderLog: Json[] = [];

  // ---- register
  const regs: Record<string, Json> = {};
  for (const [name, kp, enc] of [
    ['alice', alice, aliceEnc],
    ['bob', bob, bobEnc],
  ] as const) {
    const r = ce('register', { secret: enc.secret, ctx: { ...baseCtx, from: addrXdrHex(kp.publicKey()) } });
    const { rec } = await invoke(
      kp,
      contract,
      'register_key',
      [new Address(kp.publicKey()).toScVal(), bytesVal(str(r.key)), bytesVal(str(r.pok))],
      `${name} register_key (PoK + issuer co-signature)`,
      { issuer, hash: str(r.context_hash) },
    );
    regs[name] = { key: r.key, context_hash: r.context_hash, tx: rec.hash };
    issuerLog.push({ step: `register ${name}`, decision: 'approved', context_hash: r.context_hash, tx: rec.hash, note: 'registered-wallets-only policy' });
  }

  // ---- wrap 1,000 DUSD into Alice's pending balance, then merge
  const wrapAmt = 1_000n * DEC;
  await invoke(
    alice,
    contract,
    'wrap',
    [new Address(alice.publicKey()).toScVal(), new Address(alice.publicKey()).toScVal(), i128(wrapAmt)],
    'alice wrap 1,000 DUSD (public amount)',
    undefined,
    [{ contract: sac, fn: 'transfer', args: [addr(alice.publicKey()), addr(contract), i128(wrapAmt)] }], // the token pull inside wrap
  );
  shadow.alice! += wrapAmt;
  await invoke(alice, contract, 'merge', [new Address(alice.publicKey()).toScVal(), xdr.ScVal.scvBytes(Buffer.alloc(0))], 'alice merge');
  {
    const st = await accountState(contract, alice.publicKey());
    const chk = ce('holder-check', { secret: aliceEnc.secret, available: st.available, balance: wrapAmt.toString() });
    holderLog.push({ holder: 'alice', step: 'after wrap + merge', claimed_balance: fmt(wrapAmt), check: 'C - s*D == b*G', ok: chk.ok, available: st.available, at_ledger: st.last_modified_ledger });
  }

  // ---- confidential transfers
  type Built = { amount: bigint; from_version: number; valid_until: number; ct: string; proof: string; ctx: string; fields: Record<string, xdr.ScVal>; data: xdr.ScVal; auditor?: string };
  /** The auditor's key as the contract holds it: payer and issuer both read it here. */
  async function auditorKey(who: string): Promise<string> {
    const info = (await view(assetIssuer.publicKey(), contract, 'auditor_info', [addr(who)])) as { key: Uint8Array } | null;
    if (!info) throw new Error(`no auditor ${who}`);
    return hex(info.key);
  }
  const named = (auditor?: string) => (auditor ? { auditor: addrXdrHex(auditor), auditor_epoch: 1 } : {});
  async function buildTransfer(amount: bigint, from: Keypair, to: Keypair, fromEnc: Json, toEnc: Json, aud?: { address: string; key: string }): Promise<Built> {
    const st = await accountState(contract, from.publicKey());
    const latest = await server.getLatestLedger();
    const valid_until = latest.sequence + 200;
    const ctx = { ...baseCtx, from: addrXdrHex(from.publicKey()), to: addrXdrHex(to.publicKey()), from_version: Number(st.version), valid_until, ...named(aud?.address) };
    const t = ce('transfer', { sender_key: fromEnc.public, receiver_key: toEnc.public, issuer_key: issuerEnc.public, amount: amount.toString(), ctx, ...(aud ? { auditor_key: aud.key } : {}) });
    const fields: Record<string, xdr.ScVal> = {
      ciphertexts: bytesVal(str(t.ciphertexts)),
      proof: bytesVal(str(t.proof)),
      range_proof: xdr.ScVal.scvBytes(Buffer.alloc(0)),
      from_version: u32(Number(st.version)),
      issuer_epoch: u32(1),
      auditor: aud ? addr(aud.address) : xdr.ScVal.scvVoid(), // always present (SPEC.md 14.3)
      auditor_epoch: u32(aud ? 1 : 0),
      valid_until_ledger: u32(valid_until),
      new_sender_hint: xdr.ScVal.scvBytes(Buffer.alloc(0)),
    };
    const data = xdr.ScVal.scvBytes(struct(fields).toXDR());
    return { amount, from_version: Number(st.version), valid_until, ct: str(t.ciphertexts), proof: str(t.proof), ctx: str(t.context_hash), fields, data, auditor: aud?.address };
  }
  async function issuerCheck(b: Built, from: Keypair, to: Keypair, fromEnc: Json, toEnc: Json, fromName: string): Promise<Json> {
    const key = b.auditor ? await auditorKey(b.auditor) : null; // from the contract, not from the payer
    const d = ce('issuer-check', {
      issuer_secret: issuerEnc.secret,
      sender_key: fromEnc.public,
      receiver_key: toEnc.public,
      ciphertexts: b.ct,
      proof: b.proof,
      sender_shadow_balance: (shadow[fromName] ?? 0n).toString(),
      ctx: { ...baseCtx, from: addrXdrHex(from.publicKey()), to: addrXdrHex(to.publicKey()), from_version: b.from_version, valid_until: b.valid_until, ...named(b.auditor) },
      ...(key ? { auditor_key: key } : {}),
    });
    if (d.context_hash !== b.ctx) throw new Error('issuer recomputed a different context hash');
    if (d.auditor !== (b.auditor ? addrXdrHex(b.auditor) : null) || d.auditor_key !== key) throw new Error('issuer checked another auditor than the payment names');
    return d;
  }
  const transfers: Json[] = [];
  const argsFor = (from: Keypair, to: Keypair, data: xdr.ScVal) => [new Address(from.publicKey()).toScVal(), new Address(to.publicKey()).toScVal(), data];

  // (a) refused off-chain: Alice tries to send more than her shadow balance
  {
    const b = await buildTransfer(5_000n * DEC, alice, bob, aliceEnc, bobEnc);
    const d = await issuerCheck(b, alice, bob, aliceEnc, bobEnc, 'alice');
    if (d.approve) throw new Error('issuer should refuse');
    issuerLog.push({ step: 'alice -> bob 5,000 DUSD (requested)', decision: 'refused', decrypted_amount: d.amount ? fmt(BigInt(str(d.amount))) : null, shadow_balance: fmt(shadow.alice!), reasons: d.reasons, proof_ok: d.proof_ok, limbs_in_range: d.limbs_in_range, context_hash: d.context_hash, tx: null, note: 'not signed, never submitted' });
  }

  /** The issuer's check, which must approve. */
  async function approve(b: Built): Promise<Json> {
    const d = await issuerCheck(b, alice, bob, aliceEnc, bobEnc, 'alice');
    if (!d.approve) throw new Error(`issuer refused a valid transfer: ${JSON.stringify(d.reasons)}`);
    return d;
  }
  /** Simulate an approved payment and sign the issuer's entry, without submitting. */
  async function probeAndSign(b: Built, d: Json): Promise<{ sim0: rpc.Api.SimulateTransactionSuccessResponse; unsigned: xdr.SorobanAuthorizationEntry; signed: xdr.SorobanAuthorizationEntry }> {
    const sim0 = await simulateTransfer(b);
    if (!rpc.Api.isSimulationSuccess(sim0)) throw new Error(`transfer probe: ${simError(sim0)}`);
    const issuerEntry = (sim0.result?.auth ?? []).find((e) => inspectAuthEntry(e).address === issuer.address);
    if (!issuerEntry) throw new Error('no issuer auth entry');
    const signed = await cosignEntry(issuerEntry, { issuer, hash: str(d.context_hash) }, contract, 'confidential_transfer');
    if (!quantum) return { sim0, unsigned: issuerEntry, signed };
    // The first simulation does not run the smart account, so it lacks the account's and the
    // verifier's footprint and cost. A rejected transaction must not fail for want of those.
    const args = argsFor(alice, bob, b.data);
    const full = await simulateTransfer(b, [sourceAuth(contract, 'confidential_transfer', args), signed]);
    if (!rpc.Api.isSimulationSuccess(full)) throw new Error(`signed transfer probe: ${simError(full)}`);
    return { sim0: full, unsigned: issuerEntry, signed };
  }
  /** Simulate Alice's payment. With no `auth` attached the RPC assumes every signature. */
  async function simulateTransfer(b: Built, auth?: xdr.SorobanAuthorizationEntry[]): Promise<rpc.Api.SimulateTransactionResponse> {
    const acct = await server.getAccount(alice.publicKey());
    const probe = new TransactionBuilder(acct, { fee: MAX_BID, networkPassphrase: PASSPHRASE })
      .addOperation(Operation.invokeContractFunction({ contract, function: 'confidential_transfer', args: argsFor(alice, bob, b.data), auth }))
      .setTimeout(120)
      .build();
    return server.simulateTransaction(probe);
  }
  /** Alice submits a payload the chain must reject; `signed` holds the issuer's entry, if any. */
  function reject(data: xdr.ScVal, signed: xdr.SorobanAuthorizationEntry[], like: rpc.Api.SimulateTransactionSuccessResponse, label: string, expected: string, extraReadOnly: xdr.LedgerKey[] = [], bad?: BadApproval): Promise<TxRecord> {
    const args = argsFor(alice, bob, data);
    return submitRejected(alice, contract, 'confidential_transfer', args, [sourceAuth(contract, 'confidential_transfer', args), ...signed], like, label, expected, extraReadOnly, bad);
  }
  const altered = (b: Built, change: Record<string, xdr.ScVal>) => xdr.ScVal.scvBytes(struct({ ...b.fields, ...change }).toXDR());
  /** Submit an approved payment and record what each party reads. */
  async function pay(b: Built, d: Json, label: string): Promise<{ rec: TxRecord; sim: rpc.Api.SimulateTransactionSuccessResponse }> {
    const { rec, sim } = await invoke(alice, contract, 'confidential_transfer', argsFor(alice, bob, b.data), label, { issuer, hash: str(d.context_hash) });
    shadow.alice! -= b.amount;
    shadow.bob! += b.amount;
    issuerLog.push({ step: `alice -> bob transfer`, decision: 'approved and co-signed', decrypted_amount: fmt(BigInt(str(d.amount))), limbs: d.limbs, limbs_in_range: d.limbs_in_range, proof_ok: d.proof_ok, shadow_balance_before: fmt(BigInt(str(d.sender_shadow_balance))), context_hash: d.context_hash, tx: rec.hash });
    const bobView = ce('holder-decrypt', { secret: bobEnc.secret, ciphertexts: b.ct, side: 'receiver' });
    const aliceView = ce('holder-decrypt', { secret: aliceEnc.secret, ciphertexts: b.ct, side: 'sender' });
    holderLog.push({ holder: 'bob', step: `incoming transfer ${rec.hash.slice(0, 8)}`, decrypted_amount: bobView.amount ? fmt(BigInt(str(bobView.amount))) : null, via: 'C_i - s*Dr_i, BSGS per 16-bit limb' });
    holderLog.push({ holder: 'alice', step: `outgoing transfer ${rec.hash.slice(0, 8)}`, decrypted_amount: aliceView.amount ? fmt(BigInt(str(aliceView.amount))) : null, via: 'C_i - s*Ds_i, BSGS per 16-bit limb' });
    transfers.push({
      tx: rec.hash,
      ledger: rec.ledger,
      from: alice.publicKey(),
      to: bob.publicKey(),
      ciphertexts: b.ct,
      ciphertext_bytes: b.ct.length / 2,
      proof: b.proof,
      proof_bytes: b.proof.length / 2,
      context_hash: b.ctx,
      auditor: b.auditor ?? null,
      from_version: b.from_version,
      valid_until_ledger: b.valid_until,
      simulated_cpu_instructions: rec.simulated_cpu_instructions,
      actual_cpu_instructions: rec.actual_cpu_instructions,
      fee_charged_stroops: rec.fee_charged_stroops,
    });
    return { rec, sim };
  }

  let firstValid: { b: Built; rec: TxRecord; sim: rpc.Api.SimulateTransactionSuccessResponse } | null = null;
  for (const amount of [250n * DEC + 5_000_000n, 120n * DEC]) {
    const b = await buildTransfer(amount, alice, bob, aliceEnc, bobEnc);
    const d = await approve(b);
    if (!firstValid) {
      // Rejection 1 and 2 use this payload before the real submission.
      const { sim0, unsigned, signed } = await probeAndSign(b, d);
      // (1) no issuer co-signature: only the sender's own authorisation is attached.
      await reject(b.data, [], sim0, 'REJECT: transfer without issuer co-signature', 'Error(Auth, InvalidAction) host auth failure (issuer require_auth_for_args)');
      // (2) proof bit flipped after the issuer signed the context hash.
      const proofBad = Buffer.from(b.proof, 'hex');
      const last = proofBad.length - 1; // a response scalar, so the point checks pass and the equation fails
      proofBad[last] = proofBad[last]! ^ 0x01;
      await reject(altered(b, { proof: xdr.ScVal.scvBytes(proofBad) }), [signed], sim0, 'REJECT: one proof bit flipped after the issuer signed', 'Error(Contract, #200) ProofInvalid');
      if (quantum) {
        // Four approvals that the issuer's account must refuse. The other payment is a real one: the
        // issuer checks and approves it here, and it is never sent.
        const other = await buildTransfer(60n * DEC, alice, bob, aliceEnc, bobEnc);
        const call = (x: Json) => issuerCall(contract, 'confidential_transfer', str(x.context_hash));
        const until = (await server.getLatestLedger()).sequence + 60;
        const otherDecision = await approve(other);
        const bad = await badApprovals(unsigned, call(d), call(otherDecision), quantum.signer, { account: issuer.address, validUntilLedger: until, networkPassphrase: PASSPHRASE });
        issuerLog.push({ step: 'alice -> bob transfer, signed for a refusal test', decision: 'approved, never sent', decrypted_amount: fmt(BigInt(str(otherDecision.amount))), limbs_in_range: otherDecision.limbs_in_range, proof_ok: otherDecision.proof_ok, shadow_balance_before: fmt(BigInt(str(otherDecision.sender_shadow_balance))), context_hash: otherDecision.context_hash, tx: null, note: "the issuer's signature for it is public: it is attached to another payment, in a transaction that the chain refuses" });
        for (const x of bad) await reject(b.data, [x.entry], sim0, x.label, "Error(Auth, InvalidAction) host auth failure (the issuer's account refused the signature)", [], x);
      }
    }
    const paid = await pay(b, d, 'alice -> bob confidential transfer');
    if (!firstValid) firstValid = { b, ...paid };
  }
  if (!firstValid) throw new Error('no transfer');

  // (3) replay of the first payload: its from_version is stale now.
  {
    await reject(firstValid.b.data, [], firstValid.sim, 'REJECT: replay of an already-applied payload', 'Error(Contract, #202) StaleVersion');
  }
  // (4) unregistered sender (funded, never registered) using a well-formed payload.
  {
    const args = argsFor(mallory, bob, firstValid.b.data);
    await submitRejected(mallory, contract, 'confidential_transfer', args, [sourceAuth(contract, 'confidential_transfer', args)], firstValid.sim, 'REJECT: transfer from an unregistered account', 'Error(Contract, #300) AccountNotRegistered', [accountKey(contract, mallory.publicKey())]);
  }

  // ---- payer-chosen auditor (SPEC.md section 14)
  const a1 = auditor1.publicKey();
  const a2 = auditor2.publicKey();
  const auditorRecs: TxRecord[] = [];
  for (const [name, kp, enc] of [
    ['auditor_1', auditor1, auditor1Enc],
    ['auditor_2', auditor2, auditor2Enc],
  ] as const) {
    const who = kp.publicKey();
    const r = ce('auditor-register', { secret: enc.secret, ctx: { ...baseCtx, issuer_epoch: 0, from: addrXdrHex(who) } });
    const { rec } = await invoke(kp, contract, 'register_auditor', [addr(who), bytesVal(str(r.key)), bytesVal(str(r.pok))], `${name} register_auditor (PoK, no issuer approval)`);
    if ((await auditorKey(who)) !== enc.public) throw new Error(`${name}: the contract holds another key`);
    regs[name] = { key: r.key, context_hash: r.context_hash, tx: rec.hash };
    auditorRecs.push(rec);
  }
  const auditAmt = 75n * DEC + 2_500_000n;
  const buildNamed = async (key?: string) => buildTransfer(auditAmt, alice, bob, aliceEnc, bobEnc, { address: a1, key: key ?? (await auditorKey(a1)) });
  const auditorKeys = (who: string) => [dataKey(contract, 'Auditor', who), dataKey(contract, 'AuditorGrant', alice.publicKey(), who)];

  // (5) auditor 1 is registered, but Alice has not granted it.
  await reject((await buildNamed()).data, [], firstValid.sim, 'REJECT: payment naming an auditor without a grant', 'Error(Contract, #602) AuditorNotGranted', auditorKeys(a1));
  // Auditor 2 is granted too, so that only the issuer's signature can stop the swap in (7).
  const grants: TxRecord[] = [];
  for (const who of [a1, a2]) {
    grants.push((await invoke(alice, contract, 'grant_auditor', [addr(alice.publicKey()), addr(who)], `alice grant_auditor ${who === a1 ? 'auditor_1' : 'auditor_2'}`)).rec);
  }

  // A payment that names auditor 1 but is made for auditor 2's key: a valid proof for the wrong key.
  const wrongKey = await buildNamed(await auditorKey(a2));
  const wrongKeyCheck = ce('verify', { sender_key: aliceEnc.public, receiver_key: bobEnc.public, issuer_key: issuerEnc.public, auditor_key: auditor2Enc.public, ciphertexts: wrongKey.ct, proof: wrongKey.proof, context_hash: wrongKey.ctx });
  if (!wrongKeyCheck.ok) throw new Error('the wrong-key proof should verify under auditor 2 key');
  const wrongKeyDecision = await issuerCheck(wrongKey, alice, bob, aliceEnc, bobEnc, 'alice');
  if (wrongKeyDecision.approve || wrongKeyDecision.proof_ok) throw new Error('issuer should refuse the wrong auditor key');
  const wrongKeySim = await simulateTransfer(wrongKey);
  const wrongKeyError = rpc.Api.isSimulationSuccess(wrongKeySim) ? 'simulation unexpectedly succeeded' : simError(wrongKeySim);
  if (!wrongKeyError.includes('Error(Contract, #200)')) throw new Error(`wrong auditor key: expected ProofInvalid, got: ${wrongKeyError}`);
  issuerLog.push({ step: "alice -> bob transfer naming auditor_1, made for auditor_2's key", decision: 'refused', reasons: wrongKeyDecision.reasons, proof_ok: false, context_hash: wrongKeyDecision.context_hash, tx: null, simulation_error: wrongKeyError, note: 'not signed, never submitted; the contract refuses it in simulation, where signatures are assumed' });

  const audited = await buildNamed();
  const auditedDecision = await approve(audited);
  {
    const { sim0, signed } = await probeAndSign(audited, auditedDecision);
    // (6) after the issuer signed, the proof is replaced by the one of another payload, made for
    // auditor 2's key. The ciphertexts stay those of this payment, so this shows that a proof made
    // for another payload is refused, not that the auditor's key alone causes the refusal; the
    // simulation above, where the whole payment was made for auditor 2's key, covers that.
    await reject(altered(audited, { proof: bytesVal(wrongKey.proof) }), [signed], sim0, "REJECT: proof taken from another payload (made for auditor_2's key)", 'Error(Contract, #200) ProofInvalid');
    // (7) after the issuer signed, the payment names auditor 2, which Alice also granted.
    await reject(altered(audited, { auditor: addr(a2) }), [signed], sim0, 'REJECT: auditor swapped after the issuer signed', 'Error(Auth, InvalidAction) host auth failure (issuer signed the hash that names auditor_1)', auditorKeys(a2));
  }
  const auditedPaid = await pay(audited, auditedDecision, 'alice -> bob confidential transfer naming auditor_1');

  // Both auditors try to open the payment from the contract event, read back over RPC.
  const seen = await transferEvent(contract, auditedPaid.rec);
  if (seen.auditor !== a1 || seen.auditor_epoch !== 1) throw new Error('the event does not name auditor 1 with epoch 1');
  const open = (enc: Json) => ce('auditor-decrypt', { secret: enc.secret, ciphertexts: seen.ciphertexts }).amount;
  const opened1 = open(auditor1Enc);
  const opened2 = open(auditor2Enc);
  if (opened1 !== auditAmt.toString()) throw new Error('auditor 1 did not read the amount of the payment');
  if (opened2 !== null) throw new Error('auditor 2 opened a payment that names auditor 1');
  const auditorLog = {
    source: 'ciphertexts of the ConfidentialTransfer event, read with getEvents over RPC',
    event: { tx: auditedPaid.rec.hash, ledger: auditedPaid.rec.ledger, auditor: seen.auditor, auditor_epoch: seen.auditor_epoch, ciphertext_bytes: seen.ciphertexts.length / 2, same_bytes_as_submitted: seen.ciphertexts === audited.ct },
    auditor_1: { opened: true, amount: fmt(auditAmt), matches_payment: true },
    auditor_2: { opened: false, amount: null },
    note: 'demo figures with throwaway keys',
  };
  say(`  auditor_1 opened ${fmt(auditAmt)} DUSD from the event; auditor_2 could not`);

  await invoke(alice, contract, 'revoke_auditor', [addr(alice.publicKey()), addr(a1)], 'alice revoke_auditor auditor_1');
  // (8) after the revoke, the next payment that names auditor 1 is refused.
  await reject((await buildNamed()).data, [], auditedPaid.sim, 'REJECT: payment naming a revoked auditor', 'Error(Contract, #602) AuditorNotGranted');

  const cost = (r: TxRecord) => ({
    tx: r.hash,
    ledger: r.ledger,
    simulated_cpu_instructions: r.simulated_cpu_instructions ?? null,
    actual_cpu_instructions: r.actual_cpu_instructions,
    actual_memory_bytes: r.actual_memory_bytes,
    tx_size_bytes: r.tx_size_bytes,
    fee_charged_stroops: r.fee_charged_stroops,
  });
  const costs = {
    note: 'actual figures come from the RPC diagnostic events; null when it does not return them',
    max_audited_cpu_instructions: MAX_AUDITED_CPU,
    register_auditor: cost(auditorRecs[0]!),
    grant_auditor: cost(grants[0]!),
    transfer_without_auditor: cost(firstValid.rec),
    transfer_with_auditor: cost(auditedPaid.rec),
  };
  {
    const { simulated_cpu_instructions: simulated, actual_cpu_instructions: actual } = costs.transfer_with_auditor;
    if (simulated === null || Math.max(simulated, actual ?? 0) > MAX_AUDITED_CPU) throw new Error(`audited payment costs ${simulated} (simulated), ${actual} (actual) instructions: over ${MAX_AUDITED_CPU}`);
  }

  // ---- Bob: decrypt pending, merge, check, unwrap 100 DUSD to his public account
  {
    const st = await accountState(contract, bob.publicKey());
    const p = ce('holder-pending', { secret: bobEnc.secret, pending: st.pending });
    const limbs = (p.limbs as (string | null)[]).map((x) => (x === null ? null : BigInt(x)));
    const total = limbs.reduce<bigint>((acc, l, i) => acc + (l ?? 0n) * (1n << BigInt(16 * i)), 0n);
    holderLog.push({ holder: 'bob', step: 'pending balance before merge', pending_credits: st.pending_credits, pending_limbs: limbs.map((l) => (l === null ? null : l.toString())), decrypted_amount: fmt(total), via: 'C - s*D per pending limb, BSGS up to 2^24' });
  }
  await invoke(bob, contract, 'merge', [new Address(bob.publicKey()).toScVal(), xdr.ScVal.scvBytes(Buffer.alloc(0))], 'bob merge');
  {
    const st = await accountState(contract, bob.publicKey());
    const chk = ce('holder-check', { secret: bobEnc.secret, available: st.available, balance: shadow.bob!.toString() });
    holderLog.push({ holder: 'bob', step: 'after merge', claimed_balance: fmt(shadow.bob!), check: 'C - s*D == b*G', ok: chk.ok, at_ledger: st.last_modified_ledger });
  }
  const unwrapAmt = 100n * DEC;
  {
    const st = await accountState(contract, bob.publicKey());
    const latest = await server.getLatestLedger();
    const valid_until = latest.sequence + 200;
    const ctx = ce('context-hash', { op: 'unwrap', ct: '', ctx: { ...baseCtx, from: addrXdrHex(bob.publicKey()), to: addrXdrHex(bob.publicKey()), from_version: Number(st.version), valid_until, amount: unwrapAmt.toString() } });
    approveUnwrap(shadow.bob!, unwrapAmt); // throws before anything is signed
    issuerLog.push({ step: 'bob unwrap 100 DUSD (public amount)', decision: 'approved and co-signed', shadow_balance_before: fmt(shadow.bob!), context_hash: ctx.context_hash });
    const payload = struct({
      from_version: u32(Number(st.version)),
      valid_until_ledger: u32(valid_until),
      new_hint: xdr.ScVal.scvBytes(Buffer.alloc(0)),
      range_proof: xdr.ScVal.scvBytes(Buffer.alloc(0)),
    });
    const { rec } = await invoke(
      bob,
      contract,
      'unwrap',
      [new Address(bob.publicKey()).toScVal(), new Address(bob.publicKey()).toScVal(), i128(unwrapAmt), xdr.ScVal.scvBytes(payload.toXDR())],
      'bob unwrap 100 DUSD to his public account',
      { issuer, hash: str(ctx.context_hash) },
    );
    (issuerLog[issuerLog.length - 1] as Json).tx = rec.hash;
    shadow.bob! -= unwrapAmt;
  }

  // ---- final reads
  const finalStates: Record<string, Json> = {
    alice: await accountState(contract, alice.publicKey()),
    bob: await accountState(contract, bob.publicKey()),
  };
  for (const [name, enc] of [
    ['alice', aliceEnc],
    ['bob', bobEnc],
  ] as const) {
    const chk = ce('holder-check', { secret: enc.secret, available: finalStates[name]!.available, balance: shadow[name]!.toString() });
    holderLog.push({ holder: name, step: 'final balance', claimed_balance: fmt(shadow[name]!), check: 'C - s*D == b*G', ok: chk.ok, at_ledger: finalStates[name]!.last_modified_ledger });
    if (!chk.ok) throw new Error(`${name} final balance check failed`);
  }
  const totalWrapped = BigInt(String(await view(admin.publicKey(), contract, 'total_wrapped')));
  const logHead = Buffer.from((await view(admin.publicKey(), contract, 'log_head')) as Uint8Array).toString('hex');
  const shadowTotal = shadow.alice! + shadow.bob!;
  const ruleAtEnd = await quantum?.readRule(); // after the last transaction of the run
  const latest = await server.getLatestLedger();

  // Events for the explorer view (from RPC; RPC retention is short, so they are recorded now).
  const firstLedger = Math.min(...txs.filter((t) => t.ledger > 0).map((t) => t.ledger));
  const ev = await server.getEvents({ startLedger: firstLedger, filters: [{ type: 'contract', contractIds: [contract] }], limit: 100 });
  const events = ev.events.map((e) => ({
    ledger: e.ledger,
    tx: e.txHash,
    topics: e.topic.map((t) => {
      const n = scValToNative(t);
      return typeof n === 'string' ? n : String(n);
    }),
    value_xdr: e.value.toXDR('base64'),
    value_bytes: e.value.toXDR().length,
    value: (() => {
      const n = scValToNative(e.value) as unknown;
      const conv = (x: unknown): unknown =>
        x instanceof Uint8Array ? Buffer.from(x).toString('hex') : typeof x === 'bigint' ? x.toString() : Array.isArray(x) ? x.map(conv) : x && typeof x === 'object' ? Object.fromEntries(Object.entries(x).map(([k, v]) => [k, conv(v)])) : x;
      return conv(n);
    })(),
  }));

  const run = {
    schema: 'sik-ce/testnet-run/v2',
    interface_version: interfaceVersion,
    banner: 'DEMO-ONLY. Testnet. Unaudited. Amounts are encrypted from the public; visible to the issuer; not zero-knowledge.',
    provenance: {
      kind: 'testnet',
      network_passphrase: PASSPHRASE,
      rpc: RPC_URL,
      rpc_version: version.version,
      protocol_version: network.protocolVersion,
      started_at: started,
      finished_at: new Date().toISOString(),
      final_ledger: latest.sequence,
      script: 'packages/engine-testnet/run.ts',
      ce_binary: 'target/debug/ce (sik-ce-client)',
      secrets: (OPTIONS.demoKeys
        ? 'All keys were generated in memory for this run and none are recorded here. The two auditor encryption keys were also written to a local folder for the demo; every other key was discarded at exit.'
        : 'All Stellar secret keys and encryption secrets were generated in memory for this run and discarded at exit; none are recorded here.') + (quantum ? " The issuer's ML-DSA-65 seed and secret key were made in memory too, and discarded at exit." : ''),
      demo_auditor_keys_written: OPTIONS.demoKeys !== null,
    },
    wasm: { bytes: wasm.length, sha256: wasmHash.toString('hex') },
    contract,
    sac,
    asset: { code: 'DUSD', issuer: assetIssuer.publicKey(), decimals: 7 },
    issuer_approval: quantum ? { ...quantum.approval, rule_at_end: ruleAtEnd } : { signature: 'ed25519', account: issuer.address },
    params: { ...initParams, max_total_wrapped: initParams.max_total_wrapped.toString(), max_unwrap_per_window: initParams.max_unwrap_per_window.toString(), large_unwrap_threshold: '0' },
    parties: {
      ...(quantum
        ? {
            issuer: { account: issuer.address, enc_key: issuerEnc.public, role: "the wrapper's issuer: a smart account with one ML-DSA-65 signer, co-signs; reads every amount" },
            asset_issuer: { account: assetIssuer.publicKey(), role: 'issues the classic asset DUSD (ed25519); approves nothing in the wrapper' },
          }
        : { issuer: { account: issuer.address, enc_key: issuerEnc.public, role: 'DUSD issuer and co-signer; reads every amount' } }),
      admin: { account: admin.publicKey(), role: 'deployer and admin' },
      alice: { account: alice.publicKey(), enc_key: aliceEnc.public, role: 'holder' },
      bob: { account: bob.publicKey(), enc_key: bobEnc.public, role: 'holder' },
      mallory: { account: mallory.publicKey(), role: 'funded, never registered' },
      auditor_1: { account: a1, enc_key: auditor1Enc.public, role: 'auditor named by alice; reads the payment that names it' },
      auditor_2: { account: a2, enc_key: auditor2Enc.public, role: 'auditor granted by alice, never named in an accepted payment' },
    },
    registrations: regs,
    transactions: txs,
    transfers,
    issuer_log: issuerLog,
    holder_log: holderLog,
    auditor_log: auditorLog,
    costs,
    reconciliation: {
      total_wrapped_onchain: totalWrapped.toString(),
      issuer_shadow_total: shadowTotal.toString(),
      matches: totalWrapped === shadowTotal,
      shadow: Object.fromEntries(Object.entries(shadow).map(([k, v]) => [k, v.toString()])),
    },
    log_head: logHead,
    final_states: finalStates,
    events,
  };
  const json = JSON.stringify(run, null, 2) + '\n';
  SECRETS.assertAbsent(json, 'the run file, which was not written'); // see secrets.ts for what this finds
  say(`checked: the ${SECRETS.size} secret keys of this run are not in the run file or in any line printed (as hex, base64 or S... keys)`);
  if (OPTIONS.out) {
    mkdirSync(dirname(OPTIONS.out), { recursive: true });
    writeFileSync(OPTIONS.out, json);
    say(`wrote ${OPTIONS.out} (the committed recording is unchanged)`);
  } else {
    const dir = join(ROOT, 'fixtures/confidential-engine', quantum ? 'testnet-run-ml-dsa' : 'testnet-run-v2');
    mkdirSync(dir, { recursive: true });
    const file = join(dir, `run-${started.slice(0, 19).replaceAll(':', '-')}Z.json`);
    writeFileSync(file, json, { flag: 'wx' });
    copyFileSync(file, join(dir, 'latest.json'));
    say(`recorded ${file}`);
  }
  if (OPTIONS.demoKeys) {
    const paths = writeDemoKeys(OPTIONS.demoKeys, contract, [
      { file: 'auditor-1.json', address: a1, secret: str(auditor1Enc.secret) },
      { file: 'auditor-2.json', address: a2, secret: str(auditor2Enc.secret) },
    ]);
    for (const p of paths) say(`demo auditor key ${p}`);
  }
  say(`total_wrapped ${fmt(totalWrapped)} DUSD; issuer shadow total ${fmt(shadowTotal)}; match ${run.reconciliation.matches}`);

  // ---- with --live: payments that the page asks for, until this program is stopped (live/)
  if (!OPTIONS.live) return;
  live = true;
  const auditors = { 1: a1, 2: a2 };
  const inTemplate = new Set([...auditedPaid.sim.transactionData.build().resources.footprint.readOnly].map((k) => k.toXDR('base64')));
  const session = await liveSession<Built>({
    contract,
    from: alice.publicKey(),
    to: bob.publicKey(),
    auditors,
    balance: () => shadow.alice!,
    record: (amount) => {
      shadow.alice! -= amount;
      shadow.bob! += amount;
    },
    isAllowed: async (who) => {
      const granted = await view(alice.publicKey(), contract, 'is_auditor_granted', [addr(alice.publicKey()), addr(who)]);
      return typeof granted === 'boolean' ? granted : fail('is_auditor_granted did not answer true or false');
    },
    build: async (amount, who) => buildTransfer(amount, alice, bob, aliceEnc, bobEnc, who ? { address: who, key: await auditorKey(who) } : undefined),
    check: async (b) => {
      const d = await issuerCheck(b, alice, bob, aliceEnc, bobEnc, 'alice');
      return { approve: d.approve === true, sufficient: d.sufficient === true, amount: d.amount === null ? null : str(d.amount), hash: str(d.context_hash) };
    },
    refusal: async (b) => {
      const sim = await simulateTransfer(b);
      return rpc.Api.isSimulationSuccess(sim) ? null : simError(sim);
    },
    send: async (b, hash) => (await invoke(alice, contract, 'confidential_transfer', argsFor(alice, bob, b.data), 'alice -> bob confidential transfer', { issuer, hash })).rec,
    // The audited payment of the run is the template: the same work, with the keys of this auditor.
    sendRefused: (b, who) => reject(b.data, [], auditedPaid.sim, 'REFUSED: payment naming an auditor who is not allowed', NOT_GRANTED, auditorKeys(who).filter((k) => !inTemplate.has(k.toXDR('base64')))),
    event: (tx) => transferEvent(contract, tx),
    holds: async (version, balance) => {
      for (let i = 0; i < 20; i++) {
        const st = await accountState(contract, alice.publicKey());
        if (st.version === version) return ce('holder-check', { secret: aliceEnc.secret, available: st.available, balance: balance.toString() }).ok === true;
        await sleep(1000); // an RPC node may lag behind the ledger
      }
      throw new Error('testnet did not show the new state of the account');
    },
    setAllowed: async (who, allow) => (await invoke(alice, contract, allow ? 'grant_auditor' : 'revoke_auditor', [addr(alice.publicKey()), addr(who)], `alice ${allow ? 'grant_auditor' : 'revoke_auditor'} ${who === a1 ? 'auditor_1' : 'auditor_2'}`)).rec,
    report: (e) => console.error(`  problem: ${reason(e)}`),
  });
  const api = await startLive({ ...OPTIONS.live, session, check: SECRETS });
  const end = () => void api.close().then(() => process.exit(0)); // the keys were in memory only
  for (const signal of ['SIGINT', 'SIGTERM'] as const) process.on(signal, end);
  say('live session ready');
}

main().catch((e: unknown) => {
  console.error(reason(e));
  process.exit(1);
});
