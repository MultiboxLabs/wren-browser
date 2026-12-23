// Starts a run of the app that its own page drives (`src/renderer/perf/` or
// `src/renderer/e2e/`), for the scripts that check one: the sidebar's
// performance budget (`perf.ts`) and the end-to-end suite (`e2e.ts`). It starts
// the app on a data folder of its own with the run's settings, and gives what
// the page reports once the app quits.
import { $ } from "bun";
import { mkdir, mkdtemp, rm } from "fs/promises";
import { tmpdir } from "os";
import { join, resolve } from "path";
import type { PerfEntry, RunConfig } from "../src/renderer/ipc/perf";
import { app, launchApp, perfDataFolder, stopApp } from "./platform";

// The app's data folder for a run (Perf::DATA_FOLDER in src/main/perf.rs).
const dataFolder = perfDataFolder();

/** Builds the Wren.app a run opens: Dev, optimised. `quick` builds it faster, for local iteration (build.ts). */
export async function buildForRun({ quick = false } = {}) {
  await $`bun run scripts/build.ts --channel dev ${quick ? ["--quick"] : []}`;
}

/**
 * Runs the Wren.app there is with `config`, and answers with what its page
 * reported, once the app has quit. `background` opens the app behind the
 * user's windows and leaves them the focus. `starting` is printed as the app
 * opens, and `heard` is called with each report as it comes. The script ends,
 * failed, if the page reports that the run failed.
 */
export async function pageRun(
  config: RunConfig,
  {
    background = false,
    starting,
    heard
  }: { background?: boolean; starting: string; heard?: (entry: PerfEntry) => void }
): Promise<PerfEntry[]> {
  const run = await mkdtemp(join(tmpdir(), "wren-perf-"));
  const downloadsDir = join(run, "downloads");
  const output = join(run, "output.jsonl");
  const settings = join(run, "config.json");
  const fullConfig = {
    ...config,
    // The app's own to read (src/main/perf.rs): where its reports go, and
    // that it is to stay behind the user's windows.
    output,
    ...(background ? { background: true } : {})
  };
  await mkdir(downloadsDir, { recursive: true });
  await Bun.write(settings, JSON.stringify(fullConfig));
  await Bun.write(output, "");

  // Nothing of the last run to restore, and keep downloads inside the temp run
  // folder so automated tests never touch ~/Downloads or trigger a save panel.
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
  // in src/main/perf.rs).
  const bundle = resolve(app);
  let running: Awaited<ReturnType<typeof launchApp>> | undefined;
  const stop = async () => {
    await (running ? running.stop() : stopApp(bundle));
    await rm(run, { recursive: true, force: true }).catch(() => {});
    process.exit(1);
  };
  process.on("SIGINT", stop);
  console.log(starting);

  const entries: PerfEntry[] = [];
  let read = 0;
  const follow = async () => {
    const text = await Bun.file(output).text();
    const lines = text.slice(read).split("\n");
    // The last is a line still being written, or empty.
    const complete = lines.slice(0, -1);
    read += complete.reduce((length, line) => length + line.length + 1, 0);
    for (const line of complete) {
      const entry = JSON.parse(line) as PerfEntry;
      entries.push(entry);
      heard?.(entry);
    }
  };

  try {
    running = await launchApp({
      bundle,
      env: { WREN_PERF: settings },
      newInstance: true,
      background
    });
    // Often: a run reads what the app's processes use as each report of a
    // scene's start or end comes.
    const following = setInterval(follow, 50);
    await running.exited;
    clearInterval(following);
    await follow();
  } finally {
    process.off("SIGINT", stop);
    await rm(run, { recursive: true, force: true }).catch(() => {});
  }

  const failed = entries.find((entry) => entry.kind === "failed");
  if (failed) {
    console.error(`The run failed: ${failed.error}`);
    process.exit(1);
  }
  return entries;
}
