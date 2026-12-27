// Starts `cargo test`. On Windows, prepends `.wren/runtime/runtime` to `PATH`
// so test binaries find Wren Runtime's DLLs (Cargo's `[env]` replaces `PATH`
// instead of appending).
import { delimiter, resolve } from "node:path";
import { isWindows } from "./platform.ts";

/** Runs `cargo test` with `args`, and `env` beside this process's own. Answers its exit code, and what it printed if `quiet`. */
export async function cargoTest(
  args: string[],
  { env = {}, quiet = false }: { env?: Record<string, string>; quiet?: boolean } = {}
) {
  const all: Record<string, string | undefined> = { ...process.env, ...env };
  if (isWindows) {
    const runtimeDir = resolve(".wren", "runtime", "runtime");
    const pathKey = Object.keys(all).find((key) => key.toLowerCase() === "path") ?? "PATH";
    const currentPath = all[pathKey];
    all[pathKey] = currentPath ? `${runtimeDir}${delimiter}${currentPath}` : runtimeDir;
  }
  const out = quiet ? "pipe" : "inherit";
  const proc = Bun.spawn(["cargo", "test", ...args], { env: all, stdin: "inherit", stdout: out, stderr: out });
  const [stdout, stderr] = await Promise.all(
    [proc.stdout, proc.stderr].map((stream) => (stream ? new Response(stream).text() : ""))
  );
  return { code: await proc.exited, output: stderr + stdout };
}
