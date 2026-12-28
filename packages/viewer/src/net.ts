// SPDX-License-Identifier: Apache-2.0
import { setDefaultAutoSelectFamilyAttemptTimeout } from 'node:net';

/** Node's default per-address connect attempt timeout for dual-stack hosts is short; on the slow
 * link this project was scaffolded on (about 20 KiB/s) `fetch` to raw.githubusercontent.com failed
 * with ETIMEDOUT while curl succeeded. A longer attempt timeout fixed it (measured 2026-10-31).
 * Idempotent; affects only connection attempt timing. */
export function tuneNetwork(attemptTimeoutMs = 2000): void {
  setDefaultAutoSelectFamilyAttemptTimeout(attemptTimeoutMs);
}
