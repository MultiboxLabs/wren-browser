// Writes the modules Wren is built from that are generated rather than
// written: `bun run codegen` for all of them, or `bun run codegen:<name>` for
// one. scripts/generate/index.ts lists them. With --check, it writes none of
// those named and fails if one is out of date.
import { check, generate, generators } from "./generate";

const args = process.argv.slice(2);
const names = generators.map((generator) => generator.name);
const asked = args.filter((arg) => arg !== "--check");
const unknown = asked.filter((name) => !names.includes(name));
if (unknown.length) {
  console.error(`codegen: there is no ${unknown.join(" or ")}. It writes ${names.join(", ")}.`);
  process.exit(1);
}

try {
  await (args.includes("--check") ? check : generate)(asked.length ? asked : names);
} catch (error) {
  console.error((error as Error).message);
  process.exit(1);
}
