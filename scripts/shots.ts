// Takes the website's screenshots from real Dev Wren.apps. Each shot is a run
// of the app of its own (`run/page-run.ts`), so nothing of one is in another.
// Several load their pages at once behind the user's windows, then each comes
// to the front in turn to be captured: leave them there until the command
// ends. The shots are in `src/renderer/e2e/shots/catalog.ts`. macOS only.
//
//   --shot <name>  take one or more shots (repeatable; takes all when omitted)
//   --list         list the shots and exit
//   --out <dir>    where they are saved (dist/shots by default)
//   --no-build     run the Wren.app already built
//   --at-once <n>  how many load at once (6 by default)
//   --platform windows
//                  draws the pages as they are on Windows, and saves each as
//                  <name>-windows.webp. The window is still the Mac's.
//   --quick        pass --quick to `scripts/build.ts --channel dev`
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parseArgs } from "util";
import { type Crop, type Shot, SHOTS, sitesIn, TURN_EVENT } from "../src/renderer/e2e/shots/catalog";
import { checkPagePlatform, startDevServer } from "./run/dev-server";
import { appPids } from "./run/launch";
import { buildForRun, pageRun, type RunningApp } from "./run/page-run";
import { oneAtATime } from "./shared/one-at-a-time";
import { isMac } from "./shared/platform";
import { bringForward, captureStill, EDGE, type PixelRegion, prepareCapture, save } from "./shots/capture";
import { play, settle, tell } from "./shots/devtools";

/** The first run's DevTools port: each at once has the next. */
const DEVTOOLS_PORT = 9334;

const { values } = parseArgs({
  args: process.argv.slice(2),
  options: {
    shot: { type: "string", multiple: true },
    list: { type: "boolean", default: false },
    out: { type: "string", default: "dist/shots" },
    "at-once": { type: "string", default: "6" },
    platform: { type: "string" },
    "no-build": { type: "boolean", default: false },
    quick: { type: "boolean", default: false }
  }
});

if (values.list) {
  for (const { name, window, crop } of SHOTS) {
    const size = (crop ? [crop[2], crop[3]] : window).map((points) => points * 2).join(" × ");
    console.log(`${name.padEnd(18)} ${size}`);
  }
  process.exit(0);
}
const unknown = values.shot?.filter((name) => !SHOTS.some((shot) => shot.name === name)) ?? [];
if (unknown.length > 0) {
  console.error(`There is no shot named ${unknown.join(", ")}. There are ${SHOTS.map(({ name }) => name).join(", ")}.`);
  process.exit(1);
}
if (!isMac) throw new Error("bun run shots works on macOS only.");
if ((await appPids()).length > 0) throw new Error("This checkout's Wren.app is running. Quit it first.");
const atOnce = Number(values["at-once"]);
if (!Number.isInteger(atOnce) || atOnce < 1) throw new Error("--at-once takes a number from 1.");
checkPagePlatform(values.platform);
const room = await prepareCapture();
await mkdir(values.out, { recursive: true });

const shots = SHOTS.filter(({ name }) => !values.shot || values.shot.includes(name));
const tooLarge = shots.filter(
  ({ window: [width, height] }) => width + EDGE > room.width || height + EDGE > room.height
);
if (tooLarge.length > 0)
  throw new Error(`The 2x display is too small for ${tooLarge.map(({ name }) => name).join(", ")}.`);
// Only the dev server draws the pages as another platform's, to a build of its own.
const server = values.platform ? await startDevServer(values.platform) : null;
if (server) process.on("exit", server.stop);
const suffix = values.platform === "windows" ? "-windows" : "";
if (!server && !values["no-build"]) await buildForRun({ quick: values.quick });

const failed: string[] = [];
const inFront = oneAtATime();
const waiting = shots.values();
// Each slot takes the next shot as it finishes one.
await Promise.all(
  Array.from({ length: Math.min(atOnce, shots.length) }, async (_, slot) => {
    for (const shot of waiting) {
      try {
        // Once more if it goes wrong: a click elsewhere or a slow site can spoil one.
        await take(shot, slot).catch((error) => {
          console.error(`  ! ${shot.name}: ${error instanceof Error ? error.message : error} Trying again.`);
          return take(shot, slot);
        });
      } catch (error) {
        failed.push(shot.name);
        console.error(`  ✗ ${shot.name}: ${error instanceof Error ? error.message : error}`);
      }
    }
  })
);
server?.stop();
if (failed.length > 0) {
  console.error(`\nNot taken: ${failed.join(", ")}.`);
  process.exit(1);
}

/** Opens `shot` in an app of its own, and saves its picture. */
async function take(shot: Shot, slot: number) {
  const file = join(values.out, `${shot.name}${suffix}.webp`);
  const devtoolsPort = DEVTOOLS_PORT + slot;
  const [width, height] = shot.window;
  const folder = await mkdtemp(join(tmpdir(), "wren-shot-"));
  const ready = Promise.withResolvers<void>();

  /** Has the app in front while its page opens what it shows, and answers its picture once it is still. */
  async function capture(app: RunningApp) {
    await bringForward(app.pid);
    await tell(devtoolsPort, TURN_EVENT);
    const quit = app.exited.then(() => Promise.reject(new Error("Wren quit before its picture was taken.")));
    await Promise.race([ready.promise, quit]);
    return captureStill(app.pid, folder);
  }

  try {
    const entries = await pageRun(
      { run: "shot", shot: shot.name, size: [width + EDGE, height + EDGE], room, devtoolsPort, blockAds: true },
      {
        background: true,
        slot: slot + 1,
        devUrl: server?.url,
        // Light, whatever the Mac is: AppKit reads its defaults from the
        // arguments first.
        args: ["-NSRequiresAquaSystemAppearance", "YES"],
        starting: `${shot.name}…`,
        heard: async (entry, app) => {
          if (entry.kind === "settle") {
            const sites = sitesIn(shot).filter(({ url }) => entry.urls.includes(url));
            await settle(devtoolsPort, sites);
          }
          if (entry.kind === "play") await play(devtoolsPort, entry.urls);
          if (entry.kind === "ready") ready.resolve();
          if (entry.kind !== "prepared") return;
          const picture = await inFront(() => capture(app));
          // The next can be in front while this one is saved.
          await save(picture, [width * 2, height * 2], file, shot.crop ? toPixels(shot.crop) : undefined);
          await app.stop();
        }
      }
    );
    if (!entries.some(({ kind }) => kind === "prepared")) throw new Error("Wren quit before its pages had loaded.");
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
  console.log(`  ✓ ${file}`);
}

const toPixels = ([x, y, width, height]: Crop): PixelRegion => [x * 2, y * 2, width * 2, height * 2];
