// Checks the architectural and IPC boundaries that TypeScript and Cargo don't
// enforce on their own:
//
// - `objc2` stays in `src/main/platform/macos/`, and the `windows` /
//   `windows_sys` crates stay in `src/main/platform/windows/`;
// - `src/main/db/`, `pages/` and `platform/` import no part and no other layer,
//   and `menus/` never imports `ipc/`;
// - no layer calls the core: layers use only its `State`, `strings`,
//   `channel` and `main_thread`, and the main menu's popup alone hands a
//   command to `app::commands::menu_command`;
// - `radix-ui` stays in `src/renderer/components/ui/`;
// - `src/renderer/` imports across folders with `@/`, never `../`;
// - every IPC call/event name in `src/renderer/ipc/` exists on the Rust side,
//   and every handler/send name in `src/main/ipc/` exists in `src/renderer/ipc/`;
// - every file in `src/main/ipc/` but the layer's own pairs with one in
//   `src/renderer/ipc/`, named in kebab case;
// - code for one platform lives in `src/main/platform/`'s folders: no
//   platform `cfg` elsewhere but the crate's entry points.
import { readdirSync, readFileSync } from "fs";
import { join, relative } from "path";
import { fileURLToPath } from "url";

const root = fileURLToPath(new URL("..", import.meta.url));
const issues: string[] = [];

function walk(dir: string, ext: RegExp, exclude = new Set<string>()): string[] {
  const full = join(root, dir);
  const out: string[] = [];
  for (const entry of readdirSync(full, { withFileTypes: true, recursive: true })) {
    if (!entry.isFile() || !ext.test(entry.name)) continue;
    const file = join(entry.parentPath, entry.name);
    const rel = relative(root, file).replaceAll("\\", "/");
    if (!exclude.has(rel)) out.push(rel);
  }
  return out.sort();
}

/** Blanks comments, strings and character literals, keeping every newline,
 * so the braces and attributes left are the code's own. */
function codeOnly(source: string): string {
  const blank = (text: string) => text.replace(/[^\n]/g, " ");
  let out = "";
  let i = 0;
  while (i < source.length) {
    const rest = source.slice(i, i + 16);
    let end = i + 1;
    if (rest.startsWith("//")) {
      const newline = source.indexOf("\n", i);
      end = newline < 0 ? source.length : newline;
    } else if (rest.startsWith("/*")) {
      const close = source.indexOf("*/", i + 2);
      end = close < 0 ? source.length : close + 2;
    } else if (/^r#*"/.test(rest) && !/\w/.test(source[i - 1] ?? "")) {
      const hashes = /^r(#*)"/.exec(rest)![1];
      const close = source.indexOf(`"${hashes}`, i + hashes.length + 2);
      end = close < 0 ? source.length : close + hashes.length + 1;
    } else if (source[i] === '"') {
      end = i + 1;
      while (end < source.length && source[end] !== '"') end += source[end] === "\\" ? 2 : 1;
      end += 1;
    } else if (source[i] === "'") {
      const literal = /^'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^\\'])'/.exec(rest);
      if (literal) end = i + literal[0].length;
      else {
        out += "'";
        i += 1;
        continue;
      }
    } else {
      out += source[i];
      i += 1;
      continue;
    }
    out += blank(source.slice(i, end));
    i = end;
  }
  return out;
}

