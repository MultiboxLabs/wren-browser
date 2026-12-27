// The boundaries TypeScript and Cargo don't enforce on their own, as
// functions of a file's path and text. scripts/check/boundaries.ts runs them
// over the tree, and scripts/check/boundary-rules.test.ts shows each one
// failing:
//
// - the crates Cargo.toml gives one platform alone stay in that platform's
//   folder of `src/main/platform/`;
// - `src/main/db/`, `pages/` and `platform/` reach no part and no other layer,
//   and `menus/` never reaches `ipc/`;
// - no layer calls the core: layers use only its `State`, `strings`,
//   `channel` and `main_thread`, and `menus/` alone hands a main-menu command
//   to `app::commands::menu_command`;
// - code for one platform lives in `src/main/platform/`'s folders: no
//   platform `cfg` elsewhere but the crate's entry points;
// - `radix-ui` stays in `src/renderer/components/ui/`;
// - `src/renderer/` imports across folders with `@/`, never `../`;
// - every IPC call/event name in `src/renderer/ipc/` is a string on the Rust
//   side, and every handler/send name in `src/main/ipc/` is one in
//   `src/renderer/ipc/`;
// - every file in `src/main/ipc/` but the layer's own pairs with one in
//   `src/renderer/ipc/`, named in kebab case.
//
// They read text, not syntax, so a rule catches only the forms its fixture
// shows it catching. Add the fixture before trusting a new form.

/** Something a rule found. A file-level issue has no line. */
export type Issue = { file: string; line?: number; message: string };

/** Blanks comments, strings and character literals, keeping every newline,
 * so the paths, braces and attributes left are the code's own. */
