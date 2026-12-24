// Velopack's packer, vpk, which makes Wren's Windows installer and its
// update packages from the `Wren\` folder `wren bundle` makes. The app's side
// is the velopack crate (src/main/platform/windows/updater/), and the two
// must be the same version, so vpk's is read from the crate's pin in
// Cargo.toml. Installed once for that version, with the .NET SDK, into
// Frameworks/vpk.
import { $ } from "bun";
import { rm } from "node:fs/promises";
import { bundleIcon, executable } from "../shared/platform";
import { windowsSignCommand } from "./wren-bundle";

const FOLDER = "Frameworks/vpk";
const VPK = `${FOLDER}/vpk.exe`;
// The version in the folder, written once it is installed.
const STAMP = `${FOLDER}/vpk-version`;
// Where `dotnet tool` looks for vpk, which a new SDK may not have set up.
const NUGET = "https://api.nuget.org/v3/index.json";

/**
 * The velopack crate's version, as Cargo.toml pins it: `velopack = "=1.2.3"`,
 * or `version = "=1.2.3"` in its table.
 */
async function pinnedVersion() {
  const cargo = await Bun.file("Cargo.toml").text();
  const version = /^velopack = (?:\{[^}\n]*\bversion = )?"=([^"]+)"/m.exec(cargo)?.[1];
  if (!version) throw new Error('Cargo.toml pins no velopack version, as velopack = "=1.2.3".');
  return version;
}

/** Puts the vpk that matches the crate in Frameworks/vpk, unless it is there already. */
export async function vpk() {
  const version = await pinnedVersion();
  const had = await Bun.file(STAMP)
    .text()
    .catch(() => null);
  if (had?.trim() === version && (await Bun.file(VPK).exists())) return VPK;

  if ((await $`dotnet --list-sdks`.nothrow().quiet().text()).trim() === "")
    throw new Error("vpk needs the .NET 8 SDK: winget install Microsoft.DotNet.SDK.8");
  await rm(FOLDER, { recursive: true, force: true });
  await $`dotnet tool install vpk --version ${version} --tool-path ${FOLDER} --add-source ${NUGET}`.quiet();
  await Bun.write(STAMP, `${version}\n`);
  return VPK;
}

/**
 * vpk's sign template from `WREN_WINDOWS_SIGN_COMMAND`, so one command signs
 * the app and the installer. Wren's `{files}` becomes vpk's `{{file...}}`
 * (ten files a run), and `{file}` becomes `{{file}}`. vpk skips a file
 * already signed and trusted, so after a build signed the app, it signs only
 * what it adds: `Update.exe`, its launcher stub and `Setup.exe`.
 */
function signTemplate() {
  const command = windowsSignCommand();
  if (!command) return [];
  if (!/\{files?\}/.test(command))
    throw new Error("WREN_WINDOWS_SIGN_COMMAND names no file to sign: put {files} or {file} in it.");
  return ["--signTemplate", command.replaceAll("{files}", "{{file...}}").replaceAll("{file}", "{{file}}")];
}

export type Pack = {
  /** The folder `wren bundle` made, with its icon beside it (platform.ts's bundleIcon). */
  app: string;
  /** Its manifest's fields that name the install. */
  manifest: { bundleId: string; displayName: string; company: string };
  version: string;
  channel: "stable" | "beta";
  /** Where the installer, the packages and the feed go. */
  output: string;
};

/**
 * Packs `app` into `output`: `<bundleId>-<channel>-Setup.exe`, the full
 * package, and the channel's feed, `releases.<channel>.json`.
 */
export async function pack({ app, manifest, version, channel, output }: Pack) {
  const vpkPath = await vpk();
  await $`${vpkPath} pack ${[
    // The install folder, %LOCALAPPDATA%\<bundleId>, and the uninstall
    // entry: never Wren's data folder, which uninstalling would delete.
    ["--packId", manifest.bundleId],
    ["--packVersion", version],
    ["--packDir", app],
    ["--mainExe", executable],
    ["--packTitle", manifest.displayName],
    ["--packAuthors", manifest.company],
    // Setup.exe's, which is Velopack's otherwise.
    ["--icon", bundleIcon(app)],
    ["--channel", channel],
    // Wren builds for the machine it's built on (platform.ts's
    // hostTargetTriple), and vpk would take it for x86 otherwise.
    ["--runtime", `win-${process.arch}`],
    ["--outputDir", output],
    ["--shortcuts", "StartMenuRoot"],
    // Wren Runtime's default taskbar ID is the bundle ID, so the shortcut
    // and the window match.
    ["--aumid", manifest.bundleId],
    // A copy unzipped from a portable bundle could never update.
    ["--noPortable"],
    signTemplate()
  ].flat()}`;
}
