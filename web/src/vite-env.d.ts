// SPDX-License-Identifier: Apache-2.0
/// <reference types="vite/client" />

declare module 'virtual:run' {
  /** `live`: this build belongs to a running `pnpm demo`, which can send payments. */
  const data: import('./model/data').AppData & { live: boolean };
  export default data;
}
declare module 'virtual:ce-web-url' {
  /** URL of the ce-web Wasm module on this page's own origin. */
  const url: string;
  export default url;
}
