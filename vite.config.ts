import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { cn } from "cn/vite";
import { existsSync, readdirSync } from "fs";
import { fileURLToPath } from "url";
import { defineConfig, type Plugin } from "vite";
import { cnTables } from "./scripts/cn-tables.ts";
import { generateIpcTypes, rustDir } from "./scripts/ipc-types.ts";
import { catalogDir, generateStrings } from "./scripts/strings.ts";

// The renderer: an entry for each page, src/renderer/pages/<page>/index.html,
// which the app serves as wren://<page>/. Each entry's HTML preloads all of
// its page's code. A debug build started with WREN_DEV_URL fetches them from
// this dev server instead (src/main/dev_server.rs).
//
// The pages are the folders there: the renderer knows them as `__PAGES__`,
// and build.rs checks the app has a `Page` for each (src/main/pages/mod.rs).
const pagesDir = fileURLToPath(new URL("src/renderer/pages", import.meta.url));
const pages = readdirSync(pagesDir).filter((page) => existsSync(`${pagesDir}/${page}/index.html`));

// Generates the modules that read the UI's text (scripts/strings.ts) as the
// build or the dev server starts, and again as the catalog changes.
function strings(): Plugin {
  return {
    name: "wren-strings",
    buildStart() {
      generateStrings({ unread: "warn" });
    },
    configureServer(server) {
      server.watcher.add(catalogDir);
      server.watcher.on("all", (_, file) => {
        if (!file.startsWith(catalogDir)) return;
        try {
          generateStrings({ unread: "warn" });
        } catch (error) {
          server.config.logger.error((error as Error).message);
        }
      });
    }
  };
}

// Generates the IPC payload types (scripts/ipc-types.ts) from src/main/ as the
// build or dev server starts, and again when a Rust source file changes.
function ipcTypes(): Plugin {
  return {
    name: "wren-ipc-types",
    buildStart() {
      generateIpcTypes();
    },
    configureServer(server) {
      server.watcher.add(rustDir);
      server.watcher.on("all", (_, file) => {
        if (!file.startsWith(rustDir) || !file.endsWith(".rs")) return;
        try {
          generateIpcTypes();
        } catch (error) {
          server.config.logger.error((error as Error).message);
        }
      });
    }
  };
}

// A performance run that counts what React renders (scripts/perf.ts
// --renders) builds the pages with the count (src/renderer/perf/renders.ts).
// It, and one that records Chromium's trace (--trace), builds them
// unminified, so the components and functions they report keep their names.
// Release channels (stable and beta) leave the perf and E2E runners out of
// the embedded assets altogether (src/renderer/perf/mount.tsx).
const renders = process.env.WREN_RENDERS === "1";
const unminified = renders || process.env.WREN_UNMINIFIED === "1";
const perfRuns = process.env.WREN_CHANNEL !== "stable" && process.env.WREN_CHANNEL !== "beta";

export default defineConfig({
  root: "src/renderer",
  base: "/",
  // React Compiler memoizes the components and hooks it can prove pure.
  // `cn` compiles its class-merging tables (scripts/cn-tables.ts).
  plugins: [strings(), ipcTypes(), react({ compiler: true }), tailwindcss(), cn(cnTables)],
  define: {
    __PAGES__: JSON.stringify(pages),
    __RENDERS__: JSON.stringify(renders),
    __PERF_RUNS__: JSON.stringify(perfRuns)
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
});
