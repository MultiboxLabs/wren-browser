// The sidebar's performance run (scripts/perf.ts): runs the scenes that need
// the window's tabs still (still-scenes.ts), then opens the script's tabs,
// whose titles keep changing, measures the sidebar as it hears of them, as
// a tab is selected and as its list scrolls, runs the scenes that need them
// all open (busy-scenes.ts), and reports the results to the app. The budget
// they are checked against is budgets.ts. Each scene is marked as it starts
// and ends, for the script to read what the app's processes use in it.
//
// Scripted, the page cannot give itself real input: selecting is timed
// from the call, and scrolling moves the list on the page's main thread. A
// manual run leaves the window to the user and reports what Chromium times
// of their input instead.
//
// The page only takes timestamps while it measures: the app counts what it
// sends (perf.counts), so the run's own work doesn't add to its figures.

import { useEffect, useLayoutEffect } from "react";
import { closeOmnibox } from "@/e2e/dragging";
import { TAB_LIST_MARK } from "@/features/sidebar/drag/item";
import { browser, perf } from "@/ipc";
import { type PerfConfig, report } from "./run-data";
import { useBrowser } from "@/stores/browser";
import type { PerfResults } from "./budgets";
import { countFrames, frameIntervals, framePainted, median, sleep, stats } from "./frames";
import { observeFrames, startMeasuring, takeCommits, takeLongestFrame, takeUpdates } from "./measure";
import { scene } from "./marks";
import { busyScenes } from "./busy-scenes";
import { stillScenes } from "./still-scenes";
import { committed, current, lastHeardAt, until } from "./watched";

export function PerfRun({ config }: { config: PerfConfig }) {
  const browserState = useBrowser();
  useLayoutEffect(() => committed(browserState));
  useEffect(() => {
    run(config).catch((error) => report({ kind: "failed", error: String(error) }).finally(perf.done));
  }, []);
  return null;
}

async function run(config: PerfConfig) {
  startMeasuring();
  observeFrames(config.manual ? (what, ms) => void report({ kind: "slow", what, ms }) : undefined);
  const before = (await until((state) => state.id !== null)).tabs.length;
  // A new window opens with the omnibox for a new tab, and while it is open
  // no tab is drawn selected: closed, selecting a tab draws its row.
  closeOmnibox();
  const idle = await pinging(50, 10);
  const frameInterval = median(await frameIntervals(500));
  const still = config.manual || config.only === "busy" ? null : await stillScenes(config.url, frameInterval);

  // Opening the tabs, as a restored session would, one after another.
  takeLongestFrame();
  const open = await scene("open", async () => {
    const opening = performance.now();
    for (let index = 0; index < config.tabs; index++) await browser.open(`${config.url}/tab/${index}`);
    await until((state) => state.tabs.length >= before + config.tabs, 60_000);
    await until((state) => state.tabs.every((tab) => !tab.loading), 30_000).catch(() => {});
    return { seconds: (performance.now() - opening) / 1000, longestFrame: takeLongestFrame() };
  });
  const heap = (performance as Performance & { memory?: { usedJSHeapSize: number } }).memory?.usedJSHeapSize;
  if (config.manual) return;

  // The titles change in the background.
  takeUpdates();
  takeCommits();
  await perf.counts();
  takeLongestFrame();
  await scene("updates", () => sleep(config.seconds * 1000));
  const heard = takeUpdates();
  const commits = takeCommits();
  const counts = await perf.counts();
  const updates = {
    perSecond: heard.length / config.seconds,
    work: stats(heard.map((update) => update.work)),
    latency: stats(heard.map((update) => update.latency)),
    bytes: stats(counts.bytes),
    messages: counts.bytes.length,
    batches: counts.batches,
    commits,
    longestFrame: takeLongestFrame()
  };
  const channel = { idle, busy: await pinging(50, 50) };

  const select = await scene("select", async () => ({ ...(await selecting(20)), longestFrame: takeLongestFrame() }));
  const scroll = await scene("scroll", async () => ({
    ...(await scrolling(3000, frameInterval)),
    longestFrame: takeLongestFrame()
  }));
  const busy = config.only === "still" ? null : await busyScenes(config.url, frameInterval);

  const results: PerfResults = {
    tabs: config.tabs,
    refreshRate: 1000 / frameInterval,
    open,
    updates,
    channel,
    select,
    scroll,
    still,
    busy,
    heapMB: heap === undefined ? null : heap / 2 ** 20
  };
  await report({ kind: "results", results });
  await perf.done();
}

/** Times `count` calls that do nothing, `gap` milliseconds apart. */
async function pinging(count: number, gap: number) {
  const times: number[] = [];
  for (let step = 0; step < count; step++) {
    const start = performance.now();
    await perf.ping();
    times.push(performance.now() - start);
    await sleep(gap);
  }
  return stats(times);
}

/**
 * Selects `count` tabs across the list, timing each from the call to its
 * frame, and to the app's answer and its word on the tabs on the way.
 */
async function selecting(count: number) {
  const [times, calls, heard, renders]: number[][] = [[], [], [], []];
  for (let step = 0; step < count; step++) {
    const { tabs, current: selected } = current();
    // Across the list, never the tab already selected.
    let tab = tabs[Math.floor(((step * 7919) % count) * (tabs.length / count))];
    if (tab.id === selected?.id) tab = tabs[(tabs.indexOf(tab) + 1) % tabs.length];
    const start = performance.now();
    await browser.activate(tab.id);
    calls.push(performance.now() - start);
    await until((state) => state.current?.id === tab.id, 5000);
    // The tab is selected only once the app says so, in a message.
    const shown = lastHeardAt() ?? performance.now();
    await framePainted();
    const painted = performance.now();
    times.push(painted - start);
    heard.push(shown - start);
    renders.push(painted - shown);
    await sleep(100);
  }
  return { ...stats(times), call: stats(calls), heard: stats(heard), render: stats(renders) };
}

/** Scrolls the tab list from top to bottom over `ms`, counting the frames that came late. */
async function scrolling(ms: number, interval: number) {
  const list = document.querySelector<HTMLElement>(`[${TAB_LIST_MARK}]`);
  if (!list) throw new Error("There is no tab list to scroll.");
  list.scrollTop = 0;
  await framePainted();
  const distance = list.scrollHeight - list.clientHeight;
  const start = performance.now();
  return countFrames(sleep(ms), interval, (now) => (list.scrollTop = (distance * Math.min(now - start, ms)) / ms));
}
