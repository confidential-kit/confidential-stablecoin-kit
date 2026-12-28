// SPDX-License-Identifier: Apache-2.0
import { ViewerError } from './errors.ts';

/** The only network this tool accepts at v0.8.0 of stellar-confidential (testnet only). */
export const NETWORK = 'testnet' as const;
export const TESTNET_PASSPHRASE = 'Test SDF Network ; September 2015';

/** Public testnet Soroban RPC used for read-only calls by default (override with --rpc).
 * getHealth on 2026-10-31: ledgerRetentionWindow 120960 (about 7 days). [P] */
export const DEFAULT_TESTNET_RPC = 'https://soroban-testnet.stellar.org';

/** Pinned upstream the decoder and vectors are written against. */
export const UPSTREAM = {
  repo: 'https://github.com/OpenZeppelin/stellar-contracts',
  tag: 'v0.8.0',
  commit: 'ddc327eb92d63709436da3a8455f641c2d5476c5',
  circuitsPath: 'packages/confidential/circuits',
  vectorsPath: 'packages/confidential/circuits/lib/testdata',
} as const;

/** Reject anything that is not testnet. Mainnet is out of scope (G-VALUE, ADR-0003). */
export function assertTestnet(passphraseOrName: string): void {
  const ok = passphraseOrName === NETWORK || passphraseOrName === TESTNET_PASSPHRASE;
  if (!ok) {
    throw new ViewerError(
      'E_NETWORK_NOT_TESTNET',
      `only testnet is supported (got "${passphraseOrName}"); stellar-confidential v0.8.0 is testnet-only and its amounts are encrypted from the public, not zero-knowledge (gate G-ZK)`,
    );
  }
}
