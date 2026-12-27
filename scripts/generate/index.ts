// The modules Wren is built from that are generated, each by a file here:
// the one list of them, which `bun run codegen`, Vite (vite.ts) and the
// commands that need one first all read.
import { readFileSync, writeFileSync } from "node:fs";
import { cn } from "./cn-tables";
import { strings } from "./strings";

/** A module to write, and its whole text. */
export type Generated = { path: string; text: string };

export type Generator = {
  /** What `bun run codegen:<name>` calls it. */
  name: string;
  /** The folder it reads, for Vite to run it again as a file there changes. None if Vite has no need to. */
  watch?: string;
  /** Its modules, as they should be now. Throws on a source it can't generate them from. */
  modules(): Generated[] | Promise<Generated[]>;
};

export const generators: Generator[] = [strings, cn];

/** Writes `path` only when it changes, so Vite and cargo rebuild only then. */
function writeChanged({ path, text }: Generated) {
  let old: string | undefined;
  try {
    old = readFileSync(path, "utf8");
  } catch {}
  if (old !== text) writeFileSync(path, text);
}

/** Writes the modules of the generators of `names`, or of every one. */
export async function generate(names = generators.map((generator) => generator.name)) {
  for (const generator of generators) {
    if (names.includes(generator.name)) (await generator.modules()).forEach(writeChanged);
  }
}
