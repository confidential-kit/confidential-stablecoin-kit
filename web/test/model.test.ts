// SPDX-License-Identifier: Apache-2.0
// Pure logic of the page: who reads what, key files, results, CSV, the live check. No browser.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { cell, openedCsv, toCsv } from '../src/model/csv.ts';
import { buildData, errorName, tidyAmount, type RawRun, type Role } from '../src/model/data.ts';
import { KEY_KIND, parseKey } from '../src/model/key.ts';
import { compareEvents } from '../src/model/live.ts';
import { formatUnits, openAll, type CeWeb } from '../src/model/open.ts';
import { Failure, ask, checkAmount, findAsked, issuerRefusalWords, parseUnits, readAuditor, readPay, readState, refusalName, withHashes, withSession, type SessionState } from '../src/model/session.ts';
import { readable, reading } from '../src/model/view.ts';

const rawText = readFileSync(new URL('../../fixtures/confidential-engine/testnet-run-v2/latest.json', import.meta.url), 'utf8');
const raw = (): RawRun => JSON.parse(rawText) as RawRun;
const data = buildData(raw());
const view = (role: Role) => data.accepted.map((p) => reading(data, p, role));

// ---- who reads what

test('the public reads no amount, and its view holds none', () => {
  assert.equal(readable(data, 'public'), 0);
  const shown = JSON.stringify(view('public'));
  for (const p of data.accepted) assert.ok(!shown.includes(p.opened.issuer));
});

test('payer and issuer read every amount, the auditor only the payment that names it', () => {
  assert.deepEqual([readable(data, 'payer'), readable(data, 'auditor'), readable(data, 'issuer')], [3, 1, 3]);
  assert.deepEqual(view('issuer').map((r) => r.amount), ['75.25', '120', '250.5']);
  assert.deepEqual(view('auditor').map((r) => r.amount), ['75.25', null, null]);
  assert.deepEqual(view('auditor').map((r) => r.why), ['Names auditor 1', 'Names no auditor', 'Names no auditor']);
});

test('the payer reads only payments sent from that account', () => {
  const other = { ...data, payer: 'GOTHER' };
  assert.equal(readable(other, 'payer'), 0);
});

test('every refused payment has plain words, an error name and a transaction', () => {
  assert.equal(data.refused.length, 8);
  assert.equal(data.refused[0]!.why, 'The auditor it names was revoked.');
  assert.deepEqual([data.refused[0]!.error, data.refused[0]!.code], ['AuditorNotGranted', 'Error(Contract, #602)']);
  for (const r of data.refused) assert.match(r.tx, /^[0-9a-f]{64}$/);
  const replaced = data.refused.find((r) => r.tx.startsWith('8fca8087'))!;
  assert.equal(replaced.why, 'The proof is from another payment.');
  assert.equal(data.refused.filter((r) => data.names[r.from] === 'mallory').length, 1);
});

test('the two refusals of the issuer are not mixed with the ledger', () => {
  assert.equal(data.notSubmitted.length, 2);
  assert.equal(data.notSubmitted[0]!.what, 'alice to bob, 5,000 DUSD');
});

test('the runner label of the replaced proof is understood in its old and its new form', () => {
  const run = raw();
  const t = run.transactions.find((x) => x.label === "REJECT: proof made for another auditor's key")!;
  t.label = "REJECT: proof taken from another payload (made for auditor_2's key)";
  assert.deepEqual(buildData(run).refused, data.refused);
});

test('a recording without the field was signed with ed25519, by the issuer of that run', () => {
  assert.equal(raw().issuer_approval, undefined);
  assert.deepEqual(data.approval, { signature: 'ed25519', account: raw().parties.issuer!.account, verifier: null });
});

