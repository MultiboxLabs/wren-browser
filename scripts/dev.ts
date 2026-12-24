// Runs the app against Vite's dev server: the pages are still wren://, but
// the app fetches them from the server, so edits show without a rebuild.
// Rerun after changing src/main: Wren.app is bundled again only when its
// inputs have changed.
//
//   --platform macos|windows    draws the pages as they are on that platform;
//                               the app is still this one's
import { resolve } from "node:path";
import { parseArgs } from "util";
import { checkPagePlatform, startDevServer } from "./run/dev-server";
import { launchApp } from "./run/launch";
import { app } from "./shared/platform";

const { platform } = parseArgs({ options: { platform: { type: "string" } } }).values;
checkPagePlatform(platform);
const server = await startDevServer(platform);

const bundle = resolve(app);
let running: Awaited<ReturnType<typeof launchApp>> | undefined;
const stop = async () => {
  await running?.stop();
  server.stop();
  process.exit();
};
process.on("SIGINT", stop);

running = await launchApp({
  bundle,
  env: { WREN_DEV_URL: server.url },
  attachTerminal: true
});

await running.exited;
server.stop();
