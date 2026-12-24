// Generates the modules that read Wren's UI text, from the catalog in
// src/strings/en/: src/renderer/strings.ts for the pages and
// src/main/app/strings.rs for the main process. Neither is kept in git. Vite
// runs this on every build and dev start, and again when a file of the
// catalog changes (vite.config.ts). `bun run check` and `bun run test:cargo`
// run it first, so a fresh checkout type checks before it is built.
//
// A file of the catalog is an object of groups, a group an object of keys,
// and a key a string, or a plural: an object of `one` and `other`, each with
// `{count}`. A placeholder is `{name}`. Each string is read as
// `strings.file.group.key` in the renderer and `strings::file::group::KEY`
// in the main process, and the check fails on a key neither side reads.
// `--allow-unread` only warns of those, for `bun run test:cargo`.
import { readdirSync, readFileSync, writeFileSync } from "fs";
import { join } from "path";
import { fileURLToPath } from "url";

const root = fileURLToPath(new URL("../..", import.meta.url));
/** The catalog, which Vite watches. */
export const catalogDir = join(root, "src", "strings", "en");
const tsOut = join(root, "src", "renderer", "strings.ts");
const rustOut = join(root, "src", "main", "app", "strings.rs");

type Plural = { one: string; other: string };
type Node = string | Plural | { [key: string]: Node };
/** A string of the catalog, and its placeholders in the order it names them. */
type Leaf = { path: string[]; text: string | Plural; names: string[] };

const camelCase = /^[a-z][a-zA-Z0-9]*$/;
const placeholder = /\{([^{}]*)\}/g;
const rustKeywords = new Set(
  "as async await break const continue crate dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof unsized virtual yield".split(
    " "
  )
);

function isPlural(node: object): node is Plural {
  const keys = Object.keys(node).sort();
  return keys.length === 2 && keys[0] === "one" && keys[1] === "other";
}

/** The placeholders of `text`, in the order it names them, each once. */
function placeholders(text: string, where: string, problems: string[]): string[] {
  if (/[{}]/.test(text.replace(placeholder, ""))) problems.push(`${where}: a brace that isn't a placeholder`);
  const names: string[] = [];
  for (const [, name] of text.matchAll(placeholder)) {
    if (!camelCase.test(name!)) problems.push(`${where}: placeholder {${name}} isn't camelCase`);
    else if (!names.includes(name!)) names.push(name!);
  }
  return names;
}

function leaves(node: Node, path: string[], out: Leaf[], problems: string[]) {
  const where = path.join(".");
  if (typeof node === "string") {
    out.push({ path, text: node, names: placeholders(node, where, problems) });
    return;
  }
  if (typeof node !== "object" || node === null || Array.isArray(node)) {
    problems.push(`${where}: neither a string, a plural nor a group`);
    return;
  }
  if (isPlural(node)) {
    out.push({ path, text: node, names: pluralPlaceholders(node, where, problems) });
    return;
  }
  if (path.length > 1 && Object.keys(node).some((key) => key === "one" || key === "other"))
    problems.push(`${where}: a plural has exactly \`one\` and \`other\``);
  for (const [key, child] of Object.entries(node)) {
    if (!camelCase.test(key)) problems.push(`${where}.${key}: key isn't camelCase`);
    // Rust warns of a module inside one of its own name.
    if (key === path.at(-1) && typeof child === "object" && !isPlural(child as object))
      problems.push(`${where}.${key}: a group is named as the one it's in`);
    leaves(child, [...path, key], out, problems);
  }
}

/** A plural's placeholders, checking that its forms agree. */
function pluralPlaceholders(plural: Plural, where: string, problems: string[]): string[] {
  const one = placeholders(plural.one, `${where}.one`, problems);
  const other = placeholders(plural.other, `${where}.other`, problems);
  if (!other.includes("count")) problems.push(`${where}.other: a plural's \`other\` has {count}`);
  if ([...one].sort().join() !== [...other].sort().join())
    problems.push(`${where}: \`one\` and \`other\` name different placeholders`);
  return other;
}

