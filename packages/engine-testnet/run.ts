// SPDX-License-Identifier: Apache-2.0
// confidential-engine testnet run (CE-002 partial, CE-007, CE-038 subset). DEMO-ONLY.
//
// What it does, on Stellar TESTNET only (G-VALUE: no mainnet; the passphrase is asserted):
//   1. generates throwaway Stellar keypairs and encryption keys in memory (G-SECRETS: never
//      written, never logged), funds them with friendbot;
//   2. issues a demo asset DUSD, deploys its SAC, uploads and deploys the wrapper contract;
//   3. registers Alice and Bob (key proof of knowledge + issuer co-signature), wraps, merges,
//      runs two confidential transfers (issuer re-verifies, decrypts, checks, then co-signs),
//      merges Bob, unwraps;
//   4. submits four transactions the chain must reject (no issuer co-signature, a proof byte
//      flipped after signing, a replayed payload, an unregistered sender);
//   5. records hashes, ledgers, fees, simulated CPU, events, and final account entries to
//      fixtures/confidential-engine/testnet-run/run-<date>.json. Amounts decrypted during the run are recorded with the
//      party that decrypted them; the keys are discarded when the process exits.
//
// Amounts are encrypted from the public; visible to the issuer; not zero-knowledge (G-ZK).
//
// Usage: (pnpm install at the repo root; cd packages/engine-testnet && node run.ts)  [needs ../../target/debug/ce and the wasm]

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync, copyFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  Address,
  Asset,
  BASE_FEE,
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

const server = new rpc.Server(RPC_URL);
const NETWORK_ID = createHash('sha256').update(PASSPHRASE).digest('hex');
const DEC = 10_000_000n; // DUSD has 7 decimals (classic asset)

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
  if (r.status !== 0 || 'error' in parsed) throw new Error(`ce ${op}: ${String(parsed.error)}`);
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
const fmt = (stroops: bigint): string => {
  const neg = stroops < 0n;
  const s = (neg ? -stroops : stroops).toString().padStart(8, '0');
  return `${neg ? '-' : ''}${s.slice(0, -7)}.${s.slice(-7)}`;
};

