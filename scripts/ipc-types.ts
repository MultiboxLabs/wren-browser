// Generates TypeScript types for Wren's IPC payloads from the Rust definitions
// in src/main/: src/renderer/ipc/types.generated.ts (gitignored). Vite runs
// this on every build and dev start, and again when a Rust file under
// src/main/ changes (vite.config.ts). `bun run check` runs it before `tsc` so
// a fresh checkout type-checks without hand-mirrored payload shapes.
//
// Discovery is automatic: every Serialize/Deserialize struct or enum in
// src/main/ipc/*.rs, plus every external Serialize/Deserialize type named in
// an IPC handler or send signature there, is collected together with its
// transitive field and variant types across src/main/.
import { readdirSync, readFileSync, writeFileSync } from "fs";
import { join, relative } from "path";
import { fileURLToPath } from "url";
import {
  emitItem,
  isSkippedField,
  isSkippedVariant,
  itemKey,
  PRIMITIVE_NUMBER,
  PRIMITIVE_STRING,
  tsNameOf
} from "./ipc-types/emit.ts";
import {
  type ParsedModule,
  Parser,
  type RustItem,
  type RustType,
  tokenize,
  type UseBinding
} from "./ipc-types/rust-parser.ts";

const root = fileURLToPath(new URL("..", import.meta.url));
/** The Rust main-process sources, which Vite watches. */
export const rustDir = join(root, "src/main");
/** The generated TypeScript contract module (gitignored). */
export const tsOut = join(root, "src/renderer/ipc/types.generated.ts");

function modulePathOf(relFile: string): string[] {
  const inner = relFile.replace(/^src\/main\//, "").replace(/\.rs$/, "");
  const parts = inner.split("/");
  if (parts.at(-1) === "mod" || parts.at(-1) === "main") parts.pop();
  return parts;
}

function walkRustFiles(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true, recursive: true })) {
    if (!entry.isFile() || !entry.name.endsWith(".rs")) continue;
    const full = join(entry.parentPath, entry.name);
    const rel = relative(root, full).replaceAll("\\", "/");
    if (rel === "src/main/app/strings.rs") continue;
    out.push(rel);
  }
  return out.sort();
}

function parseModule(relFile: string): ParsedModule {
  const source = readFileSync(join(root, relFile), "utf8");
  const tokens = tokenize(source, relFile);
  const modulePath = modulePathOf(relFile);
  const parser = new Parser(tokens, relFile);

  const items = new Map<string, RustItem>();
  const itemOrder: string[] = [];
  const uses = new Map<string, UseBinding>();

  while (!parser.eof()) {
    const meta = parser.parseOuterMeta();
    if (parser.eof()) break;

    if (meta.isCfgTest) {
      parser.parseVisibility();
      parser.skipItem();
      continue;
    }

    const isPub = parser.parseVisibility();
    while (
      parser.is("ident", "unsafe") ||
      parser.is("ident", "async") ||
      (parser.is("ident", "const") && parser.peek(1)?.value === "fn") ||
      parser.is("ident", "extern")
    ) {
      const kw = parser.next();
      if (kw.value === "extern" && parser.is("string")) parser.next();
    }

    if (parser.is("ident", "use")) {
      parser.parseUse(isPub, uses);
    } else if (parser.is("ident", "struct")) {
      const item = parser.parseStruct(modulePath, meta.docs, meta.derives, meta.serdeMeta);
      items.set(item.name, item);
      itemOrder.push(item.name);
    } else if (parser.is("ident", "enum")) {
      const item = parser.parseEnum(modulePath, meta.docs, meta.derives, meta.serdeMeta);
      items.set(item.name, item);
      itemOrder.push(item.name);
    } else if (parser.is("ident", "type")) {
      const item = parser.parseTypeAlias(modulePath, meta.docs);
      items.set(item.name, item);
      itemOrder.push(item.name);
    } else {
      parser.skipItem();
    }
  }

  return { file: relFile, modulePath, items, itemOrder, uses, tokens };
}

function modKey(path: string[]): string {
  return path.join("::");
}

function resolveUsePath(modules: Map<string, ParsedModule>, fromMod: string[], raw: string[]): string[] | null {
  if (raw[0] === "crate") return raw.slice(1);
  if (raw[0] === "self") return [...fromMod, ...raw.slice(1)];
  if (raw[0] === "super") {
    const base = [...fromMod];
    let idx = 0;
    while (raw[idx] === "super") {
      if (base.length === 0) return null;
      base.pop();
      idx++;
    }
    return [...base, ...raw.slice(idx)];
  }
  const candidate = [...fromMod, raw[0]!];
  if (modules.has(modKey(candidate))) return [...fromMod, ...raw];
  return null;
}

