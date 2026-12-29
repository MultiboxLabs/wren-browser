import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { cn } from "cn/vite";
import { existsSync, readdirSync } from "fs";
import { fileURLToPath } from "url";
import { defineConfig } from "vite";
import { cnTables } from "./scripts/generate/cn-tables.ts";
import { codegen } from "./scripts/generate/vite.ts";

// The renderer: an entry for each page, src/renderer/pages/<page>/index.html,
// which the app serves as wren://<page>/. Each entry's HTML preloads all of
// its page's code. A debug build started with WREN_DEV_URL fetches them from
// this dev server instead (src/main/pages/dev_server.rs).
//
// The pages are the folders there: the renderer knows them as `__PAGES__`,
// and build.rs checks the app has a `Page` for each (src/main/pages/mod.rs).
const pagesDir = fileURLToPath(new URL("src/renderer/pages", import.meta.url));
const pages = readdirSync(pagesDir).filter((page) => existsSync(`${pagesDir}/${page}/index.html`));

// A performance run that counts what React renders (scripts/perf.ts
// --renders) builds the pages with the count (src/renderer/perf/renders.ts).
// It, and one that records Chromium's trace (--trace), builds them
// unminified, so the components and functions they report keep their names.
// Release channels (stable and beta) leave the perf and E2E runners out of
// the embedded assets altogether (src/renderer/perf/mount.tsx).
const renders = process.env.WREN_RENDERS === "1";
const unminified = renders || process.env.WREN_UNMINIFIED === "1";
const perfRuns = process.env.WREN_CHANNEL !== "stable" && process.env.WREN_CHANNEL !== "beta";

// `bun run dev --platform` draws the pages as another platform's
// (src/renderer/utils/platform.ts). Only the dev server reads it, so no build
// can carry it.
export default defineConfig(({ command }) => ({
  root: "src/renderer",
  base: "/",
  // React Compiler memoizes the components and hooks it can prove pure.
  // `codegen` writes the modules that read the UI's text
  // (scripts/generate/vite.ts), and `cn` compiles its class-merging tables
  // (scripts/generate/cn-tables.ts).
  plugins: [codegen(), react({ compiler: true }), tailwindcss(), cn(cnTables)],
  define: {
    __PAGES__: JSON.stringify(pages),
    __RENDERS__: JSON.stringify(renders),
    __PERF_RUNS__: JSON.stringify(perfRuns),
    __PAGE_PLATFORM__: JSON.stringify((command === "serve" && process.env.WREN_PAGE_PLATFORM) || null)
  },
  // `@/` is src/renderer/, as tsconfig.json's `paths` has it.
  resolve: { alias: { "@": fileURLToPath(new URL("src/renderer", import.meta.url)) } },
  build: {
    outDir: "../../dist/renderer",
    minify: !unminified,
    emptyOutDir: true,
    rollupOptions: {
      input: Object.fromEntries(pages.map((page) => [page, `${pagesDir}/${page}/index.html`]))
    }
  },
  server: {
    port: 5173,
    strictPort: true,
    // The pages are on wren://, so tell Vite's client where its live
    // updates come from.
    hmr: { protocol: "ws", host: "localhost", clientPort: 5173 }
  }
}));
