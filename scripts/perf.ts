// Runs the sidebar's performance budget (src/renderer/perf/budgets.ts):
// starts the app on a data folder of its own (run/page-run.ts), where the page
// opens the tabs and measures the sidebar (src/renderer/perf/run.tsx). Fails
// when a budget is missed. As the page marks each scene's start and end, it
// reads what the app's processes use (run/usage.ts), and reports how much CPU
// each kind took in each scene, and their memory.
//
// --tabs <n>    opens n tabs (200).
// --seconds <n> watches their titles change for n seconds (10).
// --only <still|busy> runs only those scenes besides the tabs' own: the still
//               ones (still-scenes.ts), or the ones with every tab open
//               (busy-scenes.ts), for a shorter run while working on one.
// --no-build    runs the Wren.app there is.
// --background  opens the app behind your windows, where its frames may not
//               come quite as they do in front.
// --manual      opens the tabs, then leaves the window to you, printing slow
//               frames and interactions until you quit it.
// --trace       records Chromium's trace over every scene, and reports where
//               their time went (run/trace.ts).
// --renders     counts what React renders in each scene, and reports it
//               (src/renderer/perf/renders.ts).
// --trace and --renders build the pages unminified, so what they report
// keeps its name; with --no-build, renders are counted only if the Wren.app
// there was built with --renders.
import { tmpdir } from "os";
import { join, resolve } from "path";
import { parseArgs } from "util";
import {
  type BusyResults,
  budgets,
  type FramesDrawn,
  frameMs,
  type PerfResults,
  type StillResults
} from "../src/renderer/perf/budgets";
import { buildForRun, pageRun } from "./run/page-run";
import { startTestSite } from "./run/test-site";
import { reportTrace, startTrace, type TraceEvent } from "./run/trace";
import { reportUsage, type Snapshot, snapshot } from "./run/usage";
import { app } from "./shared/platform";

const { values } = parseArgs({
  args: process.argv.slice(2),
  options: {
    tabs: { type: "string", default: "200" },
    seconds: { type: "string", default: "10" },
    only: { type: "string" },
    "no-build": { type: "boolean", default: false },
    background: { type: "boolean", default: false },
    manual: { type: "boolean", default: false },
    trace: { type: "boolean", default: false },
    renders: { type: "boolean", default: false }
  }
});
// The build that counts renders (src/renderer/perf/renders.ts), or keeps
// the names of functions for the trace, which build.ts's Vite reads.
if (values.renders) process.env.WREN_RENDERS = "1";
if (values.trace) process.env.WREN_UNMINIFIED = "1";

const only = values.only ?? null;
if (only !== null && only !== "still" && only !== "busy") {
  console.error("--only takes still or busy.");
  process.exit(1);
}
const tabs = Number(values.tabs);
const marks = new Map<string, Snapshot>();
const renders = new Map<string, Record<string, number>>();
// Chromium's trace, with --trace: started as the first scene is marked, whose
// own start it misses, and stopped as the page has reported.
const TRACE_PORT = 9333;
let tracing: ReturnType<typeof startTrace> | null = null;
let traced: TraceEvent[] | null = null;
const bundle = resolve(app);
if (!values["no-build"]) await buildForRun();
const site = startTestSite();
const entries = await pageRun(
  {
    run: "perf",
    tabs,
    url: site.url,
    seconds: Number(values.seconds),
    only,
    manual: values.manual,
    ...(values.trace ? { devtoolsPort: TRACE_PORT } : {})
  },
  {
    background: values.background,
    starting: `Opening ${tabs} tabs${values.manual ? "; quit Wren when you are done" : ""}…`,
    heard: async (entry, running) => {
      // With DevTools' port open, the app doesn't quit as the run ends, so
      // the script ends it, once it has sent all of its trace.
      if (entry.kind === "results" && tracing) {
        traced = await (await tracing).stop();
        await running.stop();
      }
      if (entry.kind === "slow") console.log(`slow ${entry.what}: ${entry.ms.toFixed(1)} ms`);
      if (entry.kind === "renders") renders.set(entry.scene, entry.counts);
      if (entry.kind !== "mark") return;
      marks.set(entry.name, snapshot(bundle));
      if (values.trace) tracing ??= startTrace(TRACE_PORT);
    }
  }
).finally(site.stop);
if (values.manual) process.exit(0);
const results = entries.find((entry) => entry.kind === "results")?.results;
if (!results) {
  console.error("The run reported no results.");
  process.exit(1);
}

