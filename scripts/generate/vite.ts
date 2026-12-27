// Runs the generators in Vite: each with a folder to watch, as the build or
// the dev server starts, and again as a file there changes. `cn` has a plugin
// of its own, which vite.config.ts adds beside this.
import { resolve, sep } from "node:path";
import type { Plugin } from "vite";
import { generate, generators } from "./index.ts";

export function codegen(): Plugin {
  const watched = generators.flatMap(({ name, watch }) => (watch ? [{ name, folder: resolve(watch) + sep }] : []));
  return {
    name: "wren-codegen",
    async buildStart() {
      await generate(watched.map(({ name }) => name));
    },
    configureServer(server) {
      server.watcher.add(watched.map(({ folder }) => folder));
      server.watcher.on("all", async (_, file) => {
        const names = watched.filter(({ folder }) => resolve(file).startsWith(folder)).map(({ name }) => name);
        try {
          await generate(names);
        } catch (error) {
          server.config.logger.error((error as Error).message);
        }
      });
    }
  };
}
