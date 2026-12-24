// What `wren bundle` is given to make the app on each platform: the binary
// Cargo built, the manifest, the icon, how it is signed, and what has to be
// in place first. scripts/build.ts and scripts/run/dev-server.ts run it.
import { join } from "node:path";
import { app, isMac, isWindows } from "../shared/platform";
import { withProvisioningProfile } from "./provisioning";
import { sparkle } from "./sparkle";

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
