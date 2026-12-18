// Checks the architectural and IPC boundaries that TypeScript and Cargo don't
// enforce on their own:
//
// - `objc2` stays in `src/main/platform/macos/`;
// - `src/main/db/`, `pages/` and `platform/` import no part and no other layer,
//   and `menus/` never imports `ipc/`;
// - `radix-ui` stays in `src/renderer/components/ui/`;
// - `src/renderer/` imports across folders with `@/`, never `../`;
// - every IPC call/event lives in `src/main/ipc/` (no direct `web_view.send`
//   or `bridge::send` outside `src/main/ipc/`), and message names match
//   between `src/main/ipc/` and `src/renderer/ipc/`.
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
  new Set(["src/renderer/strings.ts", "src/renderer/utils/cn-tables.ts", "src/renderer/ipc/types.generated.ts"])
);

// 1. Rust boundaries: objc2 isolation, layer call direction, and IPC containment.
const isolatedLayers = new Set(["db", "pages", "platform"]);
const rustIpcStrings = new Set<string>();
const rustIpcNames: { name: string; file: string; line: number }[] = [];

for (const file of rustFiles) {
  const code = stripComments(readFileSync(join(root, file), "utf8"));

  if (!file.startsWith("src/main/platform/macos/")) {
    for (const match of code.matchAll(/\bobjc2\b/g)) {
      issues.push(`${file}:${lineOf(code, match.index)}: objc2 is allowed only in src/main/platform/macos/`);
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

  if (file.startsWith("src/main/ipc/")) {
    for (const match of code.matchAll(/"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g)) {
      rustIpcStrings.add(match[1]);
    }
    const patterns = [
      /\.(?:handle|handle_call|send|on)\(\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g,
      /(?:bridge::send|broadcast_with_settings_window|send_counted|send)\(\s*[^,\n]+,\s*"([a-zA-Z0-9_-]+\.[a-zA-Z0-9_.-]+)"/g
    ];
    for (const pattern of patterns) {
      for (const match of code.matchAll(pattern)) {
        rustIpcNames.push({ name: match[1], file, line: lineOf(code, match.index) });
      }
    }
  } else if (file !== "src/main/extensions/bridge.rs") {
    const directIpc = /\b(?:web_view\.(?:handle|handle_call|send)|bridge::(?:handle_call|send))\s*\(/g;
    for (const match of code.matchAll(directIpc)) {
      issues.push(`${file}:${lineOf(code, match.index)}: route IPC calls and events through src/main/ipc/`);
    }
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
  if (!rustIpcStrings.has(name)) {
    issues.push(`${file}:${line}: IPC message "${name}" has no matching string in src/main/ipc/`);
  }
}
for (const { name, file, line } of rustIpcNames) {
  if (!tsIpcStrings.has(name)) {
    issues.push(`${file}:${line}: IPC message "${name}" has no matching string in src/renderer/ipc/`);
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
