// SPDX-License-Identifier: Apache-2.0

/** Thrown by every unimplemented function. The ticket id is the contract: grep TASKS.md for it. */
export class NotImplemented extends Error {
  readonly ticket: string;
  constructor(ticket: string) {
    super(`NotImplemented(${ticket})`);
    this.name = 'NotImplemented';
    this.ticket = ticket;
  }
}

/** Stable machine-readable error codes (SPEC section 10). */
export type ErrorCode =
  | 'E_USAGE'
  | 'E_NETWORK_NOT_TESTNET'
  | 'E_KEY_SOURCE'
  | 'E_KEY_PERMISSIONS'
  | 'E_KEY_IN_ARGV'
  | 'E_SOURCE_UNAVAILABLE'
  | 'E_RETENTION_GAP'
  | 'E_INCOMPLETE_HISTORY'
  | 'E_DECODE'
  | 'E_UNKNOWN_EVENT'
  | 'E_BACKEND_NONCONFORMANT'
  | 'E_CONSISTENCY_MISMATCH'
  | 'E_SCOPE'
  | 'E_PACKAGE_INTEGRITY'
  | 'E_PROOF_INVALID'
  | 'E_SCHEMA';

export class ViewerError extends Error {
  readonly code: ErrorCode;
  constructor(code: ErrorCode, message: string) {
    super(`${code}: ${message}`);
    this.name = 'ViewerError';
    this.code = code;
  }
}
