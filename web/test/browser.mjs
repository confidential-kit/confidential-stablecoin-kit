// SPDX-License-Identifier: Apache-2.0
// Browser test of the built page. DEMO-ONLY. Makes a key and an audited payment locally with `ce`,
// puts the payment into a copy of the recorded run in a temporary folder, builds the page for that
// run, and opens the payment in Chrome. No testnet, and the folder is deleted at the end.
//
//   PLAYWRIGHT_CORE=<path of playwright-core> node test/browser.mjs [--shots <dir>]
//
// playwright-core is not a dependency of this repository; CHROME names the browser to use
// (default /usr/bin/google-chrome).
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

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
  const paid = ce('transfer', {
    sender_key: ce('keygen', { kind: 'holder' }).public,
    receiver_key: ce('keygen', { kind: 'holder' }).public,
    issuer_key: ce('keygen', { kind: 'issuer' }).public,
    auditor_key: right.public,
    amount: '752500000',
    ctx: { contract: addr, network: '22'.repeat(32), issuer_epoch: 1, auditor_epoch: 1, range_mode: 0, from: addr, to: addr, from_version: 1, valid_until: 1000, auditor: addr },
  });
  audited.value.ciphertexts = paid.ciphertexts;
  run.provenance.demo_auditor_keys_written = true;
  writeFileSync(join(tmp, 'run.json'), JSON.stringify(run));
  const keyFile = (name, address, secret, contract = run.contract) => {
    const path = join(tmp, name);
    writeFileSync(path, JSON.stringify({ kind: 'sik-ce/demo-auditor-key/v1', address, secret, contract }), { mode: 0o600 });
    return path;
  };
  const [a1, a2] = [run.parties.auditor_1.account, run.parties.auditor_2.account];
  return {
    secrets: [right.secret, wrong.secret],
    files: {
      right: keyFile('auditor-1.json', a1, right.secret),
      other: keyFile('auditor-2.json', a2, wrong.secret),
      wrong: keyFile('wrong.json', a1, wrong.secret),
      otherContract: keyFile('other-contract.json', a1, right.secret, run.sac),
    },
  };
}

async function serve() {
  const child = spawn(vite, ['preview', '--outDir', join(tmp, 'site'), '--port', String(PORT), '--strictPort'], { cwd: WEB, stdio: 'ignore' });
  const url = `http://127.0.0.1:${PORT}/`;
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
let browser;
try {
  const { secrets, files } = localRun();
  const built = spawnSync(vite, ['build', '--outDir', join(tmp, 'site'), '--logLevel', 'warn'], { cwd: WEB, env: { ...process.env, SIK_RUN: join(tmp, 'run.json') }, encoding: 'utf8' });
  assert.equal(built.status, 0, built.stdout + built.stderr);
  server = await serve();
  browser = await chromium.launch({ executablePath: CHROME });

  const seen = { console: [], errors: [], requests: [] };
  async function open(options) {
    const context = await browser.newContext({ acceptDownloads: true, ...options });
    const page = await context.newPage();
    page.on('console', (m) => {
      seen.console.push(m.text());
      if (['error', 'warning'].includes(m.type())) seen.errors.push(m.text());
    });
    page.on('pageerror', (e) => seen.errors.push(String(e)));
    page.on('request', (r) => seen.requests.push(`${r.method()} ${r.url()} ${JSON.stringify(r.headers())} ${r.postData() ?? ''}`));
    await page.goto(server.url);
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
  await check('no console errors or warnings', () => assert.deepEqual(seen.errors, []));
  console.log(`${checks.length} browser checks passed`);
} finally {
  await browser?.close();
  server?.child.kill();
  rmSync(tmp, { recursive: true, force: true });
}
