// Runs Rust unit tests (`cargo test`) after generating `src/main/app/strings.rs`.
// On Windows, prepends `.wren/runtime/runtime` to `PATH` so test binaries find
// Wren Runtime's DLLs (Cargo's `[env]` replaces `PATH` instead of appending).
import { delimiter, resolve } from "node:path";
import { generateStrings } from "./generate/strings";
import { isWindows } from "./shared/platform";

try {
  generateStrings({ unread: "warn" });
} catch (error) {
  console.error((error as Error).message);
  process.exit(1);
}

const env: Record<string, string | undefined> = { ...process.env };
if (isWindows) {
  const runtimeDir = resolve(".wren", "runtime", "runtime");
  const pathKey = Object.keys(env).find((key) => key.toLowerCase() === "path") ?? "PATH";
  const currentPath = env[pathKey];
  env[pathKey] = currentPath ? `${runtimeDir}${delimiter}${currentPath}` : runtimeDir;
}

const proc = Bun.spawn(["cargo", "test", ...process.argv.slice(2)], {
  env,
  stdin: "inherit",
  stdout: "inherit",
  stderr: "inherit"
});

process.exit(await proc.exited);
