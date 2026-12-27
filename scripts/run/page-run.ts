// Starts a run of the app that its own page drives (`src/renderer/perf/` or
// `src/renderer/e2e/`), for the scripts that need one: the sidebar's
// performance budget (`perf.ts`), the end-to-end suite (`e2e.ts`) and the
// website's screenshots (`shots.ts`). It starts the app on a data folder of its
// own with the run's settings, and gives what the page reports once the app
// quits.
import { $ } from "bun";
import { mkdir, mkdtemp, rm } from "fs/promises";
import { homedir, tmpdir } from "os";
import { join, resolve } from "path";
import type { PerfEntry, RunConfig } from "../../src/renderer/perf/run-data";
import { app, isWindows } from "../shared/platform";
import { launchApp } from "./launch";

/** The isolated data folder for perf and E2E runs (`Perf::data_folder` in `src/main/testing/mod.rs`): `slot`'s, for one of several at once. */
function perfDataFolder(slot?: number): string {
  const name = slot === undefined ? "Wren Perf" : `Wren Perf ${slot}`;
  if (isWindows) {
    return join(process.env.LOCALAPPDATA ?? join(homedir(), "AppData", "Local"), name);
  }
  return join(process.env.HOME ?? homedir(), "Library", "Application Support", name);
}

/** The app of a run, as `launchApp` started it. */
export type RunningApp = Awaited<ReturnType<typeof launchApp>>;

/** Builds the Wren.app a run opens: Dev, optimised. `quick` builds it faster, for local iteration (build.ts). */
export async function buildForRun({ quick = false } = {}) {
  await $`bun run scripts/build.ts --channel dev ${quick ? ["--quick"] : []}`;
}

// What stops each run there is, for Ctrl-C.
const stops = new Set<() => Promise<void>>();

async function stopAll() {
  await Promise.all([...stops].map((stop) => stop()));
  process.exit(1);
}

type RunOptions = {
  /** Opens the app behind the user's windows, and leaves them the focus. */
  background?: boolean;
  /** Arguments for the app itself. */
  args?: string[];
  /** The dev server the app's pages come from (dev-server.ts), if not the app. */
  devUrl?: string;
  /** The number of one of several runs at once, which has a data folder of its own, gone once it ends. */
  slot?: number;
  /** Printed as the app opens. */
  starting: string;
  /** Called with each report as it comes, and the app that made it. If it fails, so does the run. */
  heard?: (entry: PerfEntry, app: RunningApp) => void | Promise<void>;
};

/**
 * Runs the Wren.app there is with `config`, and answers with what its page
 * reported, once the app has quit. When the page reports that the run failed,
 * or `heard` fails, it stops the app and throws the first thing to go wrong.
 */
export async function pageRun(
  config: RunConfig,
  { background = false, args, devUrl, slot, starting, heard }: RunOptions
): Promise<PerfEntry[]> {
  const run = await mkdtemp(join(tmpdir(), "wren-perf-"));
  const downloadsDir = join(run, "downloads");
  const output = join(run, "output.jsonl");
  const settings = join(run, "config.json");
  const fullConfig = {
    ...config,
    // The app's own to read (src/main/testing/mod.rs): where its reports go, and
    // that it is to stay behind the user's windows.
    output,
    ...(background ? { background: true } : {}),
    ...(slot === undefined ? {} : { slot })
  };
  await mkdir(downloadsDir, { recursive: true });
  await Bun.write(settings, JSON.stringify(fullConfig));
  await Bun.write(output, "");

  // Nothing of the last run to restore, and keep downloads inside the temp run
  // folder so automated tests never touch ~/Downloads or trigger a save panel.
  const dataFolder = perfDataFolder(slot);
  await rm(dataFolder, { recursive: true, force: true });
  await mkdir(join(dataFolder, "Default"), { recursive: true });
  await Bun.write(
    join(dataFolder, "Default", "Preferences"),
    JSON.stringify({
      download: {
        default_directory: downloadsDir,
        prompt_for_download: false
      }
    })
  );

  // On macOS, started with `open -W -n` so the window gets focus and doesn't
  // reuse an existing Wren instance (or `-g` in the background, where the app
  // keeps itself too, as showing a window would otherwise bring it in front:
  // Perf::stays_behind). On Windows, spawns the executable directly. Either
  // way the app draws its page though it is covered (Perf::chromium_switches
  // in src/main/testing/mod.rs).
  console.log(starting);
  const launch = launchApp({
    bundle: resolve(app),
    env: { WREN_PERF: settings, ...(devUrl ? { WREN_DEV_URL: devUrl } : {}) },
    newInstance: true,
    background,
    args
  });
  const clear = async () => {
    await rm(run, { recursive: true, force: true }).catch(() => {});
    if (slot !== undefined) await rm(dataFolder, { recursive: true, force: true }).catch(() => {});
  };
  const stop = async () => {
    // It may still be starting.
    const running = await launch.catch(() => null);
    await running?.stop();
    await running?.exited;
    await clear();
  };
  if (stops.size === 0) process.on("SIGINT", stopAll);
  stops.add(stop);

  const entries: PerfEntry[] = [];
  const wrong: unknown[] = [];
  const hearing: Promise<void>[] = [];
  const hear = async (entry: PerfEntry, running: RunningApp) => {
    try {
      if (entry.kind === "failed") throw new Error(`The run failed: ${entry.error}`);
      await heard?.(entry, running);
    } catch (error) {
      wrong.push(error);
      await running.stop();
    }
  };
  let read = 0;
  const follow = async (running: RunningApp) => {
    const text = await Bun.file(output).text();
    const lines = text.slice(read).split("\n");
    // The last is a line still being written, or empty.
    const complete = lines.slice(0, -1);
    read += complete.reduce((length, line) => length + line.length + 1, 0);
    for (const line of complete) {
      const entry = JSON.parse(line) as PerfEntry;
      entries.push(entry);
      hearing.push(hear(entry, running));
    }
  };

  try {
    const running = await launch;
    // Often: a run reads what the app's processes use as each report of a
    // scene's start or end comes.
    const following = setInterval(() => follow(running), 50);
    await running.exited;
    clearInterval(following);
    await follow(running);
    await Promise.all(hearing);
  } finally {
    stops.delete(stop);
    if (stops.size === 0) process.off("SIGINT", stopAll);
    await clear();
  }
  if (wrong.length > 0) throw wrong[0];
  return entries;
}
