// SPDX-License-Identifier: Apache-2.0
// Gate G-ZK banner. Every output this tool produces (CLI streams, JSON documents, CSV/Markdown
// exports, disclosure packages) MUST carry it. Do not shorten, reword or make it optional;
// see SPEC.md section 2 (CV-002 enforces this with tests).

/** One-line form, used as a CSV comment row, a JSON field and a log prefix. */
export const GZK_BANNER_LINE =
  'G-ZK: on-chain proofs for this token are NOT zero-knowledge until a ZK verifier is merged and audited (OZ audit finding CR-03). ' +
  'Amounts are encrypted from the public, not private. Testnet only. Unaudited tooling.';

/** Multi-line form for terminals and Markdown. */
export const GZK_BANNER_LINES: readonly string[] = [
  'G-ZK NOTICE',
  'On-chain proofs for this token are NOT zero-knowledge until a ZK verifier is merged upstream and audited',
  '(OpenZeppelin audit finding CR-03; the verifier implements only the non-ZK UltraHonk flavour).',
  'Amounts are encrypted from the public, not private. Proofs already published stay exposed.',
  'This tool is TESTNET-ONLY, DEMO-ONLY and unaudited. It never uploads keys or decrypted data.',
];

/** Banner as a single block of text. */
export function bannerBlock(prefix = ''): string {
  return GZK_BANNER_LINES.map((l) => `${prefix}${l}`).join('\n');
}

/** First line of a CSV file: a comment row. Importers that cannot skip it use `--csv-no-banner`
 * together with the mandatory sidecar (SPEC section 9.4). */
export function csvBannerRow(): string {
  return `# ${GZK_BANNER_LINE}`;
}

/** True if `text` carries the banner marker. Used by tests and by the disclosure verifier. */
export function hasBanner(text: string): boolean {
  return text.includes('G-ZK') && text.includes('NOT zero-knowledge');
}
