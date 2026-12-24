// What differs between macOS and Windows for the scripts: which one this is,
// and where each keeps the parts of a bundle and of Wren Runtime.
import { join, resolve } from "node:path";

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
