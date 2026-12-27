// Verifies that the three lists of relayed `wren://` tab pages stay in sync:
// 1. `relayed: true` pages in src/main/pages/mod.rs (single Rust source of truth)
// 2. `bridge/page.js` content_scripts matches in extensions/wren-components/manifest.json
// 3. `PAGES` in extensions/wren-components/bridge/worker.js

import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));

test("relayed pages match across pages/mod.rs, manifest.json and bridge/worker.js", async () => {
  const pagesRs = await Bun.file(`${root}src/main/pages/mod.rs`).text();
  const rustPages = [...pagesRs.matchAll(/Page\s*\{[\s\S]*?host:\s*"([^"]+)"[\s\S]*?relayed:\s*(true|false)/g)]
    .filter(([, , relayed]) => relayed === "true")
    .map(([, host]) => `wren://${host}`)
    .sort();

  const manifest = (await Bun.file(`${root}extensions/wren-components/manifest.json`).json()) as {
    content_scripts: { matches: string[]; js?: string[] }[];
  };
  const bridgeScript = manifest.content_scripts.find((script) => script.js?.includes("bridge/page.js"));
  expect(bridgeScript).toBeDefined();
  const manifestPages = (bridgeScript?.matches ?? []).map((pattern) => pattern.replace(/\/\*$/, "")).sort();

  const workerJs = await Bun.file(`${root}extensions/wren-components/bridge/worker.js`).text();
  const listMatch = /const\s+PAGES\s*=\s*\[([^\]]*)\]/.exec(workerJs);
  expect(listMatch).not.toBeNull();
  const workerPages = [...(listMatch?.[1] ?? "").matchAll(/"([^"]+)"/g)].map(([, origin]) => origin).sort();

  expect(rustPages.length).toBeGreaterThan(0);
  expect(manifestPages).toEqual(rustPages);
  expect(workerPages).toEqual(rustPages);
});