reportUsage(marks);
reportRenders();
if (traced) {
  // Kept for a closer look than the report's, as Chrome's Performance panel loads it.
  const kept = join(tmpdir(), "wren-perf-trace.json");
  await Bun.write(kept, JSON.stringify({ traceEvents: traced }));
  reportTrace(traced);
  console.log(`\nThe trace is in ${kept}.`);
}
report(results);

function ms(value: number) {
  return `${value.toFixed(1)} ms`;
}

function reportStill({ idle, glide, dock, float, divider, loading }: StillResults) {
  for (const animation of idle.animations) console.log(`  running while left alone: ${animation}`);
  console.log(`  gliding between spaces: ${frames(glide)}`);
  console.log(`  the sidebar hidden and kept: ${frames(dock)}`);
  console.log(`  the sidebar floating out and away: ${frames(float)}`);
  console.log(
    `  dragging a divider: ${frames(divider)}; ${divider.messages} messages of tabs, ${divider.kilobytes.toFixed(1)} KB`
  );
  console.log(`  a page loading in front: ${frames(loading)}`);
}

function reportBusy({ glide, omnibox, pinned, close }: BusyResults) {
  console.log("  with all the tabs open:");
  console.log(`    gliding between spaces: ${frames(glide)}`);
  console.log(
    `    the omnibox: opened in ${ms(omnibox.open.p50)} p50, ${ms(omnibox.open.max)} max; ` +
      `a key drawn in ${ms(omnibox.type.p50)} p50, ${ms(omnibox.type.p95)} p95`
  );
  console.log(`    pinned pages' titles changing: ${frames(pinned)}`);
  console.log(`    closing tabs: ${frames(close)}`);
}

function report(results: PerfResults) {
  console.log(
    `\n${results.tabs} tabs, at ${Math.round(results.refreshRate)} Hz, a frame every ${ms(frameMs(results))}`
  );
  console.log(`  opened in ${results.open.seconds.toFixed(1)} s`);
  console.log(
    `  ${results.updates.perSecond.toFixed(1)} updates a second: work ${ms(results.updates.work.p50)} p50, ` +
      `${ms(results.updates.work.max)} max; latency ${ms(results.updates.latency.p95)} p95; ` +
      `${(results.updates.bytes.p50 / 1024).toFixed(1)} KB p50`
  );
  console.log(
    `  ${results.updates.messages} messages of tabs in ${results.updates.batches} batches; ` +
      `${results.updates.commits} commits`
  );
  const { idle, busy } = results.channel;
  console.log(`  channel: ${ms(idle.p50)} p50 idle, ${ms(busy.p50)} p50 busy, ${ms(busy.p95)} p95 busy`);
  const { select } = results;
  console.log(`  selecting: ${ms(select.p50)} p50, ${ms(select.max)} max`);
  console.log(
    `    p95: answered ${ms(select.call.p95)}, heard ${ms(select.heard.p95)}, ` +
      `then rendered ${ms(select.render.p95)}`
  );
  console.log(`  scrolling: ${frames(results.scroll)}`);
  if (results.still) reportStill(results.still);
  if (results.busy) reportBusy(results.busy);
  if (results.heapMB !== null) console.log(`  heap: ${results.heapMB.toFixed(1)} MB`);
  console.log();

  let missed = 0;
  for (const budget of budgets) {
    const value = budget.value(results);
    if (value === null) continue;
    const max = typeof budget.max === "number" ? budget.max : budget.max(results);
    const within = value <= max;
    if (!within) missed++;
    const shown = (number: number) => (budget.unit ? `${number.toFixed(1)} ${budget.unit}` : String(number));
    console.log(`${within ? "✓" : "✗"} ${budget.label}: ${shown(value)} (budget ${shown(max)})`);
  }
  if (missed) {
    console.error(`\n${missed} of ${budgets.length} budgets missed.`);
    process.exit(1);
  }
}

function frames({ frames, dropped, work }: FramesDrawn) {
  return `${frames} frames, ${dropped} dropped, work ${work.p50.toFixed(1)} ms p50, ${work.p95.toFixed(1)} ms p95`;
}

// What React rendered in each scene, in all and by the components that
// rendered most, in a run built with --renders.
function reportRenders() {
  if (!renders.size) return;
  console.log("\nRenders, in all and by component");
  for (const [scene, counts] of renders) {
    const sorted = Object.entries(counts).sort((a, b) => b[1] - a[1]);
    const all = sorted.reduce((sum, [, count]) => sum + count, 0);
    const most = sorted.slice(0, 12).map(([name, count]) => `${name} ${count}`);
    console.log(`  ${scene}: ${all}; ${most.join(", ")}`);
  }
}