function resolveItem(
  modules: Map<string, ParsedModule>,
  fromMod: ParsedModule,
  segments: string[],
  visited = new Set<string>()
): RustItem | null {
  if (segments.length === 0) return null;
  const first = segments[0]!;

  if (first === "crate" || first === "super" || first === "self") {
    const abs = resolveUsePath(modules, fromMod.modulePath, segments);
    return abs ? lookupAbsPath(modules, abs, visited) : null;
  }

  if (segments.length === 1) {
    const local = fromMod.items.get(first);
    if (local) return local;
  }

  const binding = fromMod.uses.get(first);
  if (binding) {
    const absBase = resolveUsePath(modules, fromMod.modulePath, binding.path);
    if (absBase) return lookupAbsPath(modules, [...absBase, ...segments.slice(1)], visited);
    return null;
  }

  return lookupAbsPath(modules, [...fromMod.modulePath, ...segments], visited);
}

function lookupAbsPath(
  modules: Map<string, ParsedModule>,
  abs: string[],
  visited: Set<string>,
  depth = 0
): RustItem | null {
  if (abs.length === 0 || depth > 16) return null;
  const key = abs.join("::");
  if (visited.has(key)) return null;
  visited.add(key);

  const itemName = abs.at(-1)!;
  const parentMod = modules.get(modKey(abs.slice(0, -1)));
  if (parentMod) {
    const direct = parentMod.items.get(itemName);
    if (direct) return direct;
    const reexport = parentMod.uses.get(itemName);
    if (reexport?.isPub) {
      const target = resolveUsePath(modules, parentMod.modulePath, reexport.path);
      if (target) return lookupAbsPath(modules, target, visited, depth + 1);
    }
  }

  for (let split = abs.length - 1; split >= 1; split--) {
    const mod = modules.get(modKey(abs.slice(0, split - 1)));
    const head = abs[split - 1]!;
    const reexport = mod?.uses.get(head);
    if (mod && reexport?.isPub) {
      const base = resolveUsePath(modules, mod.modulePath, reexport.path);
      if (base) {
        const next = [...base, ...abs.slice(split)];
        if (next.join("::") !== key) {
          const found = lookupAbsPath(modules, next, visited, depth + 1);
          if (found) return found;
        }
      }
    }
  }

  return null;
}

function collectTypePaths(type: RustType, out: { segments: string[]; line: number }[]) {
  switch (type.kind) {
    case "unit":
      return;
    case "tuple":
      for (const item of type.items) collectTypePaths(item, out);
      return;
    case "array":
    case "slice":
      collectTypePaths(type.elem, out);
      return;
    case "path":
      out.push({ segments: type.segments, line: type.line });
      for (const arg of type.args) collectTypePaths(arg, out);
      return;
  }
}

/**
 * Scans an `src/main/ipc/*.rs` file for types explicitly named in IPC handler
 * or send signatures (turbofish `::<T>`, closure params/returns, and
 * `pub fn send_*`/`broadcast_*`/`ask_*` parameters).
 */
