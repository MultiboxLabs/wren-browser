// Builds the renderer and the main process, then bundles them into Wren.app.
//
//   --channel stable|beta|dev    the manifest and branding (dev by default)
//   --debug                      builds without optimisation
//   --quick                      optimises a crate at a time rather than
//                                across them, which is quicker to build
//                                (Cargo.toml's profiles)
//   --identity NAME              signs with that codesign identity, such as
//                                a Developer ID to publish, not ad hoc
//   --provisioning-profile PATH  embeds that profile in place of the
//                                manifest's, which is made for the Developer
//                                ID, so another identity can sign with the
//                                passkey entitlement
//   --run                        starts the app afterwards
//
// Signed ad hoc, the app leaves out the profile and the passkey entitlement.
import { $ } from "bun";
import { resolve } from "node:path";
import { parseArgs } from "util";
import { channelOf, manifestOf } from "./channel";
import { notices } from "./notices";
import {
  app,
  appBinary,
  bundleArgs,
  cargoArtifact,
  cargoBuildTarget,
  preparePlatformDeps,
  withSigningManifest
} from "./platform";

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
const signing = typeof identity === "string" ? ["--identity", identity] : [];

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
      signing
    });
    return $`wren ${bundle}`;
  }
);

if (args.includes("--run")) {
  await $`${resolve(appBinary())}`;
}