export function codeOnly(source: string): string {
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
      // Rust's block comments nest.
      let depth = 0;
      end = i;
      while (end < source.length) {
        if (source.startsWith("/*", end)) {
          depth++;
          end += 2;
        } else if (source.startsWith("*/", end)) {
          end += 2;
          if (--depth === 0) break;
        } else end++;
      }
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
export function stripComments(source: string): string {
  return source.replace(/\/\*[\s\S]*?\*\//g, (block) => block.replace(/[^\n]/g, " ")).replace(/\/\/[^\n]*/g, "");
}

function lineOf(source: string, index: number): number {
  return source.slice(0, index).split("\n").length;
}

/** The crates one platform alone builds, by the names Rust code uses. */
export type PlatformCrates = { macos: string[]; windows: string[] };

/** Reads them from Cargo.toml's two `[target.'cfg(target_os = "…")'.dependencies]`
 * tables, so the rule follows the manifest and keeps no list of its own. */
export function platformCrates(cargoToml: string): PlatformCrates {
  const table = (os: string) => {
    const header = `[target.'cfg(target_os = "${os}")'.dependencies]`;
    const start = cargoToml.indexOf(header);
    if (start < 0) return [];
    const rest = cargoToml.slice(start + header.length);
    const next = rest.search(/^\[/m);
    const body = next < 0 ? rest : rest.slice(0, next);
    return [...body.matchAll(/^([A-Za-z0-9_-]+)\s*=/gm)].map((match) => match[1].replaceAll("-", "_"));
  };
  return { macos: table("macos"), windows: table("windows") };
}

/** A path into one of `names`, as `name::`, `use name;` or `name as`, and not
 * a longer name or a module of our own (`crate::name`, `super::name`). */
function crateUse(names: string[]): RegExp {
  const any = [...names].sort((a, b) => b.length - a.length).join("|");
  return new RegExp(`(?<![A-Za-z0-9_:])(?:::)?(${any})(?:::|\\s*;|\\s+as\\b)`, "g");
}

// Paths into the external `windows` / `windows_sys` crates, without matching
// Wren's own `crate::windows` module, a local `mod windows;` (as in
// `src/main/db/mod.rs`), or a local `windows` variable.
const WINDOWS_CRATE =
  /\b(?:use|extern\s+crate)\s+(?:::)?windows(?:_sys)?(?:::|;|\s+as\b)|(?<![a-zA-Z0-9_:])::windows(?:_sys)?::|(?<![a-zA-Z0-9_:])windows_sys::|(?<![a-zA-Z0-9_:])windows::(?:Win32|core|Wdk|UI)\b/g;
// In a file declaring `mod windows;`, bare `use windows::...` resolves to that
// local submodule in Rust; only `::windows`, `extern crate`, `windows_sys`, or
// the crate's Win32/core/Wdk/UI namespaces reach the external crates.
const WINDOWS_CRATE_SHADOWED =
  /\bextern\s+crate\s+(?:::)?windows(?:_sys)?(?:::|;|\s+as\b)|\buse\s+(?:::windows(?:_sys)?|windows_sys)(?:::|;|\s+as\b)|(?<![a-zA-Z0-9_:])::windows(?:_sys)?::|(?<![a-zA-Z0-9_:])windows_sys::|(?<![a-zA-Z0-9_:])windows::(?:Win32|core|Wdk|UI)\b/g;

const NAME = "[A-Za-z_][A-Za-z0-9_]*";

/** How many modules lie between the crate's root and a file's own module:
 * `src/main/db/windows.rs` and `src/main/db/windows/mod.rs` are both 2. */
function moduleDepth(file: string): number {
  const parts = file.slice("src/main/".length).replace(/\.rs$/, "").split("/");
  if (parts.at(-1) === "mod") parts.pop();
  return parts.length;
}

/** The modules of the crate that a file's paths reach, however they are
 * written: `crate::a`, each of `crate::{a, b::c}`, and the name that a run of
 * `super::` lands on once it has climbed to the crate's root. */
export function crateModules(file: string, code: string): { name: string; index: number }[] {
  const found: { name: string; index: number }[] = [];
  const first = (item: string, index: number) => {
    const name = new RegExp(`^\\s*(${NAME})`).exec(item)?.[1];
    if (name) found.push({ name, index });
  };
  // The first name of each item between the braces that open at `open`.
  const group = (open: number, index: number) => {
    let depth = 0;
    let start = open + 1;
    for (let i = open; i < code.length; i++) {
      if (code[i] === "{") depth++;
      else if (code[i] === "}" && --depth === 0) return first(code.slice(start, i), index);
      else if (code[i] === "," && depth === 1) {
        first(code.slice(start, i), index);
        start = i + 1;
      }
    }
  };
  const reach = (match: RegExpMatchArray, target: string) => {
    const index = match.index!;
    if (target === "{") group(index + match[0].length - 1, index);
    else found.push({ name: target, index });
  };
  for (const match of code.matchAll(new RegExp(`\\bcrate::(\\{|${NAME})`, "g"))) reach(match, match[1]);
  const depth = moduleDepth(file);
  for (const match of code.matchAll(new RegExp(`(?<![A-Za-z0-9_:])((?:super::)+)(\\{|${NAME})`, "g"))) {
    if (match[1].length / "super::".length === depth) reach(match, match[2]);
  }
  return found;
}

const ISOLATED_LAYERS = new Set(["db", "pages", "platform"]);
const LAYERS = new Set(["ipc", "menus", "db", "pages", "platform"]);
// What a layer may use of the core (src/main/README.md, "Which way calls go").
const CORE_USES = new Set(["self", "State", "strings", "channel", "main_thread"]);
const PLATFORM_CFG = /\b(?:target_os|target_family|target_vendor|unix|windows)\b/;
const ENTRY_POINTS = new Set(["src/main/main.rs", "src/main/lib.rs"]);

/** What a Rust file of `src/main/` breaks. */
export function rustIssues(file: string, source: string, crates: PlatformCrates): Issue[] {
  const issues: Issue[] = [];
  const code = codeOnly(source);
  const at = (index: number, message: string) => issues.push({ file, line: lineOf(code, index), message });
  const top = file.split("/")[2];
  const inMacos = file.startsWith("src/main/platform/macos/");
  const inWindows = file.startsWith("src/main/platform/windows/");

  // A platform's crates stay in its folder.
  if (!inMacos && crates.macos.length) {
    for (const match of code.matchAll(crateUse(crates.macos))) {
      at(match.index, `${match[1]} is allowed only in src/main/platform/macos/`);
    }
  }
  if (!inWindows) {
    const pattern = /\bmod\s+windows\s*;/.test(code) ? WINDOWS_CRATE_SHADOWED : WINDOWS_CRATE;
    for (const match of code.matchAll(pattern)) {
      at(match.index, "windows/windows_sys crates are allowed only in src/main/platform/windows/");
    }
    const others = crates.windows.filter((name) => name !== "windows" && name !== "windows_sys");
    if (others.length) {
      for (const match of code.matchAll(crateUse(others))) {
        at(match.index, `${match[1]} is allowed only in src/main/platform/windows/`);
      }
    }
  }

  // Which way calls go between the layers and the parts.
  if (ISOLATED_LAYERS.has(top) || top === "menus") {
    for (const { name, index } of crateModules(file, code)) {
      if (ISOLATED_LAYERS.has(top) && name !== "app" && name !== top) {
        at(index, `src/main/${top}/ must not reach crate::${name}`);
      }
      if (top === "menus" && name === "ipc") at(index, "src/main/menus/ must not call crate::ipc");
    }
  }

  // What a layer uses of the core.
  if (LAYERS.has(top)) {
    const used: { name: string; index: number }[] = [];
    for (const match of code.matchAll(/\bcrate::app::\{([^}]*)\}/g)) {
      for (const name of match[1].split(",")) {
        const trimmed = name.trim().split(/::|\s/)[0];
        if (trimmed) used.push({ name: trimmed, index: match.index });
      }
    }
    for (const match of code.matchAll(/(?<![\w:])(?:crate::)?app::([A-Za-z_]+)(?:::([A-Za-z_]+))?/g)) {
      const [, name, member] = match;
      if (top === "menus" && name === "commands" && member === "menu_command") continue;
      used.push({ name, index: match.index });
    }
    for (const { name, index } of used) {
      if (!CORE_USES.has(name)) {
        at(index, `a layer uses only State, strings, channel and main_thread of crate::app, not ${name}`);
      }
    }
  }

  // Code for one platform lives in `platform/`'s folders. An interface file of
  // `platform/` has no `cfg` but the one form for a type that only one
  // platform builds yet.
  if (!inMacos && !inWindows && file !== "src/main/platform/mod.rs" && !ENTRY_POINTS.has(file)) {
    const interfaceFile = /^src\/main\/platform\/[^/]+\.rs$/.test(file);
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
        interfaceFile &&
        /^#\[ ?cfg_attr ?\( ?target_os ?= ?[^,]*, ?expect ?\( ?dead_code ?, ?reason ?=/.test(
          attribute.replace(/\s+/g, " ")
        );
      if (expectsGap) continue;
      at(
        match.index,
        interfaceFile
          ? "an interface file of platform/ passes through to each platform's folder, with no platform cfg"
          : "code for one platform goes in src/main/platform/'s folders, not behind a cfg here"
      );
    }
  }
  return issues;
}