test('an ML-DSA run names the account and the verifier, and its refusals have plain words', () => {
  const run = raw();
  run.issuer_approval = { signature: 'ML-DSA-65', account: 'CACCOUNT', verifier: 'CVERIFIER' };
  const labels: [string, string, string][] = [
    ['approved with another ML-DSA key', 'Error(Contract, #3003) ExternalVerificationFailed', 'ExternalVerificationFailed'],
    ["one bit of the issuer's ML-DSA signature flipped", 'Error(Crypto, InvalidInput) ML-DSA signature does not verify', 'Crypto: InvalidInput'],
    ["issuer's ML-DSA signature taken from another payment", 'Error(Crypto, InvalidInput) ML-DSA signature does not verify', 'Crypto: InvalidInput'],
    ['approved with an ed25519 key', 'Error(Contract, #3002) UnvalidatedContext: the rule does not list this signer', 'UnvalidatedContext'],
  ];
  const like = run.transactions.find((t) => t.expected_rejection)!;
  const hash = (i: number) => String(i).repeat(64);
  run.transactions.push(...labels.map(([label, cause], i) => ({ ...like, hash: hash(i), label: `REJECT: ${label}`, expected_rejection: "Error(Auth, InvalidAction) host auth failure (the issuer's account refused the signature)", rejection_cause: cause })));
  const built = buildData(run);
  assert.deepEqual(built.approval, { signature: 'ML-DSA-65', account: 'CACCOUNT', verifier: 'CVERIFIER' });
  assert.equal(built.refused.length, 12);
  for (const [i, [, cause, name]] of labels.entries()) {
    const r = built.refused.find((x) => x.tx === hash(i))!;
    assert.deepEqual([r.error, r.code], [name, `Error(Auth, InvalidAction), caused by ${/^Error\([^)]+\)/.exec(cause)![0]}`]);
    assert.match(r.why, /^[A-Z].+\.$/);
  }
});

test('a run file that the page cannot describe stops the build', () => {
  const change = (f: (r: RawRun) => void) => () => {
    const r = raw();
    f(r);
    buildData(r);
  };
  assert.throws(change((r) => (r.schema = 'x')), /schema/);
  assert.throws(change((r) => (r.issuer_approval = { signature: 'other', account: 'C' })), /unknown issuer signature/);
  assert.throws(change((r) => (r.transactions.find((t) => t.expected_rejection)!.label = 'REJECT: new case')), /no plain words/);
  assert.throws(change((r) => (r.auditor_log.auditor_1.amount = '1.0000000')), /different amounts/);
  assert.throws(change((r) => (r.issuer_log.find((l) => l.tx && l.decrypted_amount)!.decrypted_amount = null)), /issuer did not open/);
});

test('amounts and error names', () => {
  assert.deepEqual(['250.5000000', '1000.0000000', '1234567.0000001', '0.5000000'].map(tidyAmount), ['250.5', '1,000', '1,234,567.0000001', '0.5']);
  assert.deepEqual([752_500_000n, 1n, 0n, 10_000_000n].map((v) => formatUnits(v)), ['75.25', '0.0000001', '0', '1']);
  assert.equal(errorName('Error(Auth, InvalidAction) host auth failure'), 'Auth: InvalidAction');
  assert.throws(() => errorName('something else'));
});

// ---- key files

const SECRET = '0f'.repeat(32);
const file = (over: Record<string, unknown> = {}) => JSON.stringify({ kind: KEY_KIND, address: data.auditor, secret: SECRET, contract: data.contract, ...over });
const error = (text: string) => {
  const r = parseKey(text);
  assert.ok(!r.ok);
  return r.error;
};

test('a key file and a pasted key are read', () => {
  const fromFile = parseKey(`\n${file()}\n`);
  assert.ok(fromFile.ok);
  assert.deepEqual([...fromFile.key.secret], Array(32).fill(15));
  assert.equal(fromFile.key.address, data.auditor);
  const pasted = parseKey(` ${SECRET.toUpperCase()} `);
  assert.ok(pasted.ok);
  assert.deepEqual([pasted.key.address, pasted.key.contract], [null, null]);
});

test('anything else gives a plain error that does not repeat the input', () => {
  assert.match(error(''), /no key/);
  assert.match(error('S' + 'A'.repeat(55)), /Stellar secret key/);
  assert.match(error(SECRET.slice(1)), /not an auditor key/);
  assert.match(error('{"kind":'), /not complete JSON/);
  assert.match(error(file({ kind: 'sik-ce/holder-key/v1' })), /not an auditor key file/);
  assert.match(error(file({ secret: SECRET + '00' })), /secret in the key file/);
  assert.match(error(file({ address: 'bob' })), /auditor address/);
  assert.match(error(file({ contract: data.auditor })), /contract address/);
  for (const bad of [SECRET.slice(1), file({ secret: SECRET + '00' }), file({ kind: 'x' })]) assert.ok(!error(bad).includes(SECRET.slice(2)));
});

