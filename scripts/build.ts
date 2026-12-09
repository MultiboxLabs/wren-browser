// Builds the renderer and the main process, then bundles them into Wren.app.
// --channel stable|beta|dev picks the manifest and branding (dev by default),
// --debug builds without optimisation, --quick optimises a crate at a time
// rather than across them, which is quicker to build (Cargo.toml's
// profiles), --identity NAME signs it with that codesign identity (a
// Developer ID, to publish; ad hoc otherwise), and --run starts the app
// afterwards.
import { $ } from "bun";
import { parseArgs } from "util";
import { app, channelOf, executable, manifestOf } from "./channel";
import { notices } from "./notices";
import { sparkle } from "./sparkle";

const args = process.argv.slice(2);
const channel = channelOf(args);
const manifest = manifestOf(channel);
// The folder of target/ cargo builds into, which is named by its profile,
// but its "dev" profile's is "debug".
const profile = args.includes("--debug") ? "debug" : args.includes("--quick") ? "quick" : "release";
const { identity } = parseArgs({ args, options: { identity: { type: "string" } }, strict: false }).values;
const signing = typeof identity === "string" ? ["--identity", identity] : [];

await $`wren install --manifest ${manifest}`;
await sparkle();
await $`bunx vite build`;
await notices();
await $`WREN_CHANNEL=${channel} cargo build --profile ${profile === "debug" ? "dev" : profile}`;
await $`wren bundle --executable target/${profile}/wren-browser --manifest ${manifest} --output ${app} ${signing}`;

if (args.includes("--run")) {
  await $`./${app}/Contents/MacOS/${executable}`;
}
