// Checks that React Compiler compiles every component and hook of the
// renderer's features, controls, stores and hooks. A function the compiler
// can't follow, such as one that writes a ref while it renders, is left as
// written, unmemoised, and the build says nothing of it: the sidebar then
// renders more than it needs to, unnoticed until the perf run. This runs the
// compiler as the build does (`oxc-transform-react`, which
// @vitejs/plugin-react runs), with its diagnostics on, and fails on each one,
// naming the file and line. Each is a function it skips, even advice: one
// with `??=` in it is skipped with only the advice that the operator isn't
// supported yet.
import { readdirSync, readFileSync } from "fs";
import { join, relative } from "path";
import { fileURLToPath } from "url";
import { transformSync } from "oxc-transform-react";

const root = fileURLToPath(new URL("../..", import.meta.url));
const folders = ["features", "components", "stores", "hooks"].map((folder) => `src/renderer/${folder}`);

// The files that have a function it can't compile yet. The list only gets
// shorter: a file that compiles comes off it, and none goes on.
const SKIPPED = new Set(
  [
    "canvas/canvas.ts",
    "omnibox/field.ts",
    "peek/closing.ts",
    "peek/peek.tsx",
    "strip/drag.ts",
    "tab-switcher/recent.ts",
    "theme-picker/color-pad.tsx",
    "theme-picker/noise-dial.tsx",
    "theme-picker/theme-picker.tsx"
  ].map((file) => `src/renderer/features/${file}`)
);

const files = folders.flatMap((folder) =>
  readdirSync(join(root, folder), { recursive: true, encoding: "utf8" })
    .filter((name) => /\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name))
    .map((name) => join(root, folder, name))
);

let found = 0;
const listedOnly = new Set(SKIPPED);
for (const file of files) {
  const code = readFileSync(file, "utf8");
  const result = transformSync(file, code, {
    jsx: { runtime: "automatic" },
    reactCompiler: { reportDiagnostics: true }
  });
  const name = relative(root, file).replaceAll("\\", "/");
  if (SKIPPED.has(name)) {
    if (result.errors.length > 0) listedOnly.delete(name);
    continue;
  }
  for (const diagnostic of result.errors) {
    found++;
    const start = diagnostic.labels[0]?.start;
    const line = start === undefined ? "" : `:${code.slice(0, start).split("\n").length}`;
    console.error(`${name}${line}: ${diagnostic.message}`);
  }
}
if (found) {
  console.error(`\nReact Compiler skips what these ${found} diagnostics are in. Write each so it compiles.`);
  process.exit(1);
}
for (const name of listedOnly) console.error(`${name}: compiles, or has gone. Take it off SKIPPED in this file.`);
if (listedOnly.size) process.exit(1);
console.log(
  `compiler: React Compiler compiles ${files.length - SKIPPED.size} of the renderer's ${files.length} files.`
);
