// The modules Wren is built from that are generated, each by a file here:
// the one list of them, which `bun run codegen`, Vite (vite.ts) and the
// commands that need one first all read.
import { readFileSync, writeFileSync } from "node:fs";
import { cn } from "./cn-tables.ts";
import { ipc } from "./ipc.ts";
import { strings } from "./strings.ts";

/** A module to write, and its whole text. */
export type Generated = { path: string; text: string };

export type Generator = {
  /** What `bun run codegen:<name>` calls it. */
  name: string;
  /** The folder it reads, for Vite to run it again as a file there changes. None if Vite has no need to. */
  watch?: string;
  /** The generators whose modules it reads, which run before it. */
  needs?: string[];
  /** Its modules, as they should be now. Throws on a source it can't generate them from. */
  modules(): Generated[] | Promise<Generated[]>;
};

export const generators: Generator[] = [strings, cn, ipc];

/** Whether `path` has other text than it should, or is not there. */
function isStale({ path, text }: Generated) {
  try {
    return readFileSync(path, "utf8") !== text;
  } catch {
    return true;
  }
}

/** The modules of the generators of `names` that are not as they should be, once what those need is written. */
async function* stale(names: string[]) {
  const asked = generators.filter((generator) => names.includes(generator.name));
  const needs = asked.flatMap((generator) => generator.needs ?? []).filter((name) => !names.includes(name));
  if (needs.length) await generate(needs);
  for (const generator of asked) yield* (await generator.modules()).filter(isStale);
}

/** Writes the modules of the generators of `names`, or of every one: only those that change, so Vite and cargo rebuild only then. */
export async function generate(names = generators.map((generator) => generator.name)) {
  for await (const { path, text } of stale(names)) writeFileSync(path, text);
}

/** Fails if a module of the generators of `names` is not as it should be, for those kept in git. */
export async function check(names: string[]) {
  const paths = (await Array.fromAsync(stale(names))).map(({ path }) => path);
  if (paths.length)
    throw new Error(`codegen: ${paths.join(" and ")} is out of date. Run \`bun run codegen\`, and commit it.`);
}