// ---- opening, with a stand-in for the module that records what it holds

function fakeModule(answer: number, amount = 752_500_000n) {
  const memory = new WebAssembly.Memory({ initial: 1 });
  const freed: number[] = [];
  let next = 8;
  const ce: CeWeb = {
    memory,
    ce_alloc: (len) => {
      const ptr = next;
      next += len;
      return ptr;
    },
    ce_free: (ptr, len) => {
      new Uint8Array(memory.buffer).fill(0, ptr, ptr + len);
      freed.push(len);
    },
    ce_open_payment: (_s, _c, _l, out) => {
      if (answer === 0) new DataView(memory.buffer).setBigUint64(out, amount, true);
      return answer;
    },
  };
  return { ce, freed, memory };
}
const key = (address: string | null) => ({ secret: new Uint8Array(32).fill(7), address, contract: data.contract });
const statuses = (answer: number, address: string | null) => openAll(fakeModule(answer).ce, key(address), data.accepted).map((r) => r.status);

test('"opened" is said only when the module opened it', () => {
  assert.deepEqual(statuses(0, data.auditor), ['opened', 'no-auditor', 'no-auditor']);
  assert.deepEqual(statuses(1, data.auditor), ['not-this-key', 'no-auditor', 'no-auditor']);
  assert.deepEqual(statuses(1, null), ['not-this-key', 'no-auditor', 'no-auditor']);
  assert.deepEqual(statuses(1, 'GOTHER'), ['another-auditor', 'no-auditor', 'no-auditor']);
});

test('the secret is wiped in the module and in the page, also when the module refuses', () => {
  for (const answer of [0, 1, 2]) {
    const { ce, freed, memory } = fakeModule(answer);
    const k = key(data.auditor);
    if (answer === 2) assert.throws(() => openAll(ce, k, data.accepted), /not a valid auditor key/);
    else openAll(ce, k, data.accepted);
    assert.deepEqual(freed.sort((a, b) => a - b), [8, 32, 1792]);
    assert.ok(new Uint8Array(memory.buffer).every((b) => b === 0));
    assert.ok(k.secret.every((b) => b === 0));
  }
});

// ---- CSV

test('the CSV holds only opened payments', () => {
  const [named, ...rest] = data.accepted;
  const csv = openedCsv(data, [{ tx: named!.tx, status: 'opened', amount: 752_500_000n }, ...rest.map((p) => ({ tx: p.tx, status: 'no-auditor' as const, amount: null }))]);
  const lines = csv.trimEnd().split('\r\n');
  assert.equal(lines.length, 2);
  assert.equal(lines[1], `2026-12-27T23:04:50.000Z,6477806,${named!.from},${named!.to},${named!.auditor},75.25,DUSD,${named!.tx},${data.contract}`);
});

