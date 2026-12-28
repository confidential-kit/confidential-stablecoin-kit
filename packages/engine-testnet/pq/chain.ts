// SPDX-License-Identifier: Apache-2.0
// What the runner reads from testnet about the issuer's smart account. Read-only. DEMO-ONLY.
import { Contract, scValToNative, xdr, type rpc } from '@stellar/stellar-sdk';
import { PQ_TESTNET } from './issuer.ts';

type Reader = Pick<rpc.Server, 'getLedgerEntries'>;

/** Ledgers that everything must stay live for: more than one hour, a run takes about five minutes. */
const MARGIN = 1000;

const codeKey = (sha256: string) => xdr.LedgerKey.contractCode(new xdr.LedgerKeyContractCode({ hash: Buffer.from(sha256, 'hex') }));

function instanceOf(data: xdr.LedgerEntryData): xdr.ScContractInstance {
  if (data.type !== 'contractData' || data.contractData.val.type !== 'scvContractInstance') throw new Error('not a contract instance');
  return data.contractData.val.instance;
}

/**
 * Throws unless pq-kit's account code and verifier are on testnet, will stay live for the run, and
 * the verifier contract runs the Wasm that we expect. Soroban archives entries that nobody extends.
 */
export async function checkPqContracts(server: Reader): Promise<void> {
  const verifierKey = new Contract(PQ_TESTNET.verifier).getFootprint();
  const wanted: [string, xdr.LedgerKey][] = [
    ["the smart account's code", codeKey(PQ_TESTNET.accountWasmSha256)],
    ["the ML-DSA verifier's code", codeKey(PQ_TESTNET.verifierWasmSha256)],
    [`the ML-DSA verifier contract ${PQ_TESTNET.verifier}`, verifierKey],
  ];
  const { entries, latestLedger } = await server.getLedgerEntries(...wanted.map(([, key]) => key));
  for (const [what, key] of wanted) {
    const entry = entries.find((e) => e.key.toXDR('base64') === key.toXDR('base64'));
    if (!entry || (entry.liveUntilLedgerSeq ?? 0) < latestLedger + MARGIN) {
      throw new Error(`--quantum-issuer cannot run: ${what} is not live on testnet (${entry ? `live until ledger ${entry.liveUntilLedgerSeq}, now ${latestLedger}` : 'archived or missing'}). In pq-kit, "pnpm run keep-alive" restores it. Nothing was funded or sent.`);
    }
    if (key !== verifierKey) continue;
    const executable = instanceOf(entry.val).executable;
    const runs = executable.type === 'contractExecutableWasm' ? Buffer.from(executable.wasmHash.value).toString('hex') : executable.type;
    if (runs !== PQ_TESTNET.verifierWasmSha256) throw new Error(`--quantum-issuer cannot run: ${what} runs ${runs}, expected ${PQ_TESTNET.verifierWasmSha256}. Nothing was funded or sent.`);
  }
}

/** The address that must approve payments, from the wrapper's own storage (`Config.issuer`). */
export async function wrapperIssuer(server: Reader, contract: string): Promise<string> {
  const entry = (await server.getLedgerEntries(new Contract(contract).getFootprint())).entries[0];
  if (!entry) throw new Error(`no contract ${contract}`);
  const config = (instanceOf(entry.val).storage ?? []).find((e) => (scValToNative(e.key) as unknown[])[0] === 'Config');
  if (!config) throw new Error(`contract ${contract} has no Config`);
  return String((scValToNative(config.val) as { issuer: unknown }).issuer);
}
