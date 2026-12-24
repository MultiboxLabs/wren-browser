// Starts the bundled app, finds its processes and stops it, on each platform.
import { $ } from "bun";
import { resolve } from "node:path";
import { oneAtATime } from "../shared/one-at-a-time";
import { app, appBinary, executable, isMac } from "../shared/platform";

export type LaunchOptions = {
  bundle?: string;
  env?: Record<string, string>;
  /** Open a new instance even if another is already running (macOS `open -n`). */
  newInstance?: boolean;
  /** Open behind the user's windows without taking focus (macOS `open -g`). */
  background?: boolean;
  /** Arguments for the app itself. */
  args?: string[];
  /** Attach the app's stdout and stderr to the current terminal. */
  attachTerminal?: boolean;
};

// Each launch waits until the last one's process is known, or could take it
// for its own.
const launchInTurn = oneAtATime();

/**
 * Starts the bundled app and returns its exit promise plus a `stop()` helper.
 *
 * On macOS, launches with `open -W` (as Finder does) so macOS counts it as
 * user-launched and gives it focus unless `background` is set. On Windows,
 * spawns the executable directly.
 */
export async function launchApp({
  bundle = resolve(app),
  env = {},
  newInstance = false,
  background = false,
  args = [],
  attachTerminal = false
}: LaunchOptions = {}) {
  if (isMac) {
    const cmd = ["open", "-W", ...(newInstance ? ["-n"] : []), ...(background ? ["-g"] : []), bundle];
    for (const [key, value] of Object.entries(env)) cmd.push("--env", `${key}=${value}`);
    if (attachTerminal) {
      const terminal = await new Response(Bun.spawn(["tty"], { stdin: "inherit", stdout: "pipe" }).stdout).text();
      const output = terminal.trim().startsWith("/dev/") ? terminal.trim() : "/dev/null";
      cmd.push("--stdout", output, "--stderr", output);
    }
    if (args.length > 0) cmd.push("--args", ...args);
    return launchInTurn(async () => {
      // `open` doesn't say which process it starts, so it is the one that comes.
      const before = new Set(await appPids(bundle));
      const proc = Bun.spawn(cmd, attachTerminal ? { stdout: "inherit", stderr: "inherit" } : undefined);
      for (;;) {
        const pid = (await appPids(bundle)).find((pid) => !before.has(pid));
        if (pid !== undefined) return { exited: proc.exited, pid, stop: () => stopApp(bundle, pid) };
        if (proc.exitCode !== null) throw new Error(`${bundle} did not start.`);
        await Bun.sleep(20);
      }
    });
  }

  const proc = Bun.spawn([appBinary(bundle), ...args], {
    env: { ...process.env, ...env },
    ...(attachTerminal ? { stdout: "inherit", stderr: "inherit" } : {})
  });
  return {
    exited: proc.exited,
    pid: proc.pid,
    stop: () => stopApp(bundle, proc.pid)
  };
}

/** The processes of the app at `bundle`, whoever started them (macOS only). */
export async function appPids(bundle = resolve(app)): Promise<number[]> {
  const found = await $`pgrep -f ${`^${appBinary(bundle)}`}`.nothrow().quiet().text();
  return found.split("\n").filter(Boolean).map(Number);
}

/**
 * Stops a running bundled app: process `pid`, or without one, every process
 * of the app at `bundle` (`-INT` on macOS, `taskkill /T /F` on Windows).
 */
export async function stopApp(bundle = resolve(app), pid?: number) {
  if (isMac) {
    if (pid !== undefined) await $`kill -INT ${String(pid)}`.nothrow().quiet();
    else await $`pkill -INT -f ${appBinary(bundle)}`.nothrow().quiet();
    return;
  }
  if (pid !== undefined) {
    await $`taskkill /T /F /PID ${String(pid)}`.nothrow().quiet();
    return;
  }
  await $`taskkill /T /F /IM ${executable}`.nothrow().quiet();
}
