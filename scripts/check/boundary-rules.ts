// The boundaries TypeScript and Cargo don't enforce on their own, as
// functions of a file's path and text. scripts/check/boundaries.ts runs them
// over the tree, and scripts/check/boundary-rules.test.ts shows each one
// failing:
//
// - the crates Cargo.toml gives one platform alone stay in that platform's
//   folder of `src/main/platform/`;
// - `src/main/db/`, `pages/` and `platform/` reach no part and no other layer,
//   `menus/` never reaches `ipc/`, `db/` never uses `wren` or `app::strings`,
//   and `rusqlite` stays in `db/` and `features/import/`;
// - no layer calls the core: layers use only its `State`, `strings`,
//   `channel` and `main_thread`, and only `app/mod.rs` defines `impl State`;
// - `ipc/` (except `ipc/analytics.rs`) and `menus/` never call `analytics::record`;
// - code for one platform lives in `src/main/platform/`'s folders: no
//   platform `cfg` elsewhere but the crate's entry points;
// - `radix-ui` stays in `src/renderer/components/ui/`, and so does every
//   control written by hand, but for those `STANDS_ALONE` lists;
// - `pages/`, `features/` and `components/` take text sizes, corners and
//   durations from the theme (`src/renderer/index.css`), not one-off numbers;
// - `src/renderer/` imports across folders with `@/`, never `../`;
// - its folders import one way: `pages/`, `features/`, `components/`,
//   `stores/`, `hooks/`, then `ipc/` and `utils/`, and no page imports another;
// - a web view's calls and messages, and Wren Components', are registered and
//   sent in `src/main/ipc/contract.rs` alone, and `src/renderer/ipc/` alone
//   touches `wren.invoke` and `wren.on`;
// - every file in `src/main/ipc/` but the layer's own declares its calls and
//   messages in a `contract!`, handles each call and sends each message;
// - `State` keeps nothing of `src/main/ipc/`'s;
// - single-owner stateful primitives stay inside their owning funnel
//   (`tabs/closes.rs` for tab closes, `tabs/roles.rs` for tab pinning,
//   `settings/mod.rs` for persisted settings writes, `quit_warning.rs` for
//   Warn Before Quitting, `windows/` for `Browser::close_all`,
//   `pins/open.rs` for pin shape mutations, `features/profiles/` for profile
//   creation and DB registration).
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
      const [, name] = match;
      used.push({ name, index: match.index });
    }
    for (const { name, index } of used) {
      if (!CORE_USES.has(name)) {
        at(index, `a layer uses only State, strings, channel and main_thread of crate::app, not ${name}`);
      } else if (top === "db" && name === "strings") {
        at(index, "src/main/db/ must not depend on app::strings");
      }
    }
  }

  // `db/` knows nothing of Wren Runtime, and only `db/` (plus `import/` for
  // source browser snapshots) opens SQLite directly.
  if (top === "db") {
    for (const match of code.matchAll(crateUse(["wren"]))) {
      at(match.index, "src/main/db/ must not depend on wren runtime types");
    }
  }
  if (top !== "db" && !file.startsWith("src/main/features/import/")) {
    for (const match of code.matchAll(crateUse(["rusqlite"]))) {
      at(match.index, "use rusqlite only in src/main/db/ or src/main/features/import/");
    }
  }

  // Only `app/mod.rs` defines methods on `State`.
  if (file !== "src/main/app/mod.rs") {
    for (const match of code.matchAll(/(?<![A-Za-z0-9_])impl\s+State\b/g)) {
      at(match.index, "define methods on State only in src/main/app/mod.rs; feature actions are module functions");
    }
  }

  // Translation layers never record analytics (except `ipc/analytics.rs`).
  if ((top === "ipc" && file !== "src/main/ipc/analytics.rs") || top === "menus") {
    for (const match of code.matchAll(/\banalytics::record\s*\(/g)) {
      at(match.index, "record analytics in the owning feature action, not in a translation layer");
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

  // Single-owner stateful primitives stay inside their owning funnel.
  if (file !== "src/main/features/tabs/closes.rs") {
    const rawTabClose =
      /\bBrowserTab::(?:close_all|close_without_asking|close)\b|\.close_without_asking\s*\(|\btab\.close\s*\(/g;
    for (const match of code.matchAll(rawTabClose)) {
      at(match.index, "close tabs through src/main/features/tabs/closes.rs::try_close, not raw tab close calls");
    }
  }
  if (file !== "src/main/features/tabs/roles.rs") {
    for (const match of code.matchAll(/(?:\.set_pinned\s*\(|\bBrowserTab::set_pinned\b)/g)) {
      at(match.index, "pin tabs through src/main/features/tabs/roles.rs, not raw set_pinned calls");
    }
  }
  if (file !== "src/main/features/settings/mod.rs" && file !== "src/main/db/settings.rs") {
    for (const match of code.matchAll(/\.update_settings\s*\(/g)) {
      at(match.index, "write persisted settings through src/main/features/settings/mod.rs::update");
    }
  }
  if (file !== "src/main/features/quit_warning.rs") {
    for (const match of code.matchAll(/\.set_quit_warning\s*\(/g)) {
      at(match.index, "change Warn Before Quitting through src/main/features/quit_warning.rs");
    }
  }
  if (!file.startsWith("src/main/features/windows/")) {
    for (const match of code.matchAll(/\bBrowser::close_all\b/g)) {
      at(match.index, "close Browsers through src/main/features/windows/, not Browser::close_all directly");
    }
  }
  if (file !== "src/main/features/pins/open.rs" && top !== "db") {
    for (const match of code.matchAll(/\.(?:split_to_tab|tab_to_split|set_pin_split)\s*\(/g)) {
      at(match.index, "change pin shape through src/main/features/pins/open.rs so all Browser claims stay in sync");
    }
  }
  if (!file.startsWith("src/main/features/profiles/") && top !== "db") {
    for (const match of code.matchAll(/\.(?:create_profile|add_profile|forget_profile)\s*\(/g)) {
      at(match.index, "create or sync profiles through src/main/features/profiles/");
    }
  }
  return issues;
}

// Beside the files that carry a page's calls, `ipc/` has these of its own
// (src/main/ipc/README.md).
const IPC_OWN_FILES = new Set(["contract", "mod", "page", "told"].map((name) => `src/main/ipc/${name}.rs`));

/** A call or a message a file declares: the type its handler or sender names it by. */
type Declared = { kind: "call" | "event"; marker: string; index: number };

/** What a file's `contract!` declares, or null if it has none. */
export function declaredIn(source: string): Declared[] | null {
  const code = codeOnly(source);
  const block = /^contract! \{$[^]*?^\}$/m.exec(code);
  if (!block) return null;
  return [...block[0].matchAll(/^\s*(call|event)\s+(\w+)\s*=/gm)].map((match) => ({
    kind: match[1] as Declared["kind"],
    marker: match[2],
    index: block.index + match[0].length - match[0].trimStart().length + match.index
  }));
}

/** What a file of `src/main/` breaks of how pages are talked to. */
export function ipcIssues(file: string, source: string): Issue[] {
  const issues: Issue[] = [];
  const code = codeOnly(source);
  const at = (index: number, message: string) => issues.push({ file, line: lineOf(code, index), message });
  if (file === "src/main/app/mod.rs") {
    for (const match of code.matchAll(/\bipc::/g)) at(match.index, "State keeps nothing of src/main/ipc/");
  }
  if (file !== "src/main/ipc/contract.rs") {
    const direct =
      /\bweb_view\s*(?:\(\)\s*)?\.\s*(?:handle|handle_call|send|send_json)\(|\bbridge::(?:handle_call|send)\(/g;
    for (const match of code.matchAll(direct)) {
      at(match.index, "declare it in a contract!, and register or send it through src/main/ipc/contract.rs");
    }
  }
  if (!file.startsWith("src/main/ipc/") || IPC_OWN_FILES.has(file)) return issues;
  const declared = declaredIn(source);
  if (!declared) {
    issues.push({ file, message: "has no contract!; src/main/ipc/ holds only a page's calls and messages" });
    return issues;
  }
  for (const { kind, marker, index } of declared) {
    // A handler's closure takes the call by its type, and a sender names the message's.
    const used = kind === "call" ? new RegExp(`:\\s*${marker}\\s*[|,]`) : new RegExp(`::<${marker}>\\(`);
    if (!used.test(code))
      at(index, kind === "call" ? `call ${marker} has no handler` : `event ${marker} is never sent`);
  }
  return issues;
}

// The renderer's folders, each of which may import from its own and any after
// it. `perf/` and `e2e/` are outside the order: pages mount them, and the
// stores are timed by perf/measure.ts.
const RENDERER_LAYERS = [["pages"], ["features"], ["components"], ["stores"], ["hooks"], ["ipc", "utils"]];
const layerOf = (folder: string) => RENDERER_LAYERS.findIndex((layer) => layer.includes(folder));

/** What importing `from`, a path in `src/renderer/`, from its file `file` breaks, if anything. */
function importIssue(file: string, from: string): string | undefined {
  const [folder, page] = file.split("/").slice(2);
  const [importedFolder, importedPage] = from.split("/");
  const [layer, imported] = [layerOf(folder), layerOf(importedFolder)];
  if (layer < 0 || imported < 0) return undefined;
  if (imported < layer) return `${folder}/ never imports ${importedFolder}/, which may import it`;
  if (folder === "pages" && importedFolder === "pages" && page !== importedPage)
    return "a page never imports another page";
  return undefined;
}

/**
 * The files of `src/renderer/` that write a control by hand, and why the
 * shared ones in `components/ui/` can't be it.
 */
export const STANDS_ALONE: Record<string, string> = {
  "features/address/field.tsx": "holds buttons",
  "features/address/page-bar.tsx": "holds the host, which moves the window too",
  "features/icon-picker/icon-picker.tsx": "a grid of so many cells that each stays bare",
  "features/library/spaces.tsx": "a card that holds buttons",
  "features/media/position.tsx": "a song's position, drawn as a hairline",
  "features/mini-wren/toolbar.tsx": "holds buttons",
  "features/omnibox/omnibox.tsx": "completes as it is typed in",
  "features/sidebar/rows/item-row.tsx": "half of a row",
  "features/sidebar/rows/rows.tsx": "a row that holds buttons, and a name edited in place",
  "features/tab-view/find-bar.tsx": "a field in the palette's colours, which the app fills",
  "features/theme-picker/color-pad.tsx": "a knob moved on a plane",
  "features/theme-picker/intensity-slider.tsx": "a slider drawn as a wave",
  "features/theme-picker/noise-dial.tsx": "a dial",
  "features/theme-picker/preset-row.tsx": "swatches",
  "features/window/window-controls.tsx": "Windows' caption buttons",
  "pages/settings/controls.tsx": "the platform's pop-up buttons and previews",
  "pages/settings/group.tsx": "the platform's rows",
  "pages/settings/panes/shortcuts/shortcut-field.tsx": "records keys",
  "pages/settings/panes/shortcuts/shortcut-search.tsx": "records keys",
  "pages/settings/sidebar.tsx": "the platform's sidebar"
};

// A control by hand: its element, Motion's, or another given its role.
const CONTROL =
  /<(?:motion\.)?(?:button|input|select|textarea)\b|\brole="(?:button|radio|tab|switch|checkbox|slider)"/g;

// A size, a corner or a duration that is no name of the theme's: a number,
// or a step of Tailwind's own scale.
const ONE_OFF =
  /(?<![\w-])(?:text-(?:\[[\d.]+(?:px|r?em)\]|xs|sm|base|lg|\d?xl)|rounded(?:-(?:[trblse]|[tb][lr]|[se][se]))?-(?:\[[\d.]+(?:px|r?em)\]|xs|sm|md|lg|\d?xl)|duration-(?:\d+|\[[\d.]+m?s\]))(?![\w-])/g;

/** What a file of `src/renderer/` breaks of its look: the shared controls and the theme's names. */
function lookIssues(file: string, code: string, at: (index: number, message: string) => void) {
  const path = file.replace("src/renderer/", "");
  // The game is drawn in a look of its own, and a test draws nothing.
  if (!/^(?:pages|features|components)\//.test(path) || path.startsWith("pages/game/") || /\.test\.tsx?$/.test(path))
    return;
  for (const match of code.matchAll(ONE_OFF)) {
    at(match.index, `take \`${match[0]}\` from the theme's names in src/renderer/index.css`);
  }
  if (path.startsWith("components/ui/")) return;
  const controls = [...code.matchAll(CONTROL)];
  if (path in STANDS_ALONE) {
    if (!controls.length) at(0, "writes no control by hand now, so take it off STANDS_ALONE in boundary-rules.ts");
    return;
  }
  for (const match of controls) {
    at(match.index, `use a control of src/renderer/components/ui/ in place of \`${match[0].replace("<", "")}\``);
  }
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
  for (const match of code.matchAll(/(?:\bfrom\s+|\bimport\s*\(\s*|\bimport\s+)["']@\/([^"']+)["']/g)) {
    const issue = importIssue(file, match[1]);
    if (issue) at(match.index, issue);
  }
  lookIssues(file, code, at);
  if (!file.startsWith("src/renderer/ipc/")) {
    for (const match of code.matchAll(/\bwren\s*\.\s*(?:invoke|on)\b/g)) {
      at(match.index, "call the app through src/renderer/ipc/, not wren itself");
    }
  }
  return issues;
}