function scanIpcTypeRefs(mod: ParsedModule): RustType[] {
  const refs: RustType[] = [];
  const tokens = mod.tokens;
  const n = tokens.length;

  const tryParseAt = (startPos: number): { type: RustType; endPos: number } | null => {
    const p = new Parser(tokens, mod.file);
    p.pos = startPos;
    try {
      const type = p.parseType();
      return { type, endPos: p.pos };
    } catch {
      return null;
    }
  };

  for (let i = 0; i < n; i++) {
    const t = tokens[i]!;

    if (t.kind === "punct" && t.value === "#" && tokens[i + 1]?.value === "[" && tokens[i + 2]?.value === "cfg") {
      let j = i + 3;
      let isTest = false;
      while (j < n && tokens[j]?.value !== "]") {
        if (tokens[j]?.value === "test") isTest = true;
        j++;
      }
      if (isTest) break;
    }

    if (t.kind === "punct" && t.value === "::" && tokens[i + 1]?.value === "<") {
      let pos = i + 2;
      while (pos < n && tokens[pos]?.value !== ">") {
        if (tokens[pos]?.value === "_") {
          pos++;
        } else {
          const parsed = tryParseAt(pos);
          if (!parsed) break;
          refs.push(parsed.type);
          pos = parsed.endPos;
        }
        if (tokens[pos]?.value === ",") pos++;
        else break;
      }
      continue;
    }

    if (t.kind === "punct" && t.value === "|") {
      let j = i + 1;
      let depth = 0;
      const paramTypes: RustType[] = [];
      let valid = true;
      while (j < n) {
        const cur = tokens[j]!;
        if (depth === 0 && cur.kind === "punct" && cur.value === "|") break;
        if (
          cur.kind === "punct" &&
          (cur.value === "(" || cur.value === "[" || cur.value === "{" || cur.value === "<")
        ) {
          depth++;
        } else if (
          cur.kind === "punct" &&
          (cur.value === ")" || cur.value === "]" || cur.value === "}" || cur.value === ">")
        ) {
          depth--;
          if (depth < 0) {
            valid = false;
            break;
          }
        } else if (cur.kind === "punct" && cur.value === ";") {
          valid = false;
          break;
        } else if (depth === 0 && cur.kind === "punct" && cur.value === ":") {
          const parsed = tryParseAt(j + 1);
          if (parsed) {
            paramTypes.push(parsed.type);
            j = parsed.endPos;
            continue;
          }
        }
        j++;
      }
      if (valid && j < n && tokens[j]?.value === "|") {
        for (const pt of paramTypes) refs.push(pt);
        if (tokens[j + 1]?.value === "->") {
          const ret = tryParseAt(j + 2);
          if (ret) refs.push(ret.type);
        }
      }
      continue;
    }

    if (
      t.kind === "ident" &&
      t.value === "pub" &&
      tokens[i + 1]?.value === "fn" &&
      tokens[i + 2]?.kind === "ident" &&
      /^(?:send_|broadcast_|ask_)/.test(tokens[i + 2]!.value)
    ) {
      let j = i + 3;
      while (j < n && tokens[j]?.value !== "(") j++;
      if (tokens[j]?.value === "(") {
        j++;
        let depth = 1;
        while (j < n && depth > 0) {
          const cur = tokens[j]!;
          if (cur.kind === "punct" && cur.value === "(") depth++;
          else if (cur.kind === "punct" && cur.value === ")") depth--;
          else if (depth === 1 && cur.kind === "punct" && cur.value === ":") {
            const parsed = tryParseAt(j + 1);
            if (parsed) {
              refs.push(parsed.type);
              j = parsed.endPos;
              continue;
            }
          }
          j++;
        }
      }
    }
  }

  return refs;
}

function isWireType(
  type: RustType,
  fromMod: ParsedModule,
  modules: Map<string, ParsedModule>,
  seen = new Set<string>()
): boolean {
  switch (type.kind) {
    case "unit":
      return true;
    case "tuple":
      return type.items.every((t) => isWireType(t, fromMod, modules, seen));
    case "array":
    case "slice":
      return isWireType(type.elem, fromMod, modules, seen);
    case "path": {
      const last = type.segments.at(-1)!;
      if (type.segments.length === 1 && (last === "bool" || PRIMITIVE_NUMBER.has(last) || PRIMITIVE_STRING.has(last))) {
        return true;
      }
      if (last === "dyn" || last === "impl" || last === "fn") return false;
      if (["Option", "Vec", "Box", "Cow", "HashSet", "BTreeSet", "HashMap", "BTreeMap"].includes(last)) {
        return type.args.every((a) => isWireType(a, fromMod, modules, seen));
      }
      if (
        (type.segments.length === 2 && type.segments[0] === "serde_json" && last === "Value") ||
        (type.segments.length === 1 && last === "Value")
      ) {
        return true;
      }
      const resolved = resolveItem(modules, fromMod, type.segments);
      if (!resolved) return false;
      const key = itemKey(resolved);
      if (seen.has(key)) return true;
      seen.add(key);
      if (resolved.kind === "alias") {
        const mod = modules.get(modKey(resolved.modulePath))!;
        return isWireType(resolved.target, mod, modules, seen);
      }
      return resolved.serialize || resolved.deserialize;
    }
  }
}

function isWireItem(item: RustItem, modules: Map<string, ParsedModule>): boolean {
  if (item.kind === "alias") {
    const mod = modules.get(modKey(item.modulePath))!;
    return isWireType(item.target, mod, modules);
  }
  return item.serialize || item.deserialize;
}

