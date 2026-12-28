// SPDX-License-Identifier: Apache-2.0
// The run shown by this build, prepared by vite.config.ts from the run file.
import raw from 'virtual:run';
import type { AppData } from './model/data';
import type { Provenance } from './ui/kit';

export const run: AppData = raw;
/** This page was built by a running `pnpm demo` that can send payments. */
export const live: boolean = raw.live;

/** The issuer's signature in this run, in words. */
export const quantumIssuer = run.approval.signature === 'ML-DSA-65';
export const issuerSignature = quantumIssuer ? 'a quantum-resistant signature (ML-DSA-65)' : 'an ed25519 signature';

export const nameOf = (address: string): string => run.names[address] ?? address;
export const explorerTx = (hash: string) => `https://stellar.expert/explorer/testnet/tx/${hash}`;
export const explorerContract = (id: string) => `https://stellar.expert/explorer/testnet/contract/${id}`;

/** Where the recorded figures come from. */
export const recorded = (ledger = run.finalLedger, note?: string): Provenance => ({
  kind: 'testnet',
  ledger,
  date: run.startedAt.slice(0, 10),
  source: `recorded run of contract ${run.contract}`,
  note,
});
