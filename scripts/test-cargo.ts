// Runs Rust unit tests (`cargo test`) after generating `src/main/app/strings.rs`.
import { generate } from "./generate";
import { cargoTest } from "./shared/cargo-test";

try {
  await generate(["strings"]);
} catch (error) {
  console.error((error as Error).message);
  process.exit(1);
}

process.exit((await cargoTest(process.argv.slice(2))).code);
