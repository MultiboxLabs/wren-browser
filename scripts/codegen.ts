// Writes the modules Wren is built from that are generated rather than
// written: `bun run codegen` for all of them, or `bun run codegen:<name>` for
// one. scripts/generate/index.ts lists them.
import { generate, generators } from "./generate";

const asked = process.argv.slice(2);
const unknown = asked.filter((name) => !generators.some((generator) => generator.name === name));
if (unknown.length) {
  const names = generators.map((generator) => generator.name).join(", ");
  console.error(`codegen: there is no ${unknown.join(" or ")}. It writes ${names}.`);
  process.exit(1);
}

try {
  await generate(asked.length ? asked : undefined);
} catch (error) {
  console.error((error as Error).message);
  process.exit(1);
}
