// Platform-specific paths, build artifacts, and app launch helpers shared by
// scripts/ so macOS and Windows workflows stay in sync.
import { $ } from "bun";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { withProvisioningProfile } from "./provisioning";
import { sparkle } from "./sparkle";

export const isMac = process.platform === "darwin";
export const isWindows = process.platform === "win32";

/** What `wren bundle` produces: `Wren.app` on macOS, the `Wren` folder on Windows. */
export const app = isWindows ? "Wren" : "Wren.app";
/** The executable file name inside the bundle. */
export const executable = isWindows ? "Wren.exe" : "Wren";

/** Relative path to Chromium's resources.pak inside `.wren/runtime/`. */
export const runtimeResourcesPak = isWindows
  ? join("runtime", "resources.pak")
  : join("Wren Framework.framework", "Versions", "Current", "Resources", "resources.pak");

/** The Rust target triple for this host (used by `cargo metadata --filter-platform`). */
export function hostTargetTriple(): string {
  if (isMac) {
    if (process.arch === "arm64") return "aarch64-apple-darwin";
    if (process.arch === "x64") return "x86_64-apple-darwin";
  }
  if (isWindows && process.arch === "x64") return "x86_64-pc-windows-msvc";
  throw new Error(`Unsupported host platform: ${process.platform} ${process.arch}`);
}

/** Path to the runnable binary inside a bundle at `bundle` (defaults to `app`). */
export function appBinary(bundle = app): string {
  return isWindows ? join(bundle, executable) : join(bundle, "Contents", "MacOS", executable);
}

/** The bundle's icon as a `.ico`, which a Windows build leaves beside it for the installer. */
export function bundleIcon(bundle = app): string {
  return `${resolve(bundle)}.ico`;
}

/** A file inside the bundle whose stat changes whenever the bundle is rebuilt or replaced. */
export function bundleSentinel(bundle = app): string {
  return isWindows ? appBinary(bundle) : join(bundle, "Contents", "Info.plist");
}

/** The compiled binary or DLL Cargo writes into `target/<profile>/`. */
export function cargoArtifact(profile: string): string {
  return join("target", profile, isWindows ? "wren_browser.dll" : "wren-browser");
}

/** Extra target flags for `cargo build` (Windows bundles only the `cdylib`, avoiding a `.pdb` collision with the macOS bin). */
export const cargoBuildTarget = isWindows ? ["--lib"] : [];

export type ManifestIcon = string | { mac?: string; windows?: string };

/** Resolves a manifest's `icon` field for the active platform, if present. */
export function manifestIcon(icon: ManifestIcon | undefined): string | undefined {
  if (typeof icon === "string") return icon;
  return isWindows ? icon?.windows : icon?.mac;
}

/**
 * The command that signs Windows builds, `WREN_WINDOWS_SIGN_COMMAND`, in
 * `wren bundle --sign-command`'s form: run by cmd.exe, with `{files}` for
 * every file to sign, quoted, or `{file}` to run it once for each. The
 * command names its own timestamp server. Unset, nothing is signed, which is
 * how releases go out until Wren has more users. build.ts signs the app's
 * files with it, and velopack.ts the installer's.
 */
export function windowsSignCommand(): string | undefined {
  return process.env.WREN_WINDOWS_SIGN_COMMAND || undefined;
}

/**
 * Unzips `zip` into the folder `into`: with `unzip` on macOS, and on Windows
 * with its own tar, which reads zips. Git's GNU tar, often first on PATH
 * there, doesn't.
 */
export async function extractZip(zip: string, into: string) {
  if (isWindows) await $`${join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe")} -xf ${zip} -C ${into}`;
  else await $`unzip -q ${zip} -d ${into}`;
}

/** Arguments to `wren bundle` for the active platform. */
export function bundleArgs({
  artifact,
  manifest,
  output = app,
  signing = [],
  iconOut,
  incremental = false
}: {
  artifact: string;
  manifest: string;
  output?: string;
  signing?: string[];
  /** Where to also write the app's icon as a `.ico` (Windows only). */
  iconOut?: string;
  incremental?: boolean;
}): string[] {
  const flag = isWindows ? "--dll" : "--executable";
  return [
    "bundle",
    flag,
    artifact,
    "--manifest",
    manifest,
    "--output",
    output,
    ...signing,
    ...(iconOut && isWindows ? ["--icon-out", iconOut] : []),
    ...(incremental && isMac ? ["--incremental"] : [])
  ];
}

/** Prepares platform-specific external dependencies before bundling (Sparkle on macOS). */
export async function preparePlatformDeps() {
  if (isMac) await sparkle();
}

/**
 * Resolves the manifest passed to `wren bundle`, applying a custom macOS
 * provisioning profile when provided. On Windows, passes `manifest` through.
 */
export async function withSigningManifest(
  manifest: string,
  provisioningProfile: string | undefined,
  bundle: (manifest: string) => Promise<unknown>
) {
  if (isMac) return withProvisioningProfile(manifest, provisioningProfile, bundle);
  return bundle(manifest);
}

/** The isolated data folder for perf and E2E runs (`Perf::DATA_FOLDER` in `src/main/perf.rs`). */
export function perfDataFolder(): string {
  if (isWindows) {
    return join(process.env.LOCALAPPDATA ?? join(homedir(), "AppData", "Local"), "Wren Perf");
  }
  return join(process.env.HOME ?? homedir(), "Library", "Application Support", "Wren Perf");
}

export type LaunchOptions = {
  bundle?: string;
  env?: Record<string, string>;
  /** Open a new instance even if another is already running (macOS `open -n`). */
  newInstance?: boolean;
  /** Open behind the user's windows without taking focus (macOS `open -g`). */
  background?: boolean;
  /** Attach the app's stdout and stderr to the current terminal. */
  attachTerminal?: boolean;
};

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
    const proc = Bun.spawn(cmd, attachTerminal ? { stdout: "inherit", stderr: "inherit" } : undefined);
    return {
      exited: proc.exited,
      stop: () => stopApp(bundle)
    };
  }

  const proc = Bun.spawn([appBinary(bundle)], {
    env: { ...process.env, ...env },
    ...(attachTerminal ? { stdout: "inherit", stderr: "inherit" } : {})
  });
  return {
    exited: proc.exited,
    stop: () => stopApp(bundle, proc.pid)
  };
}

/** Stops a running bundled app (`pkill -INT` on macOS, `taskkill /T /F` on Windows). */
export async function stopApp(bundle = resolve(app), pid?: number) {
  if (isMac) {
    await $`pkill -INT -f ${appBinary(bundle)}`.nothrow().quiet();
    return;
  }
  if (pid !== undefined) {
    await $`taskkill /T /F /PID ${String(pid)}`.nothrow().quiet();
    return;
  }
  await $`taskkill /T /F /IM ${executable}`.nothrow().quiet();
}
