// Builds the renderer and the main process, then bundles them into Wren.app.
//
//   --channel stable|beta|dev    the manifest and branding (dev by default)
//   --debug                      builds without optimisation
//   --quick                      optimises a crate at a time rather than
//                                across them, which is quicker to build
//                                (Cargo.toml's profiles)
//   --identity NAME              signs with that codesign identity, such as
//                                a Developer ID to publish, not ad hoc (on
//                                Windows, a certificate signtool finds)
//   --provisioning-profile PATH  embeds that profile in place of the
//                                manifest's, which is made for the Developer
//                                ID, so another identity can sign with the
//                                passkey entitlement
//   --run                        starts the app afterwards
//
// Signed ad hoc, the app leaves out the profile and the passkey entitlement.
// On Windows, without --identity, WREN_WINDOWS_SIGN_COMMAND signs the app if
// it is set (wren-bundle.ts's windowsSignCommand), and the app is unsigned if
// not.
import { $ } from "bun";
import { resolve } from "node:path";
import { parseArgs } from "util";
import { notices } from "./bundle/notices";
import {
  bundleArgs,
  cargoArtifact,
  cargoBuildTarget,
  preparePlatformDeps,
  windowsSignCommand,
  withSigningManifest
} from "./bundle/wren-bundle";
import { channelOf, manifestOf } from "./shared/channel";
import { app, appBinary, bundleIcon, isWindows } from "./shared/platform";

const args = process.argv.slice(2);
const channel = channelOf(args);
const manifest = manifestOf(channel);
// The folder of target/ cargo builds into, which is named by its profile,
// but its "dev" profile's is "debug".
const profile = args.includes("--debug") ? "debug" : args.includes("--quick") ? "quick" : "release";
const { identity, "provisioning-profile": provisioningProfile } = parseArgs({
  args,
  options: { identity: { type: "string" }, "provisioning-profile": { type: "string" } },
  strict: false
}).values;
const signCommand = isWindows ? windowsSignCommand() : undefined;
if (typeof identity === "string" && signCommand)
  throw new Error("Sign with --identity or WREN_WINDOWS_SIGN_COMMAND, not both: unset one.");
const signing =
  typeof identity === "string" ? ["--identity", identity] : signCommand ? ["--sign-command", signCommand] : [];

await $`wren install --manifest ${manifest}`;
await preparePlatformDeps();
await $`WREN_CHANNEL=${channel} bunx vite build`;
await notices();
await $`WREN_CHANNEL=${channel} cargo build ${cargoBuildTarget} --profile ${profile === "debug" ? "dev" : profile}`;
await withSigningManifest(
  manifest,
  typeof provisioningProfile === "string" ? provisioningProfile : undefined,
  (bundled) => {
    const bundle = bundleArgs({
      artifact: cargoArtifact(profile),
      manifest: bundled,
      output: app,
      signing,
      iconOut: bundleIcon()
    });
    return $`wren ${bundle}`;
  }
);

if (args.includes("--run")) {
  await $`${resolve(appBinary())}`;
}