/** Strips line and block comments while keeping line count intact. */
function stripComments(source: string): string {
  return source.replace(/\/\*[\s\S]*?\*\//g, (block) => block.replace(/[^\n]/g, " ")).replace(/\/\/[^\n]*/g, "");
}

function lineOf(source: string, index: number): number {
  return source.slice(0, index).split("\n").length;
}

const rustFiles = walk("src/main", /\.rs$/, new Set(["src/main/app/strings.rs"]));
const rendererFiles = walk(
  "src/renderer",
  /\.tsx?$/,
  new Set(["src/renderer/strings.ts", "src/renderer/utils/cn-tables.ts"])
);

// 1. Rust boundaries: platform crate isolation and main-process layer call direction.
// Matches imports and paths into the external `windows` / `windows_sys` crates
// without matching Wren's own `crate::windows` module, local `mod windows;`
// submodules (e.g. `src/main/db/mod.rs`), or local `windows` variables.
const WINDOWS_CRATE =
  /\b(?:use|extern\s+crate)\s+(?:::)?windows(?:_sys)?(?:::|;|\s+as\b)|(?<![a-zA-Z0-9_:])::windows(?:_sys)?::|(?<![a-zA-Z0-9_:])windows_sys::|(?<![a-zA-Z0-9_:])windows::(?:Win32|core|Wdk|UI)\b/g;
// In a file declaring `mod windows;`, bare `use windows::...` resolves to that
// local submodule in Rust; only `::windows`, `extern crate`, `windows_sys`, or
// the crate's Win32/core/Wdk/UI namespaces reach the external crates.
const WINDOWS_CRATE_SHADOWED =
  /\bextern\s+crate\s+(?:::)?windows(?:_sys)?(?:::|;|\s+as\b)|\buse\s+(?:::windows(?:_sys)?|windows_sys)(?:::|;|\s+as\b)|(?<![a-zA-Z0-9_:])::windows(?:_sys)?::|(?<![a-zA-Z0-9_:])windows_sys::|(?<![a-zA-Z0-9_:])windows::(?:Win32|core|Wdk|UI)\b/g;

const isolatedLayers = new Set(["db", "pages", "platform"]);
const rustStrings = new Set<string>();
const rustIpcNames: { name: string; file: string; line: number }[] = [];

for (const file of rustFiles) {
  const code = stripComments(readFileSync(join(root, file), "utf8"));

  if (!file.startsWith("src/main/platform/macos/")) {
    for (const match of code.matchAll(/\bobjc2\b/g)) {
      issues.push(`${file}:${lineOf(code, match.index)}: objc2 is allowed only in src/main/platform/macos/`);
    }
  }

  if (!file.startsWith("src/main/platform/windows/")) {
    const pattern = /\bmod\s+windows\s*;/.test(code) ? WINDOWS_CRATE_SHADOWED : WINDOWS_CRATE;
    for (const match of code.matchAll(pattern)) {
      issues.push(
        `${file}:${lineOf(code, match.index)}: windows/windows_sys crates are allowed only in src/main/platform/windows/`
      );
    }
  }

  const top = file.split("/")[2];
  if (isolatedLayers.has(top)) {
    for (const match of code.matchAll(/\buse\s+crate::([a-z_]+)/g)) {
      const target = match[1];
      if (target !== "app" && target !== top) {
        issues.push(`${file}:${lineOf(code, match.index)}: src/main/${top}/ must not import crate::${target}`);
      }
    }
  }
  if (top === "menus") {
    for (const match of code.matchAll(/\bcrate::ipc\b/g)) {
      issues.push(`${file}:${lineOf(code, match.index)}: src/main/menus/ must not call crate::ipc`);
    }
  }

  for (const match of code.matchAll(/"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g)) {
    rustStrings.add(match[1]);
  }

  if (file.startsWith("src/main/ipc/")) {
    const patterns = [
      /\.(?:handle|handle_call|send)\(\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g,
      /(?:bridge::send|broadcast_with_settings_window)\(\s*[^,\n]+,\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g
    ];
    for (const pattern of patterns) {
      for (const match of code.matchAll(pattern)) {
        rustIpcNames.push({ name: match[1], file, line: lineOf(code, match.index) });
      }
    }
  }
}

// 1b. What a layer uses of the core (src/main/README.md, "Which way calls go").
const layerDirs = ["ipc", "menus", "db", "pages", "platform"].map((layer) => `src/main/${layer}/`);
const coreUses = new Set(["self", "State", "strings", "channel", "main_thread"]);
const POPUP = "src/main/menus/main_menu/popup.rs";
for (const file of rustFiles) {
  if (!layerDirs.some((dir) => file.startsWith(dir))) continue;
  const code = stripComments(readFileSync(join(root, file), "utf8"));
  const used: { name: string; index: number }[] = [];
  for (const match of code.matchAll(/\bcrate::app::\{([^}]*)\}/g)) {
    for (const name of match[1].split(",")) {
      const trimmed = name.trim().split(/::|\s/)[0];
      if (trimmed) used.push({ name: trimmed, index: match.index });
    }
  }
  for (const match of code.matchAll(/(?<![\w:])(?:crate::)?app::([A-Za-z_]+)(?:::([A-Za-z_]+))?/g)) {
    const [, name, member] = match;
    if (file === POPUP && name === "commands" && member === "menu_command") continue;
    used.push({ name, index: match.index });
  }
  for (const { name, index } of used) {
    if (!coreUses.has(name)) {
      issues.push(
        `${file}:${lineOf(code, index)}: a layer uses only State, strings, channel and main_thread of crate::app, not ${name}`
      );
    }
  }
}

// 1c. Code for one platform lives in `src/main/platform/`'s folders
// (src/main/platform/README.md). Nothing else has a platform's `cfg` but the
// crate's entry points, and an interface file of `platform/` has none but
// the one form for a type only one platform builds yet.
const PLATFORM_CFG = /\b(?:target_os|target_family|target_vendor|unix|windows)\b/;
const ENTRY_POINTS = new Set(["src/main/main.rs", "src/main/lib.rs"]);
const interfaceFile = (file: string) =>
  /^src\/main\/platform\/[^/]+\.rs$/.test(file) && file !== "src/main/platform/mod.rs";
for (const file of rustFiles) {
  const inFolders = file.startsWith("src/main/platform/macos/") || file.startsWith("src/main/platform/windows/");
  if (inFolders || file === "src/main/platform/mod.rs" || ENTRY_POINTS.has(file)) continue;
  const code = codeOnly(readFileSync(join(root, file), "utf8"));
  for (const match of code.matchAll(/#!?\[\s*cfg(_attr)?\s*\(/g)) {
    let depth = 0;
    let end = match.index;
    for (; end < code.length; end++) {
      if (code[end] === "[") depth++;
      else if (code[end] === "]" && --depth === 0) break;
    }
    const attribute = code.slice(match.index, end + 1);
    if (!PLATFORM_CFG.test(attribute)) continue;
    const expectsGap =
      interfaceFile(file) &&
      /^#\[ ?cfg_attr ?\( ?target_os ?= ?[^,]*, ?expect ?\( ?dead_code ?, ?reason ?=/.test(
        attribute.replace(/\s+/g, " ")
      );
    if (expectsGap) continue;
    issues.push(
      interfaceFile(file)
        ? `${file}:${lineOf(code, match.index)}: an interface file of platform/ passes through to each platform's folder, with no platform cfg`
        : `${file}:${lineOf(code, match.index)}: code for one platform goes in src/main/platform/'s folders, not behind a cfg here`
    );
  }
}

// 2. Renderer boundaries: radix-ui isolation, @/ imports, and IPC string collection.
const tsIpcStrings = new Set<string>();
const tsIpcNames: { name: string; file: string; line: number }[] = [];

for (const file of rendererFiles) {
  const code = stripComments(readFileSync(join(root, file), "utf8"));

  if (!file.startsWith("src/renderer/components/ui/")) {
    for (const match of code.matchAll(/\bfrom\s+["']radix-ui["']/g)) {
      issues.push(`${file}:${lineOf(code, match.index)}: import radix-ui only inside src/renderer/components/ui/`);
    }
  }

  for (const match of code.matchAll(/(?:\bfrom\s+|\bimport\s*\(\s*)["']\.\.\//g)) {
    issues.push(`${file}:${lineOf(code, match.index)}: use @/ instead of ../ across src/renderer/ folders`);
  }

  if (file.startsWith("src/renderer/ipc/")) {
    for (const match of code.matchAll(/"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g)) {
      tsIpcStrings.add(match[1]);
    }
    for (const match of code.matchAll(/\.(?:invoke|on)(?:<[^(\n]*>)?\(\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g)) {
      tsIpcNames.push({ name: match[1], file, line: lineOf(code, match.index) });
    }
  }
}

// 3. IPC message-name parity between Rust and TypeScript.
for (const { name, file, line } of tsIpcNames) {
  if (!rustStrings.has(name)) {
    issues.push(`${file}:${line}: IPC message "${name}" has no matching string in src/main/`);
  }
}
for (const { name, file, line } of rustIpcNames) {
  if (!tsIpcStrings.has(name)) {
    issues.push(`${file}:${line}: IPC message "${name}" has no matching string in src/renderer/ipc/`);
  }
}

// 4. Each file of `src/main/ipc/` is one side of a page's calls, so it pairs
// with a file of `src/renderer/ipc/` (src/main/ipc/README.md). Beside them,
// the layer has its own `mod.rs`, `changes.rs` and `told.rs`.
const ipcOwnFiles = new Set(["mod", "changes", "told"]);
const rendererIpcFiles = new Set(
  rendererFiles
    .filter((file) => file.startsWith("src/renderer/ipc/"))
    .map((file) => file.slice("src/renderer/ipc/".length))
);
for (const file of rustFiles) {
  if (!file.startsWith("src/main/ipc/")) continue;
  const name = file.slice("src/main/ipc/".length).replace(/\.rs$/, "");
  if (ipcOwnFiles.has(name)) continue;
  const pair = `${name.replaceAll("_", "-")}.ts`;
  if (name.includes("/") || !rendererIpcFiles.has(pair)) {
    issues.push(`${file}: pairs with no src/renderer/ipc/${pair}; src/main/ipc/ holds only a page's calls`);
  }
}

if (issues.length) {
  console.error(`boundaries: found ${issues.length} violation(s):`);
  for (const issue of issues) console.error(`  ${issue}`);
  process.exit(1);
}
console.log(
  `boundaries: checked ${rustFiles.length} Rust files, ${rendererFiles.length} renderer files, and ${tsIpcStrings.size} IPC messages.`
);
