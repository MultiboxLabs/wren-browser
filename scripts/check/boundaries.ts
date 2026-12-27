// Runs the boundary rules (scripts/check/boundary-rules.ts) over the tree, and
// fails `bun run check` on the first rule broken.
import { readdirSync, readFileSync } from "fs";
import { join, relative } from "path";
import { fileURLToPath } from "url";

import {
  declaresIpc,
  type Issue,
  ipcIssues,
  pairingIssues,
  platformCrates,
  rendererIpc,
  rendererIssues,
  rustIpc,
  rustIssues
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

const declared = new Set<string>();
const rustSides = rustFiles.map((file) => {
  const source = read(file);
  issues.push(...rustIssues(file, source, crates));
  if (declaresIpc(source)) declared.add(file);
  return rustIpc(file, source);
});
const rendererSides = rendererFiles.flatMap((file) => {
  const source = read(file);
  issues.push(...rendererIssues(file, source));
  return file.startsWith("src/renderer/ipc/") ? [rendererIpc(file, source)] : [];
});
issues.push(...ipcIssues(rustSides, rendererSides), ...pairingIssues(rustFiles, rendererFiles, declared));

if (issues.length) {
  console.error(`boundaries: found ${issues.length} violation(s):`);
  for (const { file, line, message } of issues) console.error(`  ${file}${line ? `:${line}` : ""}: ${message}`);
  process.exit(1);
}
const messages = new Set(rendererSides.flatMap((side) => side.strings));
console.log(
  `boundaries: checked ${rustFiles.length} Rust files, ${rendererFiles.length} renderer files, and ${messages.size} IPC messages.`
);
