// SPDX-License-Identifier: Apache-2.0
// Browser test of the built page. DEMO-ONLY. Makes a key and an audited payment locally with `ce`,
// puts the payment into a copy of the recorded run in a temporary folder, builds the page for that
// run, and opens the payment in Chrome. Then it builds the page as `pnpm demo` does and sends
// payments through a stand-in for the program behind it (mock-api.mjs). No testnet, and the folder
// is deleted at the end.
//
//   PLAYWRIGHT_CORE=<path of playwright-core> node test/browser.mjs [--shots <dir>]
//
// playwright-core is not a dependency of this repository; CHROME names the browser to use
// (default /usr/bin/google-chrome).
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { startMock } from './mock-api.mjs';

const WEB = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ROOT = resolve(WEB, '..');
const CE = process.env.CE_BIN ?? join(ROOT, 'target/debug/ce');
const CHROME = process.env.CHROME ?? '/usr/bin/google-chrome';
const PORT = Number(process.env.PORT ?? 4339);
const shotsAt = process.argv.indexOf('--shots');
const SHOTS = shotsAt > 0 ? resolve(process.argv[shotsAt + 1]) : null;

let chromium;
try {
  ({ chromium } = createRequire(import.meta.url)(process.env.PLAYWRIGHT_CORE ?? 'playwright-core'));
} catch {
  console.error('playwright-core not found. Set PLAYWRIGHT_CORE to the folder of an installed copy.');
  process.exit(1);
}

const tmp = mkdtempSync(join(tmpdir(), 'csk-web-'));
const vite = join(WEB, 'node_modules/.bin/vite');

function ce(op, request) {
  const r = spawnSync(CE, [op], { input: JSON.stringify(request), encoding: 'utf8' });
  assert.equal(r.status, 0, `ce ${op}: ${r.stdout}${r.error ?? ''}`);
  return JSON.parse(r.stdout);
}

/** The recorded run, with its audited payment replaced by one made here for a key made here. */
function localRun() {
  const run = JSON.parse(readFileSync(join(ROOT, 'fixtures/confidential-engine/testnet-run-v2/latest.json'), 'utf8'));
  const audited = run.events.find((e) => e.value.auditor);
  const addr = '00000012' + '00'.repeat(8) + '11'.repeat(32);
  const right = ce('keygen', { kind: 'auditor' });
  const wrong = ce('keygen', { kind: 'auditor' });
  const [sender, receiver, issuer] = ['holder', 'holder', 'issuer'].map((kind) => ce('keygen', { kind }).public);
  /** Real ciphertexts of an amount, for auditor 1 (`right`), auditor 2 (`wrong`) or none. */
  const encrypt = (units, auditor) =>
    ce('transfer', {
      sender_key: sender,
      receiver_key: receiver,
      issuer_key: issuer,
      ...(auditor && { auditor_key: [right, wrong][auditor - 1].public }),
      amount: String(units),
      ctx: { contract: addr, network: '22'.repeat(32), issuer_epoch: 1, range_mode: 0, from: addr, to: addr, from_version: 1, valid_until: 1000, ...(auditor && { auditor_epoch: 1, auditor: addr }) },
    }).ciphertexts;
  audited.value.ciphertexts = encrypt(752_500_000n, 1);
  run.provenance.demo_auditor_keys_written = true;
  writeFileSync(join(tmp, 'run.json'), JSON.stringify(run));
  const keyFile = (name, address, secret, contract = run.contract) => {
    const path = join(tmp, name);
    writeFileSync(path, JSON.stringify({ kind: 'sik-ce/demo-auditor-key/v1', address, secret, contract }), { mode: 0o600 });
    return path;
  };
  const [a1, a2] = [run.parties.auditor_1.account, run.parties.auditor_2.account];
  return {
    run,
    encrypt,
    secrets: [right.secret, wrong.secret],
    files: {
      right: keyFile('auditor-1.json', a1, right.secret),
      other: keyFile('auditor-2.json', a2, wrong.secret),
      wrong: keyFile('wrong.json', a1, wrong.secret),
      otherContract: keyFile('other-contract.json', a1, right.secret, run.sac),
    },
  };
}

function build(site, env = {}) {
  const built = spawnSync(vite, ['build', '--outDir', join(tmp, site), '--logLevel', 'warn'], { cwd: WEB, env: { ...process.env, SIK_RUN: join(tmp, 'run.json'), ...env }, encoding: 'utf8' });
  assert.equal(built.status, 0, built.stdout + built.stderr);
}

async function serve(site = 'site', port = PORT, env = {}) {
  const child = spawn(vite, ['preview', '--outDir', join(tmp, site), '--port', String(port), '--strictPort'], { cwd: WEB, env: { ...process.env, ...env }, stdio: 'ignore' });
  const url = `http://127.0.0.1:${port}/`;
  for (let i = 0; i < 50; i++) {
    if (await fetch(url).then((r) => r.ok, () => false)) return { child, url };
    await new Promise((r) => setTimeout(r, 200));
  }
  child.kill();
  throw new Error('the page server did not start');
}

/** Choose a reader the way a person does: click its label. */
const pick = (page, name) => page.locator('fieldset label', { hasText: name }).click();

