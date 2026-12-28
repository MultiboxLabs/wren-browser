// Runs the boundary rules (scripts/check/boundary-rules.ts) over the tree, and
// fails `bun run check` on the first rule broken.
import { readdirSync, readFileSync } from "fs";
import { join, relative } from "path";
import { fileURLToPath } from "url";

import {
  declaredIn,
  type Issue,
  ipcIssues,
  platformCrates,
  rendererIssues,
  rustIssues,
  STANDS_ALONE
} from "./boundary-rules";

const root = fileURLToPath(new URL("../..", import.meta.url));
const read = (file: string) => readFileSync(join(root, file), "utf8");

function walk(dir: string, ext: RegExp, exclude = new Set<string>()): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(join(root, dir), { withFileTypes: true, recursive: true })) {
    if (!entry.isFile() || !ext.test(entry.name)) continue;
    const rel = relative(root, join(entry.parentPath, entry.name)).replaceAll("\\", "/");
    if (!exclude.has(rel)) out.push(rel);
  }
  return out.sort();
}

const rustFiles = walk("src/main", /\.rs$/, new Set(["src/main/app/strings.rs"]));
const rendererFiles = walk(
  "src/renderer",
  /\.tsx?$/,
  new Set(["src/renderer/strings.ts", "src/renderer/utils/cn-tables.ts"])
);

const issues: Issue[] = [];

// The crate rule reads its crates from the manifest. With none to read it
// would check nothing and pass, so that is a failure of its own.
const crates = platformCrates(read("Cargo.toml"));
for (const [platform, names] of Object.entries(crates)) {
  if (!names.length) issues.push({ file: "Cargo.toml", message: `names no crates for ${platform} alone` });
}

let declared = 0;
for (const file of rustFiles) {
  const source = read(file);
  issues.push(...rustIssues(file, source, crates), ...ipcIssues(file, source));
  declared += declaredIn(source)?.length ?? 0;
}
for (const file of rendererFiles) issues.push(...rendererIssues(file, read(file)));
for (const path of Object.keys(STANDS_ALONE)) {
  const file = `src/renderer/${path}`;
  if (!rendererFiles.includes(file)) issues.push({ file, message: "is gone, so take it off STANDS_ALONE" });
}

if (issues.length) {
  console.error(`boundaries: found ${issues.length} violation(s):`);
  for (const { file, line, message } of issues) console.error(`  ${file}${line ? `:${line}` : ""}: ${message}`);
  process.exit(1);
}
console.log(
  `boundaries: checked ${rustFiles.length} Rust files, ${rendererFiles.length} renderer files, and ${declared} calls and messages.`
);
