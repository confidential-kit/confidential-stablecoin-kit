// SPDX-License-Identifier: Apache-2.0
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig, type Plugin } from 'vite';
import { buildData, type RawRun } from './src/model/data.ts';

const fromRoot = (path: string) => fileURLToPath(new URL(`../${path}`, import.meta.url));
/** The run to show: the committed recording, or a fresh run made by `pnpm demo`. */
const RUN = process.env.SIK_RUN ?? fromRoot('fixtures/confidential-engine/testnet-run-v2/latest.json');
const WASM = process.env.CE_WEB_WASM ?? fromRoot('target/wasm32-unknown-unknown/release-wasm/sik_ce_web.wasm');

function runData(): Plugin {
  const ids = ['virtual:run', 'virtual:ce-web-url'];
  return {
    name: 'run-data',
    resolveId: (id) => (ids.includes(id) ? `\0${id}` : null),
    load(id) {
      if (id === '\0virtual:run') {
        this.addWatchFile(RUN);
        return `export default ${JSON.stringify(buildData(JSON.parse(readFileSync(RUN, 'utf8')) as RawRun))}`;
      }
      if (id === '\0virtual:ce-web-url') {
        if (!existsSync(WASM)) this.error(`${WASM} is missing. Build it: cargo build --target wasm32-unknown-unknown --profile release-wasm -p sik-ce-web (or run pnpm demo --recorded)`);
        return `export { default } from ${JSON.stringify(`${WASM}?url`)}`;
      }
      return null;
    },
  };
}

/** The dev server needs inline scripts, which the page's own policy forbids. Builds keep the policy. */
const devWithoutPolicy = (): Plugin => ({
  name: 'dev-without-policy',
  apply: 'serve',
  transformIndexHtml: (html) => html.replace(/<meta http-equiv="Content-Security-Policy"[^>]*>/, ''),
});

export default defineConfig({
  plugins: [react(), tailwindcss(), runData(), devWithoutPolicy()],
  base: './',
  server: { host: '127.0.0.1', port: 4330 },
  preview: { host: '127.0.0.1', port: 4331 },
  // No inlined assets: the policy allows fonts, styles and the Wasm module from this origin only.
  build: { target: 'es2023', assetsInlineLimit: 0, emptyOutDir: true },
});
