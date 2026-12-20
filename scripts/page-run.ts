// Starts a run of the app that its own page drives (`src/renderer/perf/` or
// `src/renderer/e2e/`), for the scripts that check one: the sidebar's
// performance budget (`perf.ts`) and the end-to-end suite (`e2e.ts`). It builds
// Wren.app (Dev, optimised), serves pages for the run's tabs, starts the app on
// a data folder of its own with the run's settings, and gives what the page
// reports once the app quits.
import { $ } from "bun";
import { mkdir, mkdtemp, rm } from "fs/promises";
import { tmpdir } from "os";
import { join, resolve } from "path";
import type { PerfEntry, RunConfig } from "../src/renderer/ipc/perf";
import { app, launchApp, perfDataFolder, stopApp } from "./platform";

// The app's data folder for a run (Perf::DATA_FOLDER in src/main/perf.rs).
const dataFolder = perfDataFolder();

// A tab's page (/tab/<n>): its title changes every few seconds, its favicon
// with every third title, and it reloads now and then, so the sidebar hears
// what a window of busy tabs says.
const page = (index: number) => `<!doctype html>
<title>Tab ${index}</title>
<link rel="icon" href="/favicon/${index}/0">
<script>
  let count = 0;
  setInterval(() => {
    count++;
    document.title = "Tab ${index} · " + count;
    if (count % 3 === 0) document.querySelector("link").href = "/favicon/${index}/" + count;
    if (count % 12 === 0) location.reload();
  }, 4000 + Math.random() * 2000);
</script>
<p>Tab ${index}</p>`;

// A tab's page that keeps still (/still/<n>), for what the run measures
// without the others' changes.
const still = (index: number) => `<!doctype html>
<title>Still ${index}</title>
<link rel="icon" href="/favicon/${index}/0">
<p>Still ${index}</p>`;

// A static page with known repeated words (/find), for find-in-page match
// counts and stepping (3x "kestrel", 2x "skylark", 0x "albatross").
const findPage = () => `<!doctype html>
<title>Find Target</title>
<link rel="icon" href="/favicon/90/0">
<p>The kestrel hovered above the ridge.</p>
<p>Another kestrel glided past a skylark.</p>
<p>A third kestrel circled beside a second skylark.</p>`;

// A page (/download-trigger/<name>) that clicks an attachment link to start a
// real download without replacing the tab's document.
const downloadTrigger = (name: string) => `<!doctype html>
<title>Download ${name}</title>
<link rel="icon" href="/favicon/91/0">
<a id="trigger" href="/download-file/${encodeURIComponent(name)}">Download ${name}</a>
<script>
  window.addEventListener("load", () => {
    setTimeout(() => document.getElementById("trigger")?.click(), 50);
  });
</script>`;

// Streams a deterministic 64 KB file over ~1.2 s so a run can observe both the
// in-progress download indicator and the completed download state.
const DOWNLOAD_CHUNKS = 8;
const DOWNLOAD_CHUNK_BYTES = 8192;
const DOWNLOAD_TOTAL_BYTES = DOWNLOAD_CHUNKS * DOWNLOAD_CHUNK_BYTES;

function downloadFile(name: string) {
  const safe = name.replace(/[^a-zA-Z0-9._-]/g, "_") || "download.txt";
  const chunk = new Uint8Array(DOWNLOAD_CHUNK_BYTES).fill(0x57); // "W"
  let sent = 0;
  const body = new ReadableStream({
    async pull(controller) {
      if (sent >= DOWNLOAD_CHUNKS) return controller.close();
      if (sent > 0) await Bun.sleep(150);
      controller.enqueue(chunk);
      sent++;
    }
  });
  return new Response(body, {
    headers: {
      "content-type": "application/octet-stream",
      "content-disposition": `attachment; filename="${safe}"`,
      "content-length": String(DOWNLOAD_TOTAL_BYTES),
      "cache-control": "no-store"
    }
  });
}

// A page that is still loading for `seconds` (/slow/<seconds>): its body
// comes a little at a time, and only then ends.
function slow(seconds: number) {
  const encoder = new TextEncoder();
  let sent = 0;
  return new ReadableStream({
    async pull(controller) {
      if (sent === 0) controller.enqueue(encoder.encode("<!doctype html><title>Loading</title><p>Loading"));
      await Bun.sleep(250);
      controller.enqueue(encoder.encode("."));
      if (++sent >= seconds * 4) controller.close();
    }
  });
}

const favicon = (hue: number) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" rx="3" fill="oklch(0.65 0.17 ${hue})"/></svg>`;

/** A settings type without the local server origins, which the run adds. */
type Without<Config> = Config extends unknown ? Omit<Config, "url" | "otherOrigin"> : never;

/**
 * Runs the app with `config`, and answers with what its page reported, once
 * the app has quit. `build` false runs the Wren.app there is. `quick` passes
 * `--quick` to `scripts/build.ts --channel dev` for faster local iteration.
 * `background` opens the app behind the user's windows and leaves them the
 * focus. `starting` is printed as the app opens, and `heard` is called with
 * each report as it comes. The script ends, failed, if the page reports that
 * the run failed.
 */
export async function pageRun(
  config: Without<RunConfig>,
  {
    build,
    quick = false,
    background = false,
    starting,
    heard
  }: { build: boolean; quick?: boolean; background?: boolean; starting: string; heard?: (entry: PerfEntry) => void }
): Promise<PerfEntry[]> {
  if (build) {
    if (quick) await $`bun run scripts/build.ts --channel dev --quick`;
    else await $`bun run scripts/build.ts --channel dev`;
  }

  // A second local origin on another port for cross-origin navigation checks
  // (such as opening a peek from a pin).
  const otherServer = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const [, kind, index, count] = new URL(request.url).pathname.split("/");
      if (kind === "still") return new Response(still(Number(index)), { headers: { "content-type": "text/html" } });
      if (kind === "favicon")
        return new Response(favicon((Number(index) * 47 + Number(count) * 13) % 360), {
          headers: { "content-type": "image/svg+xml" }
        });
      return new Response("Not found", { status: 404 });
    }
  });

  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const [, kind, index, count] = new URL(request.url).pathname.split("/");
      const html = { headers: { "content-type": "text/html" } };
      if (kind === "tab") return new Response(page(Number(index)), html);
      if (kind === "still") return new Response(still(Number(index)), html);
      if (kind === "slow") return new Response(slow(Number(index)), html);
      if (kind === "find") return new Response(findPage(), html);
      if (kind === "download-trigger")
        return new Response(downloadTrigger(decodeURIComponent(index ?? "file.txt")), html);
      if (kind === "download-file") return downloadFile(decodeURIComponent(index ?? "file.txt"));
      if (kind === "favicon")
        return new Response(favicon((Number(index) * 47 + Number(count) * 13) % 360), {
          headers: { "content-type": "image/svg+xml" }
        });
      return new Response("Not found", { status: 404 });
    }
  });

  const run = await mkdtemp(join(tmpdir(), "wren-perf-"));
  const downloadsDir = join(run, "downloads");
  const output = join(run, "output.jsonl");
  const settings = join(run, "config.json");
  const fullConfig = {
    ...config,
    url: server.url.origin,
    ...(config.run === "e2e" ? { otherOrigin: otherServer.url.origin } : {}),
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
    server.stop();
    otherServer.stop();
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
    server.stop();
    otherServer.stop();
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
