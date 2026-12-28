// SPDX-License-Identifier: Apache-2.0
// Adapter over brozorec/stellar-confidential-token-sdk (MIT, v0.3.0, commit aad17069...).
// Not installed at scaffold time: a pnpm git install of it did not finish in 280 s on the
// scaffold author's link (see PROVENANCE.md). CV-004/CV-005 do the install spike and the adapter.
import { NotImplemented } from '../errors.ts';
import type { CryptoBackend } from './port.ts';

export const OZ_SDK_PIN = {
  repo: 'https://github.com/brozorec/stellar-confidential-token-sdk',
  commit: 'aad17069714713bcb36fa376d0f2a87743e8e2a7',
  version: '0.3.0',
  licence: 'MIT',
  node: '>=20',
  note: 'depends on @stellar/stellar-sdk ^14.2.0 (this project uses ^17.3), @aztec/bb.js 0.87.0, @noir-lang/noir_js 1.0.0-beta.11',
} as const;

export function loadOzSdkBackend(): Promise<CryptoBackend> {
  throw new NotImplemented('CV-005');
}