function snake(name: string): string {
  return name.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
}

/** The catalog, its leaves, and what's wrong with it. */
function readCatalog() {
  const problems: string[] = [];
  const all: Leaf[] = [];
  const files = readdirSync(catalogDir)
    .filter((file) => file.endsWith(".json"))
    .sort();
  for (const file of files) {
    const name = file.slice(0, -".json".length);
    if (!camelCase.test(name)) problems.push(`${file}: name isn't camelCase`);
    let node: Node;
    try {
      node = JSON.parse(readFileSync(join(catalogDir, file), "utf8"));
    } catch (error) {
      problems.push(`${file}: ${(error as Error).message}`);
      continue;
    }
    if (!node || typeof node !== "object" || isPlural(node)) problems.push(`${file}: isn't an object of groups`);
    else leaves(node, [name], all, problems);
  }
  for (const leaf of all) {
    for (const part of rustPath(leaf).split("::"))
      if (rustKeywords.has(part)) problems.push(`${leaf.path.join(".")}: \`${part}\` is a Rust keyword`);
  }
  return { leaves: all, problems };
}

function typescript(all: Leaf[]): string {
  // The leaves as a tree again, each a string or a function.
  const tree: Record<string, unknown> = {};
  for (const leaf of all) {
    let node = tree;
    for (const part of leaf.path.slice(0, -1)) node = (node[part] ??= {}) as Record<string, unknown>;
    const { text, names } = leaf;
    const params = names.map(
      (name) => `${name}: ${name === "count" && typeof text !== "string" ? "number" : "ReactNode"}`
    );
    node[leaf.path.at(-1)!] =
      typeof text === "string"
        ? names.length === 0
          ? JSON.stringify(text)
          : `<V extends { ${params.join("; ")} }>(values: V): Filled<V> => fill(${JSON.stringify(text)}, values)`
        : `<V extends { ${params.join("; ")} }>(values: V): Filled<V> => fill(values.count === 1 ? ${JSON.stringify(text.one)} : ${JSON.stringify(text.other)}, values)`;
  }
  const write = (node: Record<string, unknown>, indent: string): string =>
    `{\n${Object.entries(node)
      .map(
        ([key, value]) =>
          `${indent}  ${key}: ${typeof value === "string" ? value : write(value as Record<string, unknown>, `${indent}  `)}`
      )
      .join(",\n")}\n${indent}}`;
  return `// Generated by scripts/generate/strings.ts from src/strings/en/. Don't edit it: edit
// the catalog, and \`bun run dev\` or \`bun run check\` writes this again.
import type { ReactNode } from "react";
import { fill, type Filled } from "@/utils/fill";

export const strings = ${write(tree, "")} as const;
`;
}

function rust(all: Leaf[]): string {
  type Module = { items: string[]; modules: Map<string, Module> };
  const top: Module = { items: [], modules: new Map() };
  for (const leaf of all) {
    let module = top;
    for (const part of leaf.path.slice(0, -1)) {
      const name = snake(part);
      if (!module.modules.has(name)) module.modules.set(name, { items: [], modules: new Map() });
      module = module.modules.get(name)!;
    }
    const key = leaf.path.at(-1)!;
    const { text, names } = leaf;
    // format!'s own placeholders are the catalog's, in snake case.
    const formatted = (template: string) =>
      `format!(${rustString(template.replace(placeholder, (_, name: string) => `{${snake(name)}}`))})`;
    if (typeof text === "string" && names.length === 0) {
      module.items.push(`pub const ${snake(key).toUpperCase()}: &str = ${rustString(text)};`);
    } else {
      const params = names
        .map(
          (name) =>
            `${snake(name)}: ${name === "count" && typeof text !== "string" ? "usize" : "impl std::fmt::Display"}`
        )
        .join(", ");
      const body =
        typeof text === "string"
          ? formatted(text)
          : `if count == 1 {\n    ${formatted(text.one)}\n} else {\n    ${formatted(text.other)}\n}`;
      module.items.push(`pub fn ${snake(key)}(${params}) -> String {\n${indent(body, "    ")}\n}`);
    }
  }
  const write = (module: Module): string =>
    [
      ...module.items,
      ...[...module.modules].map(([name, child]) => `pub mod ${name} {\n${indent(write(child), "    ")}\n}`)
    ].join("\n\n");
  return `// Generated by scripts/generate/strings.ts from src/strings/en/. Don't edit it: edit
// the catalog, and \`bun run dev\` or \`bun run check\` writes this again.
//
// Each side reads only some of the catalog, and the generator checks that
// one of them reads each key, so the compiler needn't.
#![allow(dead_code, clippy::useless_format)]

${write(top)}
`;
}