/** What a file of `src/renderer/` breaks. */
export function rendererIssues(file: string, source: string): Issue[] {
  const issues: Issue[] = [];
  const code = stripComments(source);
  const at = (index: number, message: string) => issues.push({ file, line: lineOf(code, index), message });
  if (!file.startsWith("src/renderer/components/ui/")) {
    for (const match of code.matchAll(/\bfrom\s+["']radix-ui["']/g)) {
      at(match.index, "import radix-ui only inside src/renderer/components/ui/");
    }
  }
  for (const match of code.matchAll(/(?:\bfrom\s+|\bimport\s*\(\s*)["']\.\.\//g)) {
    at(match.index, "use @/ instead of ../ across src/renderer/ folders");
  }
  return issues;
}

/** One side's IPC names: every dotted string a file holds, and the names it
 * registers or sends, with their lines. */
export type IpcNames = { strings: string[]; names: { name: string; file: string; line: number }[] };

const DOTTED = /"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g;

/** A Rust file's. Any file of `src/main/` may hold a name as a string, but
 * only one of `src/main/ipc/` registers or sends it. */
export function rustIpc(file: string, source: string): IpcNames {
  const code = stripComments(source);
  const found: IpcNames = { strings: [...code.matchAll(DOTTED)].map((match) => match[1]), names: [] };
  if (!file.startsWith("src/main/ipc/")) return found;
  const patterns = [
    /\.(?:handle|handle_call|send)\(\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g,
    /(?:bridge::send|broadcast_with_settings_window)\(\s*[^,\n]+,\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g
  ];
  for (const pattern of patterns) {
    for (const match of code.matchAll(pattern)) {
      found.names.push({ name: match[1], file, line: lineOf(code, match.index) });
    }
  }
  return found;
}

/** A file of `src/renderer/ipc/`'s. */
export function rendererIpc(file: string, source: string): IpcNames {
  const code = stripComments(source);
  const found: IpcNames = { strings: [...code.matchAll(DOTTED)].map((match) => match[1]), names: [] };
  for (const match of code.matchAll(/\.(?:invoke|on)(?:<[^(\n]*>)?\(\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g)) {
    found.names.push({ name: match[1], file, line: lineOf(code, match.index) });
  }
  return found;
}

/** The names one side uses that the other side holds nowhere. */
export function ipcIssues(rust: IpcNames[], renderer: IpcNames[]): Issue[] {
  const issues: Issue[] = [];
  const rustStrings = new Set(rust.flatMap((side) => side.strings));
  const rendererStrings = new Set(renderer.flatMap((side) => side.strings));
  for (const { name, file, line } of renderer.flatMap((side) => side.names)) {
    if (!rustStrings.has(name)) {
      issues.push({ file, line, message: `IPC message "${name}" has no matching string in src/main/` });
    }
  }
  for (const { name, file, line } of rust.flatMap((side) => side.names)) {
    if (!rendererStrings.has(name)) {
      issues.push({ file, line, message: `IPC message "${name}" has no matching string in src/renderer/ipc/` });
    }
  }
  return issues;
}

// Beside the files that carry a page's calls, `ipc/` has these of its own
// (src/main/ipc/README.md).
const IPC_OWN_FILES = new Set(["contract", "mod", "page", "told"]);

/** Whether a file of `src/main/ipc/` declares its calls, so its pages' side is generated (`codegen:ipc`). */
export const declaresIpc = (source: string) => /^contract! \{$/m.test(source);

/** The files of `src/main/ipc/` with neither a `contract!`, as the `declared` have, nor a pair in `src/renderer/ipc/`. */
export function pairingIssues(rustFiles: string[], rendererFiles: string[], declared = new Set<string>()): Issue[] {
  const issues: Issue[] = [];
  const pairs = new Set(
    rendererFiles
      .filter((file) => file.startsWith("src/renderer/ipc/"))
      .map((file) => file.slice("src/renderer/ipc/".length))
  );
  for (const file of rustFiles) {
    if (!file.startsWith("src/main/ipc/")) continue;
    const name = file.slice("src/main/ipc/".length).replace(/\.rs$/, "");
    if (IPC_OWN_FILES.has(name) || declared.has(file)) continue;
    const pair = `${name.replaceAll("_", "-")}.ts`;
    if (name.includes("/") || !pairs.has(pair)) {
      issues.push({ file, message: `pairs with no src/renderer/ipc/${pair}; src/main/ipc/ holds only a page's calls` });
    }
  }
  return issues;
}
