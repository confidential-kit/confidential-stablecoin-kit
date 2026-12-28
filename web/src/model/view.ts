// SPDX-License-Identifier: Apache-2.0
// What each party can read of the same payments. Pure.
import type { Accepted, AppData, Role } from './data.ts';

export interface Reading {
  /** Null: this party cannot read it. */
  amount: string | null;
  why: string;
}

const nameOf = (data: AppData, address: string) => data.names[address] ?? address;

/** What `role` reads of one accepted payment: from the decryptions of the recorded run, or for a payment of this session as withSession says. */
export function reading(data: AppData, p: Accepted, role: Role): Reading {
  const auditor = p.auditor && nameOf(data, p.auditor);
  switch (role) {
    case 'public':
      return { amount: null, why: 'Only encrypted copies' };
    case 'payer':
      return p.from === data.payer ? { amount: p.opened.payer, why: `Sent by ${nameOf(data, data.payer)}` } : { amount: null, why: `Sent by ${nameOf(data, p.from)}` };
    case 'auditor':
      if (p.auditor === data.auditor && p.opened.auditor !== null) return { amount: p.opened.auditor, why: `Names ${auditor}${p.session ? ', opened here' : ''}` };
      if (p.session && p.auditor === data.auditor) return { amount: null, why: `Names ${auditor}, not opened here` };
      return { amount: null, why: auditor ? `Names ${auditor}` : 'Names no auditor' };
    case 'issuer':
      return { amount: p.opened.issuer, why: "Has the issuer's copy" };
  }
}

export const ROLES: Role[] = ['public', 'payer', 'auditor', 'issuer'];

/** How many of the accepted payments `role` can read. */
export const readable = (data: AppData, role: Role): number => data.accepted.filter((p) => reading(data, p, role).amount !== null).length;
