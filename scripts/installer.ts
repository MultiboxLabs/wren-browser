// Makes Wren's Windows installer, `Setup.exe`, and its full update package
// from the `Wren\` folder a build made (scripts/bundle/velopack.ts packs them).
// The channel and the version come from the app, which `wren bundle` stamps
// with its manifest's display name and version, so they always match what was
// built. Dev builds are never installed, so a Dev build is refused.
//
//   bun run build --channel stable && bun run installer   into target/publish
//   bun run installer --app PATH --output PATH
//
// It needs, on the Windows laptop: the .NET 8 SDK, which installs vpk.
import { $ } from "bun";
import { resolve } from "node:path";
import { parseArgs } from "util";
import { type Pack, pack } from "./bundle/velopack";
import { app, channels, manifestOf } from "./shared/channel";
import { appBinary, isWindows } from "./shared/platform";

const OUT = "target/publish";

type Manifest = Pack["manifest"] & { version: string };

/** The display name and version `wren bundle` stamped into the app's executable. */
async function stampOf(folder: string) {
  // Quoted for PowerShell, which doubles a single quote inside one.
  const exe = resolve(appBinary(folder)).replaceAll("'", "''");
  const info =
    await $`powershell -NoProfile -Command ${`$v = (Get-Item -LiteralPath '${exe}').VersionInfo; $v.ProductName; $v.ProductVersion`}`.text();
  const [displayName, version] = info.trim().split(/\r?\n/);
  return { displayName, version };
}

/** The channel and manifest of the app in `folder`, by the display name it was stamped with. */
async function builtFrom(folder: string) {
  const stamp = await stampOf(folder);
  for (const channel of channels) {
    const manifest: Manifest = JSON.parse(await Bun.file(manifestOf(channel)).text());
    if (manifest.displayName !== stamp.displayName) continue;
    if (manifest.version !== stamp.version)
      throw new Error(
        `${folder} is ${stamp.version}, but ${manifestOf(channel)} says ${manifest.version}: build again.`
      );
    return { channel, manifest };
  }
  throw new Error(`${folder} is "${stamp.displayName}", which no manifest's displayName is.`);
}

/** Packs the app in `folder` into `output`. */
export async function makeInstaller(folder: string, output: string) {
  const { channel, manifest } = await builtFrom(folder);
  if (channel === "dev") throw new Error("Dev builds are never installed: build with --channel stable or beta.");
  await pack({ app: folder, manifest, version: manifest.version, channel, output });
}

if (import.meta.main) {
  if (!isWindows) throw new Error("The installer is Windows': on macOS, `bun run dmg` makes the disk image.");
  const { values } = parseArgs({
    args: process.argv.slice(2),
    options: { app: { type: "string", default: app }, output: { type: "string", default: OUT } }
  });
  await makeInstaller(values.app, values.output);
}