/** `text` as a Rust string literal. */
function rustString(text: string): string {
  const escaped = text.replace(/[\\"\u0000-\u001f]/g, (char) =>
    char === "\\" || char === '"' ? `\\${char}` : `\\u{${char.charCodeAt(0).toString(16)}}`
  );
  return `"${escaped}"`;
}

/** A leaf's path as the main process reads it, from `strings::`. */
function rustPath(leaf: Leaf): string {
  const key = leaf.path.at(-1)!;
  const constant = typeof leaf.text === "string" && leaf.names.length === 0;
  return [...leaf.path.slice(0, -1).map(snake), constant ? snake(key).toUpperCase() : snake(key)].join("::");
}

function indent(text: string, by: string): string {
  return text
    .split("\n")
    .map((line) => (line ? by + line : line))
    .join("\n");
}

/** The paths the sources read after `strings`, as each side writes them. */
function readPaths(): { ts: Set<string>; rust: Set<string> } {
  const ts = new Set<string>();
  const rust = new Set<string>();
  const skip = new Set([tsOut, rustOut]);
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (/\.(tsx?|rs)$/.test(entry.name) && !skip.has(path)) {
        const source = readFileSync(path, "utf8");
        for (const [, rest] of source.matchAll(/\bstrings((?:\.[A-Za-z_]\w*)+)/g)) ts.add(rest!.slice(1));
        for (const [, rest] of source.matchAll(/\bstrings((?:::[A-Za-z_]\w*)+)/g)) rust.add(rest!.slice(2));
      }
    }
  };
  walk(join(root, "src"));
  return { ts, rust };
}

/** Writes `path` only when it changes, so Vite and cargo rebuild only then. */
function writeChanged(path: string, text: string) {
  let old: string | undefined;
  try {
    old = readFileSync(path, "utf8");
  } catch {}
  if (old !== text) writeFileSync(path, text);
}

/**
 * Checks the catalog and writes both modules. Throws on a catalog either
 * side can't be generated from. A key nothing reads is a problem only when
 * `unread` is "fail", as it is for `bun run check`; while a change is being
 * made, a key is often added before it is read.
 */
export function generateStrings({ unread }: { unread: "fail" | "warn" }) {
  const { leaves: all, problems } = readCatalog();
  if (problems.length) throw new Error(`The strings' catalog has problems:\n${problems.join("\n")}`);
  writeChanged(tsOut, typescript(all));
  writeChanged(rustOut, rust(all));

  const read = readPaths();
  const unused = all
    .filter((leaf) => !read.ts.has(leaf.path.join(".")) && !read.rust.has(rustPath(leaf)))
    .map((leaf) => leaf.path);
  if (unused.length) {
    const message = `Nothing reads these strings. Read each as \`strings.file.group.key\`, or take it out of the catalog:\n${unused
      .map((path) => path.join("."))
      .join("\n")}`;
    if (unread === "fail") throw new Error(message);
    console.warn(message);
  }
}

if (import.meta.main) {
  try {
    generateStrings({ unread: process.argv.includes("--allow-unread") ? "warn" : "fail" });
  } catch (error) {
    console.error((error as Error).message);
    process.exit(1);
  }
}