const checks = [];
async function check(name, run) {
  await run();
  checks.push(name);
  console.log(`ok  ${name}`);
}

let server;
let liveServer;
let mock;
let browser;
try {
  const { run: recordedRun, encrypt, secrets, files } = localRun();
  build('site');
  server = await serve();
  browser = await chromium.launch({ executablePath: CHROME });

  const seen = { console: [], errors: [], requests: [] };
  async function open(options, url = server.url) {
    const context = await browser.newContext({ acceptDownloads: true, ...options });
    const page = await context.newPage();
    page.on('console', (m) => {
      seen.console.push(m.text());
      if (['error', 'warning'].includes(m.type())) seen.errors.push(m.text());
    });
    page.on('pageerror', (e) => seen.errors.push(String(e)));
    page.on('request', (r) => seen.requests.push(`${r.method()} ${r.url()} ${JSON.stringify(r.headers())} ${r.postData() ?? ''}`));
    await page.goto(url);
    return { context, page };
  }
  const { context, page } = await open({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
  const load = (file) => page.locator('#key-file').setInputFiles(file);
  const row = (i) => page.locator('main table tbody').first().locator('tr:has(td)').nth(i);
  const heading = (text) => page.getByRole('heading', { name: text }).waitFor({ timeout: 10_000 });

  await check('the switch changes what the same rows show', async () => {
    assert.match(await page.locator('main').innerText(), /reads 0 of 3 amounts/);
    const amounts = async () => (await page.locator('main table tbody').first().innerText()).match(/[\d.,]+ DUSD/g) ?? [];
    assert.deepEqual(await amounts(), []);
    assert.ok(!(await page.content()).includes('75.25'), 'the public view holds an amount');
    await pick(page, 'Payer');
    assert.equal((await amounts()).length, 3);
    await pick(page, 'Auditor');
    assert.deepEqual(await amounts(), ['75.25 DUSD']);
    await pick(page, 'Issuer');
    assert.deepEqual(await amounts(), ['75.25 DUSD', '120 DUSD', '250.5 DUSD']);
    await pick(page, 'Public');
    assert.ok(!(await page.content()).includes('75.25'));
  });
  await check('the switch works from the keyboard', async () => {
    await page.getByLabel('Public').focus();
    await page.keyboard.press('ArrowRight');
    assert.ok(await page.getByLabel('Payer').isChecked());
  });
  await check('the list is on screen at 1440 x 900 without scrolling', async () => {
    for (const i of [0, 1, 2]) {
      const box = await row(i).boundingBox();
      assert.ok(box.y + box.height < 900, `row ${i} ends at ${box.y + box.height}`);
    }
  });
  await check('every outside link is safe and leads to the transaction', async () => {
    const links = await page.locator('main a[target=_blank]').evaluateAll((as) => as.map((a) => [a.href, a.rel]));
    assert.equal(links.length, 11 * 2); // each row has a wide and a narrow layout
    for (const [href, rel] of links) {
      assert.match(href, /^https:\/\/stellar\.expert\/explorer\/testnet\/tx\/[0-9a-f]{64}$/);
      assert.equal(rel, 'noreferrer noopener');
    }
  });

  await page.getByRole('link', { name: 'Open as auditor' }).first().click();
  await check("the named auditor's key opens exactly one payment", async () => {
    await load(files.right);
    await heading('1 of 3 payments opened');
    assert.match(await row(0).innerText(), /75\.25 DUSD[\s\S]*Opened/);
    assert.match(await row(1).innerText(), /Encrypted[\s\S]*Names no auditor/);
    assert.match(await page.locator('main').innerText(), /the auditor named on a payment below/);
  });
  await check('the CSV has the opened payment only', async () => {
    const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Export CSV' }).click()]);
    const csv = readFileSync(await download.path(), 'utf8');
    assert.equal(download.suggestedFilename(), 'opened-payments.csv');
    assert.equal(csv.trimEnd().split('\r\n').length, 2);
    assert.match(csv, /,75\.25,DUSD,/);
  });
  await check('Clear removes the amounts', async () => {
    await page.getByRole('button', { name: 'Clear' }).click();
    assert.ok(!(await page.content()).includes('75.25'));
    await heading('No key loaded');
  });
  await check('leaving the page removes the amounts', async () => {
    await load(files.right);
    await heading('1 of 3 payments opened');
    await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent('pagehide', { persisted: true })));
    await heading('No key loaded');
    assert.ok(!(await page.content()).includes('75.25'));
  });
  await check("the other auditor's key opens nothing", async () => {
    await load(files.other);
    await heading('0 of 3 payments opened');
    assert.match(await row(0).innerText(), /Encrypted[\s\S]*Names another auditor/);
    assert.equal(await page.getByRole('button', { name: 'Export CSV' }).count(), 0);
  });
  await check('a wrong key for the named auditor opens nothing and says so', async () => {
    await load(files.wrong);
    await heading('0 of 3 payments opened');
    assert.match(await row(0).innerText(), /Named, but this key does not open it/);
  });
  await check('a key file for another contract is pointed out', async () => {
    await load(files.otherContract);
    await heading('1 of 3 payments opened');
    assert.match(await page.locator('main').innerText(), /made for another contract/);
  });
  await check('a pasted key opens the payment, and the field is emptied', async () => {
    await page.locator('#key-text').fill(secrets[0]);
    await page.locator('#key-text').press('Enter');
    await heading('1 of 3 payments opened');
    assert.match(await page.locator('main').innerText(), /Address not known/);
    assert.equal(await page.locator('#key-text').inputValue(), '');
  });
  await check('malformed input gives a plain error and removes older results', async () => {
    for (const [text, why] of [['hello', /not an auditor key/], ['{"kind":"sik-ce/holder-key/v1"}', /not an auditor key file/], ['ff'.repeat(32), /not a valid auditor key/]]) {
      await page.locator('#key-text').fill(text);
      await page.getByRole('button', { name: 'Open', exact: true }).click();
      await page.getByRole('alert').filter({ hasText: why }).waitFor();
      assert.ok(!(await page.content()).includes('75.25'));
    }
  });
  await check('no key in storage, cookies, URL, console, requests or the page', async () => {
    await load(files.right);
    await heading('1 of 3 payments opened');
    const stored = await page.evaluate(async () => JSON.stringify([{ ...localStorage }, { ...sessionStorage }, document.cookie, location.href, history.state, (await indexedDB.databases()).map((d) => d.name), await caches.keys(), document.documentElement.outerHTML]));
    const all = [stored, JSON.stringify(await context.cookies()), JSON.stringify(await context.storageState()), ...seen.console, ...seen.requests].join('\n').toLowerCase();
    for (const s of secrets) {
      assert.ok(!all.includes(s), 'the key left the page memory');
      assert.ok(!all.includes(Buffer.from(s, 'hex').toString('base64').toLowerCase()), 'the key left the page memory (base64)');
    }
  });
  await check('the page made requests to its own origin only', () => {
    const outside = seen.requests.filter((r) => !r.split(' ')[1].startsWith(server.url));
    assert.deepEqual(outside.filter((r) => !r.split(' ')[1].startsWith('blob:')), []);
  });

  // The live check, against a stand-in for the RPC: this test never contacts testnet.
  await check('a live read says what it compared, and a gone history says so', async () => {
    await page.goto(server.url);
    const run = JSON.parse(readFileSync(join(tmp, 'run.json'), 'utf8'));
    const events = run.events.filter((e) => e.topics[0] === 'confidential_transfer').map((e) => ({ txHash: e.tx, value: e.value_xdr }));
    const answer = async (body, text) => {
      await page.unroute('https://soroban-testnet.stellar.org/**').catch(() => {});
      await page.route('https://soroban-testnet.stellar.org/**', (r) => r.fulfill({ json: body, headers: { 'access-control-allow-origin': '*' } }));
      await page.getByRole('button', { name: 'Read from testnet' }).click();
      await page.getByText(text).waitFor();
    };
    await answer({ jsonrpc: '2.0', id: 1, result: { events, latestLedger: 6480000, oldestLedger: 6400000 } }, /bytes match the recording/);
    assert.match(await page.locator('main').innerText(), /Live read/);
    await answer({ jsonrpc: '2.0', id: 1, error: { code: -32600, message: 'startLedger must be within the ledger range: 7000000 - 7120000' } }, /no longer keeps events/);
    assert.ok(!/Live read/.test(await page.locator('main').innerText()));
  });
  await check('without a live session the page says how to get one, and asks for nothing', async () => {
    await page.getByRole('link', { name: 'Send a payment' }).first().click();
    await heading('Sending works on your own computer');
    assert.match(await page.locator('main').innerText(), /Run pnpm demo/);
    assert.equal(await page.getByRole('button', { name: 'Send on testnet' }).count(), 0);
    assert.deepEqual(seen.requests.filter((r) => r.includes('/api/')), []);
  });
  await context.close();

  const views = [
    ['payments-public', '#/', null],
    ['payments-payer', '#/', 'Payer'],
    ['payments-auditor', '#/', 'Auditor'],
    ['payments-issuer', '#/', 'Issuer'],
    ['open-empty', '#/open', null],
    ['open-opened', '#/open', files.right],
    ['open-wrong-key', '#/open', files.wrong],
    ['how', '#/how', null],
    ['send-no-session', '#/send', null],
  ];
  if (SHOTS) mkdirSync(SHOTS, { recursive: true });
  for (const [width, height] of [[1440, 900], [375, 812]]) {
    for (const colorScheme of ['light', 'dark']) {
      await check(`${width} px, ${colorScheme}: every view fits its width`, async () => {
        const v = await open({ viewport: { width, height }, colorScheme, reducedMotion: 'reduce' });
        assert.equal(await v.page.locator('html').getAttribute('data-theme'), colorScheme);
        for (const [name, hash, step] of views) {
          await v.page.goto(server.url + hash);
          await v.page.reload();
          if (step && hash === '#/') await pick(v.page, step);
          else if (step) {
            await v.page.locator('#key-file').setInputFiles(step);
            await v.page.getByRole('heading', { name: /of 3 payments opened/ }).waitFor();
          }
          const wide = await v.page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
          assert.equal(wide, 0, `${name} scrolls sideways by ${wide} px`);
          if (SHOTS) {
            await v.page.screenshot({ path: join(SHOTS, `${name}-${width}-${colorScheme}.png`) });
            await v.page.screenshot({ path: join(SHOTS, `${name}-${width}-${colorScheme}-full.png`), fullPage: true });
          }
        }
        await v.context.close();
      });
    }
  }
  // ---- with a live session: the build of `pnpm demo`, and the stand-in for its program

  const quiet = [...seen.errors]; // failures below are asked for, and Chrome reports each failed request
  mock = await startMock({ run: recordedRun, pagePort: PORT + 1, encrypt });
  const mockPort = await mock.listen(0);
  build('site-live', { SIK_LIVE: '1' });
  liveServer = await serve('site-live', PORT + 1, { SIK_LIVE_PORT: String(mockPort) });

  const l = await open({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' }, `${liveServer.url}#/send`);
  const main = l.page.locator('main');
  const send = l.page.getByRole('button', { name: 'Send on testnet' });
  async function nav(name) {
    await l.page.getByRole('navigation').getByRole('link', { name }).last().click();
    await l.page.getByRole('heading', { level: 1, name: name === 'Payments' ? /^Encrypt the amount/ : name }).waitFor();
  }
  const result = (name) => l.page.getByRole('heading', { name }).waitFor({ timeout: 10_000 });
  const loadKey = (file) => l.page.locator('#key-file').setInputFiles(file);
  const focused = () => l.page.evaluate(() => document.activeElement.textContent);
  async function sendAmount(amount, auditor) {
    await l.page.getByLabel('Amount', { exact: true }).fill(amount);
    await l.page.getByRole('radio', { name: auditor ? new RegExp(`Auditor ${auditor}`) : 'No auditor' }).check();
    await send.click();
  }

  await check('send: the form shows the balance, who sees it, and which auditor is allowed', async () => {
    await send.waitFor();
    const text = await main.innerText();
    assert.match(text, /Alice has 554\.25 DUSD/);
    assert.match(text, /Alice and the issuer can see this balance\. The public cannot\./);
    assert.match(text, /Auditor 1\s+Allowed\s+Remove[\s\S]*Auditor 2\s+Not allowed\s+Allow/);
  });
  await check('send: a typing mistake is answered here, and nothing is asked for', async () => {
    for (const [typed, why] of [['', /Type an amount/], ['0', /more than zero/], ['-5', /in digits/], ['1e3', /in digits/], ['1.12345678', /at most 7/], ['1000001', /1,000,000/]]) {
      await sendAmount(typed, null);
      await l.page.getByRole('alert').filter({ hasText: why }).waitFor();
      assert.equal(await l.page.getByLabel('Amount', { exact: true }).inputValue(), typed);
    }
    assert.deepEqual(mock.asked, []);
  });
  await check('send: while it is sent the button is off and the seconds count', async () => {
    mock.delay = 2300;
    await l.page.getByLabel('Amount', { exact: true }).fill('12.5');
    await l.page.getByRole('radio', { name: /Auditor 1/ }).check();
    await l.page.getByLabel('Amount', { exact: true }).press('Enter');
    await l.page.getByText(/Sending, usually under a minute\. 1 second so far/).waitFor();
    assert.ok(await send.isDisabled());
    assert.ok(await l.page.getByRole('button', { name: 'Allow auditor 2' }).isDisabled());
    await l.page.getByText(/2 seconds so far/).waitFor();
  });
  await check('send: an accepted payment is shown as the public and as Alice and the issuer see it', async () => {
    await result('The contract accepted the payment');
    mock.delay = 0;
    assert.deepEqual(mock.asked, [['/api/pay', { amount: '12.5', auditor: 1 }]]);
    assert.equal(await focused(), 'The contract accepted the payment');
    const [p] = mock.state.payments;
    const sides = await l.page.locator('section h3').evaluateAll((hs) => hs.map((h) => h.parentElement.innerText));
    assert.match(sides[0], /What the public sees[\s\S]*Encrypted/);
    assert.ok(sides[0].replaceAll(' ', '').includes(p.ciphertexts.slice(0, 48)));
    assert.ok(!sides[0].includes('12.5'));
    assert.match(sides[1], /What Alice and the issuer see[\s\S]*12\.5 DUSD/);
    const text = await main.innerText();
    assert.match(text, /Auditor 1\. Its key opens it\./);
    assert.match(text, /Alice has 541\.75 DUSD/);
    assert.equal(await l.page.locator(`main a[href$="/tx/${p.tx}"]`).count(), 1);
  });
  await check('send: the new payment heads the lists, and the public view holds no amount', async () => {
    await nav('Payments');
    await l.page.getByText('Accepted by the contract in this session.').waitFor();
    assert.match(await main.innerText(), /reads 0 of 4 amounts/);
    assert.ok(!(await l.page.content()).includes('12.5'));
    await pick(l.page, 'Auditor');
    assert.match(await main.innerText(), /reads 1 of 4 amounts[\s\S]*Names auditor 1, not opened here/);
    assert.ok(!(await l.page.content()).includes('12.5'), 'the auditor view shows an amount that no key opened');
    await pick(l.page, 'Issuer');
    assert.match(await main.locator('tbody').first().innerText(), /12\.5 DUSD/);
  });
  await check("send: the named auditor's key opens it in the page, and the other key does not", async () => {
    await nav('Open as auditor');
    assert.match(await main.innerText(), /auditor-1\.json and 2 payments open\. Load auditor-2\.json and no payment opens/);
    await loadKey(files.other);
    await result('0 of 4 payments opened');
    await loadKey(files.right);
    await result('2 of 4 payments opened');
    assert.match(await main.locator('tbody tr').first().innerText(), /This session[\s\S]*12\.5 DUSD[\s\S]*Opened/);
    await nav('Payments');
    await pick(l.page, 'Auditor');
    assert.match(await main.innerText(), /reads 2 of 4 amounts[\s\S]*Names auditor 1, opened here/);
    await nav('Send a payment');
    assert.match(await main.innerText(), /Opened in this page with its key/);
    assert.notEqual(await focused(), 'The contract accepted the payment'); // it was there before
    await nav('Open as auditor');
    await loadKey(files.other); // a new key forgets what the old one opened
    await result('0 of 4 payments opened');
    await nav('Payments');
    await pick(l.page, 'Auditor');
    assert.match(await main.innerText(), /reads 1 of 4 amounts/);
  });
  await check('send: an auditor who is not allowed: the contract refuses, with its transaction', async () => {
    await nav('Send a payment');
    await sendAmount('20', 2);
    await result('The contract refused it. No money moved.');
    const [r] = mock.state.refused;
    const text = await main.innerText();
    assert.match(text, /names auditor 2, who is not allowed/);
    assert.match(text, /AuditorNotGranted/);
    assert.match(text, /Alice has 541\.75 DUSD/);
    assert.equal(await l.page.locator(`main a[href$="/tx/${r.tx}"]`).count(), 1);
    await nav('Payments');
    await l.page.getByText('Refused by the contract in this session. No amount moved.').waitFor();
    assert.match(await main.innerText(), /Names auditor 2, who is not allowed\./);
  });
  await check('send: allowing the auditor changes the next result, and the other auditor can open it', async () => {
    await nav('Send a payment');
    await l.page.getByRole('button', { name: 'Allow auditor 2' }).click();
    await l.page.getByText('Auditor 2 is now allowed.').waitFor();
    assert.equal(await focused(), 'Remove'); // the same button, now with the other action
    await sendAmount('20', 2);
    await result('The contract accepted the payment');
    await l.page.getByRole('link', { name: 'Open it as auditor 2' }).click();
    await loadKey(files.other);
    await result('1 of 5 payments opened');
    await nav('Send a payment');
    await l.page.getByRole('button', { name: 'Remove auditor 2' }).click();
    await l.page.getByText('Auditor 2 is now removed. Payments made before stay open to it.').waitFor();
  });
  await check('send: more than the balance: the issuer refuses, and there is no transaction', async () => {
    await l.page.getByLabel('Amount', { exact: true }).fill('900');
    await l.page.getByText('This is more than Alice has. The issuer should refuse it.').waitFor();
    await sendAmount('900', null);
    await result('The issuer refused it. Nothing was signed or sent.');
    const text = await main.innerText();
    assert.match(text, /record showed 521\.75 DUSD for Alice/);
    assert.match(text, /None\. The network never saw this payment\./);
    await nav('Payments');
    assert.ok(!(await l.page.content()).includes('900 DUSD'), 'the public view holds the amount');
    await pick(l.page, 'Issuer');
    assert.match(await main.innerText(), /Refused before signing in this session\. Nothing was signed or sent\.[\s\S]*alice to bob, 900 DUSD/);
  });
  await check('send: 409, 503 and other errors have plain words and keep the amount', async () => {
    await nav('Send a payment');
    for (const [next, words] of [
      [{ status: 409, error: 'busy' }, /still running\. Wait a few seconds.*still in the field/],
      [{ status: 500, error: 'The proof could not be made.' }, /The proof could not be made\. Your amount is still in the field/],
      [{ status: 503, error: 'Testnet did not answer.' }, /Testnet did not answer\. To send more, stop pnpm demo.*still in the field/],
    ]) {
      mock.next = next;
      await sendAmount('33.3', 1);
      await l.page.getByRole('alert').filter({ hasText: words }).waitFor();
      assert.equal(await l.page.getByLabel('Amount', { exact: true }).inputValue(), '33.3');
      assert.ok(await send.isEnabled());
    }
  });
  await check('send: a lost connection does not claim a result, and "Check again" finds the payment', async () => {
    mock.next = 'drop-before';
    await sendAmount('33.3', 1);
    await l.page.getByRole('alert').filter({ hasText: /connection was interrupted.*no new payment so far/ }).waitFor();
    mock.next = 'drop-after'; // it was sent, and only the answer was lost
    await send.click();
    await result('The contract accepted the payment');
    assert.match(await main.innerText(), /33\.3 DUSD/);
    mock.next = () => void mock.close(); // the program ends while it works
    await sendAmount('4', 1);
    await l.page.getByRole('alert').filter({ hasText: /connection to the demo on your computer was lost.*does not know if the payment was sent/ }).waitFor();
    assert.equal(await l.page.getByLabel('Amount', { exact: true }).inputValue(), '4');
    await send.click(); // and is gone before the next one
    await l.page.getByRole('alert').filter({ hasText: /does not answer\. Nothing was sent\..*still in the field/ }).waitFor();
    await nav('Payments');
    await l.page.getByText(/does not answer, so payments of this session may be missing/).waitFor();
    await l.page.reload();
    assert.match(await main.innerText(), /reads 0 of 3 amounts/); // the recording still shows
    await nav('Send a payment');
    await result('The demo does not answer');
    await mock.listen(mockPort);
    await l.page.getByRole('button', { name: 'Check again' }).click();
    await send.waitFor();
  });
  await check('send: after a lost answer, only a payment with the same amount and auditor is taken for this one', async () => {
    for (const other of [{ amount: '1.5', auditor: 1 }, { amount: '1.25', auditor: null }]) {
      mock.next = () => mock.act('/api/pay', other); // from another tab
      await sendAmount('1.25', 1);
      await l.page.getByRole('alert').filter({ hasText: /has newer payments or refusals, and this page cannot tell if yours is one of them\. See Payments/ }).waitFor();
      assert.equal(await l.page.locator('#result').count(), 0);
    }
    mock.next = () => mock.act('/api/pay', { amount: '1.25', auditor: 1 });
    await send.click();
    await result('The contract accepted the payment');
  });
  await check('send: a lost answer to Allow or Remove clears itself when the session shows the change', async () => {
    mock.next = 'drop-before';
    await l.page.getByRole('button', { name: 'Allow auditor 2' }).click();
    await l.page.getByRole('alert').filter({ hasText: /shows no new change so far/ }).waitFor();
    mock.act('/api/auditor', { auditor: 2, allowed: true });
    await l.page.getByRole('button', { name: 'Check again' }).click();
    await l.page.getByText('Auditor 2 is now allowed.').waitFor();
    assert.equal(await l.page.getByRole('alert').count(), 0);
    mock.next = 'drop-after';
    await l.page.getByRole('button', { name: 'Remove auditor 2' }).click();
    await l.page.getByText('Auditor 2 is now removed.').waitFor();
    assert.equal(await l.page.getByRole('alert').count(), 0);
  });
  await check('send: a payment stopped before signing for another reason does not blame the issuer', async () => {
    mock.next = { answer: { outcome: 'refused-by-issuer', reason: 'other', balance: mock.state.balance } };
    await sendAmount('2', null);
    await result('Stopped before signing. Nothing was signed or sent.');
    const text = await main.locator('section').innerText();
    assert.match(text, /A check before signing did not pass\. The terminal that runs pnpm demo shows which one\./);
    assert.match(text, /Transaction\s+None\.$/);
    assert.ok(!/issuer|never saw/i.test(text));
    await nav('Payments');
    await pick(l.page, 'Issuer');
    assert.match(await main.innerText(), /Refused before signing in this session\. Nothing was signed or sent\.[\s\S]*alice to bob, 2 DUSD\. A check before signing did not pass\./);
    await nav('Send a payment');
  });
  const restart = async () => {
    Object.assign(mock.state, { stopped: null });
    mock.unreadable = null;
    await l.page.reload();
    await send.waitFor();
  };
  await check('send: after an answer held back the page says that it may have been done, and why the session stopped', async () => {
    const why = 'An answer was held back because it contained a secret key, so no more actions are taken until the demo is restarted.';
    mock.next = { status: 500, error: why, done: true, stop: true };
    await sendAmount('3', 1);
    const alert = l.page.getByRole('alert').filter({ hasText: /held back.*What you asked for may have been done\. See if the payment is under Payments\..*stop pnpm demo/ });
    await alert.waitFor();
    assert.equal(await l.page.getByRole('alert').count(), 1);
    assert.ok(await send.isDisabled());
    if (SHOTS) await l.page.screenshot({ path: join(SHOTS, 'fix-held-back-1440-light.png') });
    await alert.getByRole('link', { name: 'Payments' }).click();
    await pick(l.page, 'Payer');
    assert.match(await main.locator('tbody').first().innerText(), /session\.\s+alice\s+to\s+bob\s+3 DUSD/);
    await nav('Send a payment');
    await restart();
    mock.next = { status: 500, error: why, done: true, stop: true };
    mock.delay = 300;
    await sendAmount('3', 1);
    await l.page.getByText(/Sending, usually/).waitFor();
    mock.unreadable = why; // the session holds the secret as well: it answers, but not with its state
    await l.page.getByRole('alert').filter({ hasText: /held back/ }).waitFor();
    mock.delay = 0;
    await l.page.reload();
    await result('The session cannot be shown');
    assert.match(await main.innerText(), /held back because it contained a secret key/);
    await restart();
  });
  await check('send: a session that stopped while the answer was lost says why', async () => {
    mock.next = () => (mock.state.stopped = 'It is not certain what the last action did, so no more actions are taken until the demo is restarted.');
    await sendAmount('3', 1);
    await l.page.getByRole('alert').filter({ hasText: /not certain what the last action did.*may have been done\. See if the payment is under Payments/ }).waitFor();
    assert.ok(!/may still be working/.test(await main.innerText()));
    await restart();
  });
  const landed = 'ab'.repeat(32);
  const onLedger = `The payment is on the ledger (transaction ${landed}), but it could not be checked, so no more actions are taken until the demo is restarted.`;
  await check('send: a transaction named in an error is a link', async () => {
    mock.next = { status: 503, error: onLedger, stop: true };
    await sendAmount('3', 1);
    const alert = l.page.getByRole('alert').filter({ hasText: /The payment is on the ledger/ });
    await alert.waitFor();
    assert.equal(await alert.locator('a').getAttribute('href'), `https://stellar.expert/explorer/testnet/tx/${landed}`);
    assert.ok(!/may have been done/.test(await alert.innerText()));
    await restart();
  });
  await check('send: nothing is sent to a demo of another run', async () => {
    const before = mock.asked.length;
    for (const act of [() => sendAmount('3', 1), () => l.page.getByRole('button', { name: 'Allow auditor 2' }).click()]) {
      mock.state.contract = recordedRun.sac; // started again behind the open page
      await act();
      await result('Another demo is running now');
      await l.page.getByRole('button', { name: 'Reload page' }).waitFor();
      mock.state.contract = recordedRun.contract;
      await restart();
    }
    assert.equal(mock.asked.length, before);
  });
  await check('a read from testnet says that it compared the payments of this session too', async () => {
    await nav('Payments');
    const events = [...recordedRun.events.filter((e) => e.topics[0] === 'confidential_transfer').map((e) => ({ txHash: e.tx, value: e.value_xdr })), ...mock.state.payments.map((p) => ({ txHash: p.tx, value: p.eventXdr }))];
    await l.page.route('https://soroban-testnet.stellar.org/**', (q) => q.fulfill({ json: { jsonrpc: '2.0', id: 1, result: { events, latestLedger: 6490000, oldestLedger: 6400000 } }, headers: { 'access-control-allow-origin': '*' } }));
    await l.page.getByRole('button', { name: 'Read from testnet' }).click();
    await l.page.getByText(/bytes match the recording and this session/).waitFor();
    assert.match(await l.page.getByRole('note', { name: /Live read/ }).getAttribute('title'), /compared with the recording and with this session/);
  });
  await check('the page cannot be shown in a frame, and every answer says so', async () => {
    const script = /src="\.\/(assets\/[^"]+\.js)"/.exec(await (await fetch(liveServer.url)).text())[1];
    for (const path of ['', script, 'icon.svg', 'api/session', 'api/none']) {
      const { headers } = await fetch(liveServer.url + path);
      assert.deepEqual([headers.get('x-frame-options'), headers.get('content-security-policy')], ['DENY', "frame-ancestors 'none'"], `/${path}`);
    }
    // Another page on this computer. The frame beside it shows that frames work there.
    const other = createServer((q, a) => a.writeHead(200, { 'content-type': 'text/html' }).end(q.url === '/inner' ? 'inner page' : `<iframe src="/inner"></iframe><iframe src="${liveServer.url}#/send"></iframe>`));
    await new Promise((done) => other.listen(0, '127.0.0.1', done));
    try {
      const f = await (await browser.newContext()).newPage();
      const refused = f.waitForEvent('console', { predicate: (m) => /frame-ancestors|X-Frame-Options/i.test(m.text()), timeout: 10_000 });
      await f.goto(`http://127.0.0.1:${other.address().port}/`);
      assert.ok((await refused).text().includes(liveServer.url.slice(0, -1)));
      const [, inner, framed] = f.frames();
      assert.equal(await inner.locator('body').innerText(), 'inner page');
      assert.ok(!framed.url().startsWith(liveServer.url));
      assert.equal(await framed.locator('#root').count(), 0);
      await f.context().close();
    } finally {
      other.closeAllConnections();
      other.close();
    }
  });
  await check('send: after a reload the payments of the session come back', async () => {
    await l.page.goto(`${liveServer.url}#/`);
    await l.page.reload();
    await l.page.getByText('Accepted by the contract in this session.').waitFor();
    assert.ok((await main.innerText()).includes(`reads 0 of ${3 + mock.state.payments.length} amounts`));
    await pick(l.page, 'Payer');
    assert.match(await main.locator('tbody').first().innerText(), /33\.3 DUSD[\s\S]*20 DUSD[\s\S]*12\.5 DUSD/);
  });
  await check('send: a session that takes no more actions says why, and a demo of another run is not mixed in', async () => {
    mock.state.stopped = 'Testnet did not say if the last payment happened.';
    await l.page.goto(`${liveServer.url}#/send`);
    await l.page.getByRole('alert').filter({ hasText: /did not say if the last payment happened\. To send more/ }).waitFor();
    assert.ok(await send.isDisabled());
    mock.state.stopped = null;
    mock.state.contract = recordedRun.sac;
    await l.page.reload();
    await result('Another demo is running now');
    mock.state.contract = recordedRun.contract;
  });
  await check('send: no key in the page or in any request, and requests to its own address only', async () => {
    const all = [...seen.requests, ...seen.console, await l.page.content()].join('\n').toLowerCase();
    for (const s of secrets) assert.ok(!all.includes(s));
    assert.deepEqual(seen.requests.map((r) => r.split(' ')[1]).filter((u) => !u.startsWith(server.url) && !u.startsWith(liveServer.url) && !u.startsWith('blob:') && !u.startsWith('https://soroban-testnet.stellar.org')), []);
  });
  await l.context.close();

  const sends = [
    ['idle', null, null],
    ['sending', '12.5', 1],
    ['accepted', '12.5', 1],
    ['refused-contract', '20', 2],
    ['refused-issuer', '900', null],
  ];
  for (const [width, height] of [[1440, 900], [375, 812]]) {
    for (const colorScheme of ['light', 'dark']) {
      await check(`send: ${width} px, ${colorScheme}: every state fits its width`, async () => {
        const v = await open({ viewport: { width, height }, colorScheme, reducedMotion: 'reduce' }, `${liveServer.url}#/send`);
        const fits = async (name) => {
          const wide = await v.page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
          assert.equal(wide, 0, `${name} scrolls sideways by ${wide} px`);
          if (width === 375) {
            const small = await v.page.locator('main').evaluate((m) => [...m.querySelectorAll('button, main a, form label:has(input), input:not([type=radio]):not([type=file])')].filter((e) => e.offsetParent && e.getBoundingClientRect().height < 44).map((e) => e.innerText || e.id));
            if (name.startsWith('send-')) assert.deepEqual(small, [], `${name}: smaller than 44 px`);
          }
          if (!SHOTS) return;
          await v.page.screenshot({ path: join(SHOTS, `${name}-${width}-${colorScheme}.png`) });
          await v.page.screenshot({ path: join(SHOTS, `${name}-${width}-${colorScheme}-full.png`), fullPage: true });
        };
        for (const [name, amount, auditor] of sends) {
          await v.page.getByRole('button', { name: 'Send on testnet' }).waitFor();
          mock.delay = name === 'sending' ? 1800 : 0;
          if (amount) {
            await v.page.getByLabel('Amount', { exact: true }).fill(amount);
            await v.page.getByRole('radio', { name: auditor ? new RegExp(`Auditor ${auditor}`) : 'No auditor' }).check();
            await v.page.getByRole('button', { name: 'Send on testnet' }).click();
            await (name === 'sending' ? v.page.getByText(/1 second so far/) : v.page.locator('#result')).waitFor();
            if (name === 'sending') {
              const line = await v.page.getByText(/1 second so far/).boundingBox();
              assert.ok(line.height < 30, 'the sending line wraps');
              assert.ok(line.y > 0 && line.y + line.height <= height, 'the sending line is off the screen');
            }
          }
          await fits(`send-${name}`);
          if (name === 'sending') await v.page.locator('#result').waitFor();
          if (name === 'accepted' && width === 1440) {
            for (const between of [480, 640, 768, 1024, 1279, 1280]) {
              await v.page.setViewportSize({ width: between, height });
              assert.equal(await v.page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), 0, `sideways at ${between} px`);
              const cut = await v.page.locator('main section, main form').evaluateAll((boxes) => boxes.flatMap((b) => [b, ...b.querySelectorAll('div, dl, dd')]).filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.innerText));
              assert.deepEqual(cut, [], `cut off at ${between} px`);
              if (SHOTS) await v.page.screenshot({ path: join(SHOTS, `send-accepted-${between}-${colorScheme}.png`) });
            }
            await v.page.setViewportSize({ width, height });
          }
        }
        const form = v.page.locator('form');
        const again = async () => {
          mock.state.stopped = null;
          await v.page.reload();
          await v.page.getByLabel('Amount', { exact: true }).fill('5');
          await v.page.getByRole('radio', { name: 'No auditor' }).check();
        };
        for (const [name, next, text] of [
          ['stopped-before-signing', { answer: { outcome: 'refused-by-issuer', reason: 'other', balance: mock.state.balance } }, /^Stopped before signing/],
          ['held-back', { status: 500, error: 'An answer was held back because it contained a secret key, so no more actions are taken until the demo is restarted.', stop: true }, /may have been done/],
          ['on-ledger', { status: 503, error: onLedger, stop: true }, /The payment is on the ledger/],
          ['newer-payments', () => mock.act('/api/pay', { amount: '0.5', auditor: 1 }), /has newer payments/],
        ]) {
          await again();
          mock.next = next;
          await form.getByRole('button', { name: 'Send on testnet' }).click();
          await v.page.getByText(text).first().waitFor();
          if (name !== 'stopped-before-signing') await form.getByRole('alert').scrollIntoViewIfNeeded();
          await fits(`fix-${name}`);
        }
        await again();
        await v.page.goto(`${liveServer.url}#/`);
        await pick(v.page, 'Issuer');
        await fits('live-payments-issuer');
        await v.page.goto(`${liveServer.url}#/open`);
        await v.page.locator('#key-file').setInputFiles(files.right);
        await v.page.getByRole('heading', { name: /payments opened/ }).waitFor();
        await fits('live-open');
        await v.context.close();
      });
    }
  }
  seen.errors = [...quiet, ...seen.errors.slice(quiet.length).filter((e) => !/^Failed to load resource/.test(e))];
  await check('no console errors or warnings', () => assert.deepEqual(seen.errors, []));
  console.log(`${checks.length} browser checks passed`);
} finally {
  await browser?.close();
  server?.child.kill();
  liveServer?.child.kill();
  await mock?.close();
  rmSync(tmp, { recursive: true, force: true });
}