test('no cell can start a formula or break out of its cell', () => {
  for (const c of ['=', '+', '-', '@', '\t', '\r']) assert.equal(cell(`${c}1`).replace(/^"/, '')[0], "'", JSON.stringify(c));
  assert.equal(cell('=A1,"x"'), `"'=A1,""x"""`);
  assert.equal(toCsv([['a,b', 'c\nd', '1.5']]), '"a,b","c\nd",1.5\r\n');
});

// ---- live check

const events = () => data.accepted.map((p) => ({ txHash: p.tx, value: p.eventXdr }));
const at = '2026-12-28T00:00:00.000Z';

test('testnet events are compared byte for byte', () => {
  assert.deepEqual(compareEvents({ result: { events: events(), latestLedger: 9, oldestLedger: 1 } }, data.accepted, at), { state: 'match', latestLedger: 9, at });
  const changed = events();
  changed[1]!.value = changed[1]!.value.replace(/^./, 'B');
  assert.deepEqual(compareEvents({ result: { events: changed, latestLedger: 9 } }, data.accepted, at), { state: 'differs', latestLedger: 9, at, differing: [data.accepted[1]!.tx] });
});

test('events that the RPC no longer keeps are reported as gone, other errors as errors', () => {
  assert.deepEqual(compareEvents({ error: { message: 'startLedger must be within the ledger range: 7000000 - 7120000' } }, data.accepted, at), { state: 'gone' });
  assert.deepEqual(compareEvents({ result: { events: [], latestLedger: 7_120_000, oldestLedger: 7_000_000 } }, data.accepted, at), { state: 'gone' });
  assert.throws(() => compareEvents({ error: { message: 'busy' } }, data.accepted, at), /busy/);
  assert.throws(() => compareEvents({}, data.accepted, at), /empty answer/);
});

// ---- the live session of "Send a payment"

const address = (name: string) => Object.entries(data.names).find(([, n]) => n === name)![0];
const sample = data.accepted[0]!; // real ciphertexts and event of the recorded run
const paid = (i: number, auditor: string | null) => ({ tx: String(i).repeat(64), ledger: 6_480_000 + i, time: '2026-12-28T09:00:00Z', from: data.payer, to: address('bob'), auditor, ciphertexts: sample.ciphertexts, eventXdr: sample.eventXdr, amount: '12.5000000' });
const session = (over: Partial<SessionState> = {}): SessionState => ({
  contract: data.contract,
  asset: 'DUSD',
  balance: '554.25',
  auditors: [1, 2].map((id) => ({ id: id as 1 | 2, address: address(`auditor ${id}`), allowed: id === 1 })),
  payments: [paid(1, address('auditor 1')), paid(2, address('auditor 2')), paid(3, null)],
  refused: [{ tx: '4'.repeat(64), ledger: 6_480_004, time: '2026-12-28T09:01:00Z', from: data.payer, to: address('bob'), auditor: address('auditor 2'), code: 'Error(Contract, #602) AuditorNotGranted' }],
  stopped: null,
  ...over,
});

test('an amount is checked with the limits of the program that sends it', () => {
  for (const [typed, units] of [['12.5', 125_000_000n], [' 1 ', 10_000_000n], ['0.0000001', 1n], ['1000000', 10_000_000_000_000n]] as const) assert.deepEqual(checkAmount(typed), { ok: true, units });
  for (const typed of ['', ' ', '0', '0.0', '-1', '+1', '1e3', '1,000', '.5', '5.', 'NaN', '0x10', '1.00000001', '1000000.0000001', '1 2', '١']) assert.equal(checkAmount(typed).ok, false, JSON.stringify(typed));
  assert.equal(parseUnits(formatUnits(5_542_500_001n)), 5_542_500_001n);
});

test('session payments come before the recorded run, newest first, and each role reads what it may', () => {
  const all = withSession(data, session(), new Map());
  assert.deepEqual(all.accepted.slice(0, 4).map((p) => [p.tx[0], p.session ?? false]), [['3', true], ['2', true], ['1', true], [data.accepted[0]!.tx[0], false]]);
  assert.deepEqual([readable(all, 'public'), readable(all, 'payer'), readable(all, 'auditor'), readable(all, 'issuer')], [0, 6, 1, 6]);
  assert.deepEqual(reading(all, all.accepted[2]!, 'auditor'), { amount: null, why: 'Names auditor 1, not opened here' });
  assert.deepEqual([all.refused[0]!.why, all.refused[0]!.error], ['Names auditor 2, who is not allowed.', 'AuditorNotGranted']);
  assert.equal(all.refused.length, data.refused.length + 1);
  assert.equal(withSession(data, null, new Map()), data);
});

test('the auditor view shows a session amount only after the page opened it', () => {
  const all = withSession(data, session(), new Map([['1'.repeat(64), '12.5']]));
  assert.deepEqual(reading(all, all.accepted[2]!, 'auditor'), { amount: '12.5', why: 'Names auditor 1, opened here' });
  assert.equal(readable(all, 'auditor'), 2);
});

test('refusals have a name and plain words', () => {
  assert.deepEqual(['Error(Contract, #602) AuditorNotGranted', 'Error(Contract, #602)', 'AuditorNotGranted', 'Error(Auth, InvalidAction)'].map(refusalName), ['AuditorNotGranted', 'AuditorNotGranted', 'AuditorNotGranted', 'Error(Auth, InvalidAction)']);
  const over = issuerRefusalWords({ units: 9_000_000_000n, auditor: 1, reason: 'over-balance', balance: '554.2500000' }, 'DUSD');
  assert.deepEqual(over, { what: 'alice to bob, 900 DUSD, naming auditor 1', why: "The issuer's record showed 554.25 DUSD for alice." });
  assert.equal(issuerRefusalWords({ units: 1n, auditor: null, reason: 'other', balance: '1' }, 'DUSD').why, 'A check before signing did not pass.');
});

test('an answer with a wrong shape is refused, not shown', () => {
  assert.deepEqual(readState(session()), session());
  for (const bad of [null, {}, { ...session(), balance: 'x' }, { ...session(), payments: [{ ...paid(1, null), tx: 'javascript:1' }] }, { ...session(), payments: [{ ...paid(1, null), ciphertexts: 'zz' }] }, { ...session(), auditors: [{ id: 3, address: data.auditor, allowed: true }] }]) assert.throws(() => readState(bad));
  assert.throws(() => readPay({ outcome: 'other', balance: '1' }));
  assert.throws(() => readAuditor({ auditor: 1, allowed: 'yes', tx: null }));
  assert.deepEqual(readPay({ outcome: 'refused-by-issuer', reason: 'over-balance', balance: '1' }), { outcome: 'refused-by-issuer', reason: 'over-balance', balance: '1' });
});

test('a request says which kind of failure it met, and an answer that is not understood is never a result', async () => {
  const answer = (status: number, body: string) => (async () => new Response(body, { status })) as typeof fetch;
  const failure = async (get: typeof fetch) => {
    const e = await ask('pay', readPay, { amount: '1', auditor: null }, get).then(() => null, (x: unknown) => x);
    assert.ok(e instanceof Failure);
    return [e.kind, e.message];
  };
  const lost = ['lost', 'The demo on this computer did not answer.'];
  assert.deepEqual(await failure(answer(409, '{"error":"Busy."}')), ['busy', 'Busy.']);
  assert.deepEqual(await failure(answer(503, '{"error":"Stopped."}')), ['stopped', 'Stopped.']);
  assert.deepEqual(await failure(answer(400, '{"error":"No."}')), ['refused', 'No.']);
  assert.deepEqual(await failure(answer(500, 'Internal server error')), lost);
  assert.deepEqual(await failure(answer(200, '{"outcome":"accepted"}')), lost);
  assert.deepEqual(await failure((() => Promise.reject(new TypeError('failed to fetch'))) as typeof fetch), lost);
  let sent: [unknown, RequestInit | undefined] | null = null;
  await ask('auditor', readAuditor, { auditor: 2, allowed: true }, (async (url, init) => ((sent = [url, init]), new Response('{"auditor":2,"allowed":true,"tx":null}'))) as typeof fetch);
  assert.deepEqual([sent![0], sent![1]?.method, sent![1]?.body], ['/api/auditor', 'POST', '{"auditor":2,"allowed":true}']);
});

test('after a lost answer, a payment is taken for the one asked for only with its amount and auditor', () => {
  const s = session();
  const known = new Set([s.payments[1]!.tx, s.payments[2]!.tx, s.refused[0]!.tx]); // new: 12.5 for auditor 1
  assert.equal(findAsked(s, known, { units: 125_000_000n, auditor: 1 }), s.payments[0]);
  assert.equal(findAsked(s, known, { units: 125_000_001n, auditor: 1 }), 'others');
  assert.equal(findAsked(s, known, { units: 125_000_000n, auditor: 2 }), 'others');
  assert.equal(findAsked(s, known, { units: 125_000_000n, auditor: null }), 'others');
  const all = new Set([...s.payments, ...s.refused].map((x) => x.tx));
  assert.equal(findAsked(s, all, { units: 125_000_000n, auditor: 1 }), 'nothing');
  all.delete(s.refused[0]!.tx); // a refusal does not say its amount
  assert.equal(findAsked(s, all, { units: 125_000_000n, auditor: 2 }), 'others');
});

test('a transaction hash in a sentence is found, and nothing else', () => {
  const tx = 'ab'.repeat(32);
  assert.deepEqual(withHashes(`On the ledger (transaction ${tx}), but not checked.`), ['On the ledger (transaction ', { tx }, '), but not checked.']);
  for (const plain of ['No hash.', tx.slice(1), `${tx}0`, tx.toUpperCase()]) assert.deepEqual(withHashes(plain), [plain]);
});