function collectItemFieldTypes(item: RustItem): RustType[] {
  const out: RustType[] = [];
  if (item.kind === "alias") {
    out.push(item.target);
  } else if (item.kind === "struct") {
    for (const f of item.fields) {
      if (!isSkippedField(f.serde, item)) out.push(f.type);
    }
    for (const f of item.tupleFields) {
      if (!isSkippedField(f.serde, item)) out.push(f.type);
    }
  } else {
    for (const v of item.variants) {
      if (isSkippedVariant(v.serde, item)) continue;
      for (const f of v.fields) {
        if (!isSkippedField(f.serde, item)) out.push(f.type);
      }
      for (const f of v.tupleFields) out.push(f.type);
    }
  }
  return out;
}

function writeChanged(path: string, text: string) {
  let old: string | undefined;
  try {
    old = readFileSync(path, "utf8");
  } catch {}
  if (old !== text) writeFileSync(path, text);
}

/**
 * Parses `src/main/`, discovers every Rust IPC payload type and its transitive
 * dependencies, and writes `src/renderer/ipc/types.generated.ts`.
 */
export function generateIpcTypes(): { count: number } {
  const files = walkRustFiles(rustDir);
  const modules = new Map<string, ParsedModule>();
  for (const file of files) {
    const mod = parseModule(file);
    modules.set(modKey(mod.modulePath), mod);
  }

  const discovered = new Map<string, RustItem>();
  const queue: RustItem[] = [];
  const enqueue = (item: RustItem) => {
    if (!isWireItem(item, modules)) return;
    const key = itemKey(item);
    if (discovered.has(key)) return;
    discovered.set(key, item);
    queue.push(item);
  };

  for (const mod of modules.values()) {
    if (mod.modulePath[0] !== "ipc") continue;
    for (const name of mod.itemOrder) {
      const item = mod.items.get(name)!;
      if (item.kind !== "alias" && isWireItem(item, modules)) enqueue(item);
    }
    for (const refType of scanIpcTypeRefs(mod)) {
      const paths: { segments: string[]; line: number }[] = [];
      collectTypePaths(refType, paths);
      for (const { segments } of paths) {
        const resolved = resolveItem(modules, mod, segments);
        if (resolved && isWireItem(resolved, modules)) enqueue(resolved);
      }
    }
  }

  while (queue.length > 0) {
    const item = queue.shift()!;
    const fromMod = modules.get(modKey(item.modulePath))!;
    const typeParams = new Set(item.typeParams);
    for (const rustType of collectItemFieldTypes(item)) {
      const paths: { segments: string[]; line: number }[] = [];
      collectTypePaths(rustType, paths);
      for (const { segments } of paths) {
        if (segments.length === 1 && typeParams.has(segments[0]!)) continue;
        const resolved = resolveItem(modules, fromMod, segments);
        if (resolved && isWireItem(resolved, modules)) enqueue(resolved);
      }
    }
  }

  const tsNames = new Map<string, string>();
  const usedNames = new Map<string, RustItem>();
  const sortedItems = [...discovered.values()].sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line);
  for (const item of sortedItems) {
    const name = tsNameOf(item);
    const prev = usedNames.get(name);
    if (prev) {
      throw new Error(
        `IPC type name collision for \`${name}\`: ${prev.file}:${prev.line} and ${item.file}:${item.line}`
      );
    }
    usedNames.set(name, item);
    tsNames.set(itemKey(item), name);
  }

  const resolve = (fromMod: ParsedModule, segments: string[]) => resolveItem(modules, fromMod, segments);
  const sections: string[] = [];
  let currentFile = "";
  for (const item of sortedItems) {
    if (item.file !== currentFile) {
      currentFile = item.file;
      sections.push(`// ${currentFile}`);
    }
    const fromMod = modules.get(modKey(item.modulePath))!;
    sections.push(emitItem(item, fromMod, resolve, tsNames));
  }

  const output = `// Generated by scripts/ipc-types.ts from src/main/. Don't edit it: edit
// the Rust definitions, and \`bun run dev\` or \`bun run check\` writes this again.

${sections.join("\n\n")}
`;

  writeChanged(tsOut, output);
  return { count: sortedItems.length };
}

if (import.meta.main) {
  try {
    const { count } = generateIpcTypes();
    console.log(`ipc-types: generated ${count} types into src/renderer/ipc/types.generated.ts.`);
  } catch (error) {
    console.error((error as Error).message);
    process.exit(1);
  }
}