async function friendbot(pub: string): Promise<void> {
  for (let i = 0; i < 4; i++) {
    const r = await fetch(`${FRIENDBOT}?addr=${encodeURIComponent(pub)}`);
    if (r.ok) return;
    await sleep(1500);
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
  simulation_error?: string;
  expected_rejection?: string;
}

const txs: TxRecord[] = [];

async function poll(hash: string): Promise<rpc.Api.GetTransactionResponse> {
  for (let i = 0; i < 60; i++) {
    const r = await server.getTransaction(hash);
    if (r.status !== rpc.Api.GetTransactionStatus.NOT_FOUND) return r;
    await sleep(1000);
  }
  throw new Error(`timeout waiting for ${hash}`);
}

async function submit(tx: Transaction, kp: Keypair[], label: string, extra: Partial<TxRecord> = {}): Promise<TxRecord> {
  for (const k of kp) tx.sign(k);
  const sent = await server.sendTransaction(tx);
  if (sent.status === 'ERROR') {
    throw new Error(`${label}: send error ${sent.errorResult?.toXDR('base64') ?? ''}`);
  }
  const r = await poll(sent.hash);
  const ok = r.status === rpc.Api.GetTransactionStatus.SUCCESS;
  const res = 'resultXdr' in r && r.resultXdr ? r.resultXdr : undefined;
  const rec: TxRecord = {
    label,
    hash: sent.hash,
    status: ok ? 'SUCCESS' : 'FAILED',
    ledger: 'ledger' in r ? Number(r.ledger) : 0,
    created_at: 'createdAt' in r ? new Date(Number(r.createdAt) * 1000).toISOString() : '',
    fee_charged_stroops: res ? res.feeCharged.toString() : 'unknown',
    ...extra,
  };
  txs.push(rec);
  console.log(`  ${rec.status.padEnd(7)} ${label}  ledger ${rec.ledger}  fee ${rec.fee_charged_stroops}  ${rec.hash}`);
  return rec;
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

/** Simulate, sign the issuer's auth entries (if any), re-simulate with signed auth, submit. */
async function invoke(
  source: Keypair,
  contract: string,
  fn: string,
  args: xdr.ScVal[],
  label: string,
  issuer?: Keypair,
): Promise<{ rec: TxRecord; sim: rpc.Api.SimulateTransactionSuccessResponse; auth: xdr.SorobanAuthorizationEntry[] }> {
  const acct = await server.getAccount(source.publicKey());
  const op0 = Operation.invokeContractFunction({ contract, function: fn, args });
  const tx0 = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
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
      const signer = issuer && who === issuer.publicKey() ? issuer : who === source.publicKey() ? source : null;
      if (!signer) throw new Error(`${label}: unexpected signer ${who}`);
      auth.push(await authorizeEntry(e, signer, latest.sequence + 60, PASSPHRASE));
    } else {
      auth.push(e);
    }
  }
  const acct1 = await server.getAccount(source.publicKey());
  const op1 = Operation.invokeContractFunction({ contract, function: fn, args, auth });
  const tx1 = new TransactionBuilder(acct1, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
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

/**
 * Submit a transaction the chain is expected to reject, using the footprint and resources of a
 * comparable valid simulation (a failing simulation returns none). First simulates it to record
 * the RPC's error text, then submits it so the rejection is on the ledger.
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
): Promise<TxRecord> {
  const acct = await server.getAccount(source.publicKey());
  const op = Operation.invokeContractFunction({ contract, function: fn, args, auth });
  const probe = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
    .addOperation(op)
    .setTimeout(120)
    .build();
  const sim = await server.simulateTransaction(probe);
  const simulation_error = rpc.Api.isSimulationSuccess(sim) ? 'simulation unexpectedly succeeded' : simError(sim);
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
    fee: (BigInt(BASE_FEE) + resourceFee).toString(),
    networkPassphrase: PASSPHRASE,
  })
    .addOperation(op)
    .setSorobanData(data)
    .setTimeout(120)
    .build();
  const rec = await submit(tx, [source], label, {
    simulation_error,
    expected_rejection: expected,
    declared_resource_fee_stroops: resourceFee.toString(),
  });
  if (rec.status !== 'FAILED') throw new Error(`${label}: expected the chain to reject it`);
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

function accountKey(contract: string, who: string): xdr.LedgerKey {
  return xdr.LedgerKey.contractData(
    new xdr.LedgerKeyContractData({
      contract: new Address(contract).toScAddress(),
      key: xdr.ScVal.scvVec([xdr.ScVal.scvSymbol('Account'), new Address(who).toScVal()]),
      durability: xdr.ContractDataDurability.fromName('persistent'),
    }),
  );
}

async function accountState(contract: string, who: string): Promise<Json> {
  const r = await server.getLedgerEntries(accountKey(contract, who));
  const e = r.entries[0];
  if (!e) throw new Error(`no account entry for ${who}`);
  const d = e.val;
  if (d.type !== 'contractData') throw new Error('unexpected ledger entry type');
  const v = scValToNative(d.contractData.val) as Record<string, unknown>;
  const hex = (b: unknown) => Buffer.from(b as Uint8Array).toString('hex');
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
  const tx = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
    .addOperation(Operation.invokeContractFunction({ contract, function: fn, args }))
    .setTimeout(60)
    .build();
  const sim = await server.simulateTransaction(tx);
  if (!rpc.Api.isSimulationSuccess(sim) || !sim.result) throw new Error(`view ${fn} failed`);
  return scValToNative(sim.result.retval);
}

// ------------------------------------------------------------------ run

async function main(): Promise<void> {
  const started = new Date().toISOString();
  const version = await server.getVersionInfo();
  const network = await server.getNetwork();
  if (network.passphrase !== PASSPHRASE) throw new Error('RPC is not testnet (G-VALUE)');
  console.log(`testnet RPC ${RPC_URL} protocol ${network.protocolVersion}`);

  // Throwaway identities (G-SECRETS): in memory only.
  const issuer = Keypair.random();
  const admin = Keypair.random();
  const alice = Keypair.random();
  const bob = Keypair.random();
  const mallory = Keypair.random();
  console.log('funding throwaway accounts with friendbot');
  for (const k of [issuer, admin, alice, bob, mallory]) await friendbot(k.publicKey());

  const issuerEnc = ce('keygen', { kind: 'issuer' });
  const aliceEnc = ce('keygen', { kind: 'holder' });
  const bobEnc = ce('keygen', { kind: 'holder' });

  // Demo asset DUSD, issued by the issuer account; SAC deployed.
  const dusd = new Asset('DUSD', issuer.publicKey());
  console.log('issuing DUSD and deploying its SAC');
  await classic(alice, [Operation.changeTrust({ asset: dusd })], 'alice trustline DUSD');
  await classic(bob, [Operation.changeTrust({ asset: dusd })], 'bob trustline DUSD');
  await classic(
    issuer,
    [Operation.payment({ destination: alice.publicKey(), asset: dusd, amount: '2500' })],
    'issuer pays alice 2,500 DUSD (public)',
  );
  const sac = dusd.contractId(PASSPHRASE);
  {
    const acct = await server.getAccount(issuer.publicKey());
    const tx0 = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
      .addOperation(Operation.createStellarAssetContract({ asset: dusd }))
      .setTimeout(120)
      .build();
    const sim = await server.simulateTransaction(tx0);
    if (!rpc.Api.isSimulationSuccess(sim)) throw new Error(`SAC deploy sim: ${simError(sim)}`);
    await submit(rpc.assembleTransaction(tx0, sim).build(), [issuer], 'deploy DUSD SAC', resources(sim));
  }

  // Upload and deploy the wrapper.
  const wasm = readFileSync(WASM);
  const wasmHash = createHash('sha256').update(wasm).digest();
  console.log(`uploading wasm (${wasm.length} B, sha256 ${wasmHash.toString('hex')})`);
  {
    const acct = await server.getAccount(admin.publicKey());
    const tx0 = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
      .addOperation(Operation.uploadContractWasm({ wasm }))
      .setTimeout(120)
      .build();
    const sim = await server.simulateTransaction(tx0);
    if (!rpc.Api.isSimulationSuccess(sim)) throw new Error(`upload sim: ${simError(sim)}`);
    await submit(rpc.assembleTransaction(tx0, sim).build(), [admin], 'upload wrapper wasm', resources(sim));
  }
  const initParams = {
    admin: admin.publicKey(),
    issuer: issuer.publicKey(),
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
    const tx0 = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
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
  console.log(`wrapper contract ${contract}`);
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
      issuer,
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
  );
  shadow.alice! += wrapAmt;
  await invoke(alice, contract, 'merge', [new Address(alice.publicKey()).toScVal(), xdr.ScVal.scvBytes(Buffer.alloc(0))], 'alice merge');
  {
    const st = await accountState(contract, alice.publicKey());
    const chk = ce('holder-check', { secret: aliceEnc.secret, available: st.available, balance: wrapAmt.toString() });
    holderLog.push({ holder: 'alice', step: 'after wrap + merge', claimed_balance: fmt(wrapAmt), check: 'C - s*D == b*G', ok: chk.ok, available: st.available, at_ledger: st.last_modified_ledger });
  }

  // ---- confidential transfers
  type Built = { amount: bigint; from_version: number; valid_until: number; ct: string; proof: string; ctx: string; fields: Record<string, xdr.ScVal>; data: xdr.ScVal };
  async function buildTransfer(amount: bigint, from: Keypair, to: Keypair, fromEnc: Json, toEnc: Json): Promise<Built> {
    const st = await accountState(contract, from.publicKey());
    const latest = await server.getLatestLedger();
    const valid_until = latest.sequence + 200;
    const ctx = { ...baseCtx, from: addrXdrHex(from.publicKey()), to: addrXdrHex(to.publicKey()), from_version: Number(st.version), valid_until };
    const t = ce('transfer', { sender_key: fromEnc.public, receiver_key: toEnc.public, issuer_key: issuerEnc.public, amount: amount.toString(), ctx });
    const fields: Record<string, xdr.ScVal> = {
      ciphertexts: bytesVal(str(t.ciphertexts)),
      proof: bytesVal(str(t.proof)),
      range_proof: xdr.ScVal.scvBytes(Buffer.alloc(0)),
      from_version: u32(Number(st.version)),
      issuer_epoch: u32(1),
      auditor_epoch: u32(0),
      valid_until_ledger: u32(valid_until),
      new_sender_hint: xdr.ScVal.scvBytes(Buffer.alloc(0)),
    };
    const data = xdr.ScVal.scvBytes(struct(fields).toXDR());
    return { amount, from_version: Number(st.version), valid_until, ct: str(t.ciphertexts), proof: str(t.proof), ctx: str(t.context_hash), fields, data };
  }
  function issuerCheck(b: Built, from: Keypair, to: Keypair, fromEnc: Json, toEnc: Json, fromName: string): Json {
    const d = ce('issuer-check', {
      issuer_secret: issuerEnc.secret,
      sender_key: fromEnc.public,
      receiver_key: toEnc.public,
      ciphertexts: b.ct,
      proof: b.proof,
      sender_shadow_balance: (shadow[fromName] ?? 0n).toString(),
      ctx: { ...baseCtx, from: addrXdrHex(from.publicKey()), to: addrXdrHex(to.publicKey()), from_version: b.from_version, valid_until: b.valid_until },
    });
    if (d.context_hash !== b.ctx) throw new Error('issuer recomputed a different context hash');
    return d;
  }
  const transfers: Json[] = [];
  const argsFor = (from: Keypair, to: Keypair, data: xdr.ScVal) => [new Address(from.publicKey()).toScVal(), new Address(to.publicKey()).toScVal(), data];

  // (a) refused off-chain: Alice tries to send more than her shadow balance
  {
    const b = await buildTransfer(5_000n * DEC, alice, bob, aliceEnc, bobEnc);
    const d = issuerCheck(b, alice, bob, aliceEnc, bobEnc, 'alice');
    if (d.approve) throw new Error('issuer should refuse');
    issuerLog.push({ step: 'alice -> bob 5,000 DUSD (requested)', decision: 'refused', decrypted_amount: d.amount ? fmt(BigInt(str(d.amount))) : null, shadow_balance: fmt(shadow.alice!), reasons: d.reasons, proof_ok: d.proof_ok, limbs_in_range: d.limbs_in_range, context_hash: d.context_hash, tx: null, note: 'not signed, never submitted' });
  }

  let firstValid: { b: Built; sim: rpc.Api.SimulateTransactionSuccessResponse } | null = null;
  for (const amount of [250n * DEC + 5_000_000n, 120n * DEC]) {
    const b = await buildTransfer(amount, alice, bob, aliceEnc, bobEnc);
    const d = issuerCheck(b, alice, bob, aliceEnc, bobEnc, 'alice');
    if (!d.approve) throw new Error(`issuer refused a valid transfer: ${JSON.stringify(d.reasons)}`);

    if (!firstValid) {
      // Rejection 1 and 2 use this payload before the real submission.
      const args = argsFor(alice, bob, b.data);
      const acct = await server.getAccount(alice.publicKey());
      const probe = new TransactionBuilder(acct, { fee: BASE_FEE, networkPassphrase: PASSPHRASE })
        .addOperation(Operation.invokeContractFunction({ contract, function: 'confidential_transfer', args }))
        .setTimeout(120)
        .build();
      const sim0 = await server.simulateTransaction(probe);
      if (!rpc.Api.isSimulationSuccess(sim0)) throw new Error(`transfer probe: ${simError(sim0)}`);
      // (1) no issuer co-signature: only the sender's own authorisation is attached.
      await submitRejected(alice, contract, 'confidential_transfer', args, [sourceAuth(contract, 'confidential_transfer', args)], sim0, 'REJECT: transfer without issuer co-signature', 'host auth failure (issuer require_auth_for_args)');
      // (2) proof byte flipped after the issuer signed the context hash.
      const latest = await server.getLatestLedger();
      const issuerEntry = (sim0.result?.auth ?? []).find((e) => inspectAuthEntry(e).address === issuer.publicKey());
      if (!issuerEntry) throw new Error('no issuer auth entry');
      const signed = await authorizeEntry(issuerEntry, issuer, latest.sequence + 60, PASSPHRASE);
      const proofBad = Buffer.from(b.proof, 'hex');
      const last = proofBad.length - 1; // a response scalar, so the point checks pass and the equation fails
      proofBad[last] = proofBad[last]! ^ 0x01;
      const badArgs = argsFor(alice, bob, xdr.ScVal.scvBytes(struct({ ...b.fields, proof: xdr.ScVal.scvBytes(proofBad) }).toXDR()));
      await submitRejected(alice, contract, 'confidential_transfer', badArgs, [sourceAuth(contract, 'confidential_transfer', badArgs), signed], sim0, 'REJECT: one proof bit flipped after the issuer signed', 'Error(Contract, #200) ProofInvalid');
    }

    const { rec, sim } = await invoke(alice, contract, 'confidential_transfer', argsFor(alice, bob, b.data), `alice -> bob confidential transfer`, issuer);
    if (!firstValid) firstValid = { b, sim };
    shadow.alice! -= amount;
    shadow.bob! += amount;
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
      from_version: b.from_version,
      valid_until_ledger: b.valid_until,
      simulated_cpu_instructions: rec.simulated_cpu_instructions,
      fee_charged_stroops: rec.fee_charged_stroops,
    });
  }
  if (!firstValid) throw new Error('no transfer');

  // (3) replay of the first payload: its from_version is stale now.
  {
    const args = argsFor(alice, bob, firstValid.b.data);
    await submitRejected(alice, contract, 'confidential_transfer', args, [sourceAuth(contract, 'confidential_transfer', args)], firstValid.sim, 'REJECT: replay of an already-applied payload', 'Error(Contract, #202) StaleVersion');
  }
  // (4) unregistered sender (funded, never registered) using a well-formed payload.
  {
    const args = argsFor(mallory, bob, firstValid.b.data);
    await submitRejected(mallory, contract, 'confidential_transfer', args, [sourceAuth(contract, 'confidential_transfer', args)], firstValid.sim, 'REJECT: transfer from an unregistered account', 'Error(Contract, #300) AccountNotRegistered', [accountKey(contract, mallory.publicKey())]);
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
    const ok = shadow.bob! >= unwrapAmt;
    issuerLog.push({ step: 'bob unwrap 100 DUSD (public amount)', decision: ok ? 'approved and co-signed' : 'refused', shadow_balance_before: fmt(shadow.bob!), context_hash: ctx.context_hash });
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
      issuer,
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
    schema: 'sik-ce/testnet-run/v1',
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
      secrets: 'All Stellar secret keys and encryption secrets were generated in memory for this run and discarded at exit; none are recorded here.',
    },
    wasm: { bytes: wasm.length, sha256: wasmHash.toString('hex') },
    contract,
    sac,
    asset: { code: 'DUSD', issuer: issuer.publicKey(), decimals: 7 },
    params: { ...initParams, max_total_wrapped: initParams.max_total_wrapped.toString(), max_unwrap_per_window: initParams.max_unwrap_per_window.toString(), large_unwrap_threshold: '0' },
    parties: {
      issuer: { account: issuer.publicKey(), enc_key: issuerEnc.public, role: 'DUSD issuer and co-signer; reads every amount' },
      admin: { account: admin.publicKey(), role: 'deployer and admin' },
      alice: { account: alice.publicKey(), enc_key: aliceEnc.public, role: 'holder' },
      bob: { account: bob.publicKey(), enc_key: bobEnc.public, role: 'holder' },
      mallory: { account: mallory.publicKey(), role: 'funded, never registered' },
    },
    registrations: regs,
    transactions: txs,
    transfers,
    issuer_log: issuerLog,
    holder_log: holderLog,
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
  const dir = join(ROOT, 'fixtures/confidential-engine/testnet-run');
  mkdirSync(dir, { recursive: true });
  const file = join(dir, `run-${started.slice(0, 10)}.json`);
  writeFileSync(file, JSON.stringify(run, null, 2) + '\n');
  copyFileSync(file, join(dir, 'latest.json'));
  console.log(`recorded ${file}`);
  console.log(`total_wrapped ${fmt(totalWrapped)} DUSD; issuer shadow total ${fmt(shadowTotal)}; match ${run.reconciliation.matches}`);
}

main().catch((e: unknown) => {
  console.error(e instanceof Error ? e.message : e);
  process.exit(1);
});
