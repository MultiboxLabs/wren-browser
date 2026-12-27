// Fails `bun run check` on a string of the catalog (src/strings/en/) that
// nothing reads. It looks for each by its whole path from `strings`, as each
// side writes it, so a path taken apart or built at runtime isn't seen.
import { readdirSync, readFileSync } from "fs";
import { join } from "path";
import { fileURLToPath } from "url";
import { catalog, rustOut, rustPath, tsOut } from "../generate/strings";

const sources = fileURLToPath(new URL("../../src", import.meta.url));

/** The paths the sources read after `strings`, as each side writes them. */
function readPaths(): { ts: Set<string>; rust: Set<string> } {
  const ts = new Set<string>();
  const rust = new Set<string>();
  const generated = new Set([tsOut, rustOut]);
  for (const entry of readdirSync(sources, { withFileTypes: true, recursive: true })) {
    const path = join(entry.parentPath, entry.name);
    if (!entry.isFile() || !/\.(tsx?|rs)$/.test(entry.name) || generated.has(path)) continue;
    const source = readFileSync(path, "utf8");
    for (const [, rest] of source.matchAll(/\bstrings((?:\.[A-Za-z_]\w*)+)/g)) ts.add(rest!.slice(1));
    for (const [, rest] of source.matchAll(/\bstrings((?:::[A-Za-z_]\w*)+)/g)) rust.add(rest!.slice(2));
  }
  return { ts, rust };
}

const read = readPaths();
const all = catalog();
const unread = all
  .map((leaf) => ({ path: leaf.path.join("."), rust: rustPath(leaf) }))
  .filter(({ path, rust }) => !read.ts.has(path) && !read.rust.has(rust));
if (unread.length) {
  console.error(
    "Nothing reads these strings. Read each as `strings.file.group.key`, or take it out of the catalog:\n" +
      unread.map(({ path }) => path).join("\n")
  );
  process.exit(1);
}
console.log(`strings: ${all.length} strings, each read.`);
