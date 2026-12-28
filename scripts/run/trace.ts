// Records Chromium's trace over the performance run's scenes, by the DevTools
// port the app opens for a run with --trace (src/main/testing/mod.rs), and reports
// where the time went in each scene the page marked: on the interface's
// main thread, by what it did and by the functions its script ran
// (cpu-profile.ts), and on the main process's main thread, by what ran there.
// perf.ts starts and stops it by the page's marks.

import { samplesOf, timeByFunction } from "./cpu-profile";
import { scenesOf } from "./scenes";

/** An event of Chromium's trace, as its JSON format gives one. */
export type TraceEvent = {
  name: string;
  cat: string;
  ph: string;
  ts: number;
  dur?: number;
  pid: number;
  tid: number;
  /** What ties events together, as the chunks of a CPU profile to its start (cpu-profile.ts). */
  id?: string;
  args?: Record<string, unknown> & { data?: Record<string, unknown> };
};

// What the trace records: the page's own work and marks, every task of
// every thread, which names the function that posted it, and V8's samples
// of what script ran.
const CATEGORIES = ["devtools.timeline", "blink.user_timing", "toplevel", "disabled-by-default-v8.cpu_profiler"];

/** How much Chromium may record, in KB: a run with 200 tabs fills its default, after which it records no more. */
const BUFFER_KB = 1_000_000;

/** How many functions the report names for each scene, by their own time and by all they called. */
const FUNCTIONS = 10;

// What the interface's main thread did, by the names Chromium gives it, in
// the order the report lists them: its tasks in all, then what of them was
// script, style, layout, painting and the frame's other steps.
const INTERFACE_WORK = [
  "RunTask",
  "FunctionCall",
  "EvaluateScript",
  "FireAnimationFrame",
  "UpdateLayoutTree",
  "Layout",
  "PrePaint",
  "Paint",
  "Layerize",
  "HitTest"
];

/**
 * Starts recording Chromium's trace by its DevTools port `port`, and
 * answers what stops it, which answers the trace's events.
 */
export async function startTrace(port: number) {
  const version = (await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()) as {
    webSocketDebuggerUrl: string;
  };
  const socket = new WebSocket(version.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  const events: TraceEvent[] = [];
  let complete: () => void = () => {};
  const completed = new Promise<void>((resolve) => (complete = resolve));
  socket.onmessage = (message) => {
    const { method, params, error } = JSON.parse(String(message.data));
    // A chunk can hold more events than a call takes arguments.
    if (method === "Tracing.dataCollected") for (const event of params.value) events.push(event);
    if (method === "Tracing.tracingComplete") complete();
    if (error) console.error(`DevTools: ${error.message}`);
  };
  let id = 0;
  const send = (method: string, params: object = {}) => socket.send(JSON.stringify({ id: ++id, method, params }));
  send("Tracing.start", {
    traceConfig: { includedCategories: CATEGORIES, traceBufferSizeInKb: BUFFER_KB },
    transferMode: "ReportEvents"
  });
  return {
    /** Stops recording, and answers the events, or those that came within a minute. The app must run until then. */
    async stop() {
      send("Tracing.end");
      const late = new Promise<void>((resolve) => setTimeout(resolve, 60_000));
      await Promise.race([completed, late]);
      socket.close();
      return events;
    }
  };
}

/** Prints, for each scene the page marked in `recorded`, where the interface's and the main process's main threads spent their time. */
export function reportTrace(recorded: TraceEvent[]) {
  const events = completed(recorded);
  const marks = new Map<string, TraceEvent>();
  for (const event of events) {
    if (event.cat.includes("blink.user_timing") && /:(start|end)$/.test(event.name)) marks.set(event.name, event);
  }
  const first = marks.values().next().value;
  if (!first) {
    console.log("\nThe trace has none of the page's marks.");
    return;
  }
  // The page marks the scenes on its main thread.
  const page = { pid: first.pid, tid: first.tid };
  const browser = mainProcessThread(events);
  const samples = samplesOf(recorded, page);

  console.log("\nThe trace, in ms a second of each scene");
  for (const { scene, start, end } of scenesOf(marks)) {
    const seconds = (end.ts - start.ts) / 1e6;
    const perSecond = (ms: number) => (ms / seconds).toFixed(0);
    const within = (event: TraceEvent, thread: Thread) =>
      event.ph === "X" &&
      event.pid === thread.pid &&
      event.tid === thread.tid &&
      event.ts >= start.ts &&
      event.ts <= end.ts;

    const work = interfaceWork(events.filter((event) => within(event, page))).map(
      ({ name, ms, count, restyled }) => `${name} ${perSecond(ms)} (${count}${restyled})`
    );
    console.log(`  ${scene}: ${work.join("; ") || "nothing"}`);

    if (samples) {
      const { self, total } = timeByFunction(samples, start.ts, end.ts, FUNCTIONS);
      const listed = (times: [string, number][]) =>
        times.map(([name, ms]) => `      ${ms.toFixed(0).padStart(6)} ms  ${name}`).join("\n");
      if (self.length) {
        console.log(`    script, in each function itself:\n${listed(self)}`);
        console.log(`    script, in each function and what it called:\n${listed(total)}`);
      }
    }

    if (!browser) continue;
    const busiest = postedTasks(events.filter((event) => within(event, browser))).slice(0, 5);
    if (busiest.length) {
      console.log(`    main process: ${busiest.map(([from, ms]) => `${from} ${perSecond(ms)}`).join("; ")}`);
    }
  }
}

type Thread = { pid: number; tid: number };

// What the interface's main thread did in `events`, its own, by
// `INTERFACE_WORK`'s names in their order: the time, how many times, and
// for a restyle, how many elements each touched.
function interfaceWork(events: TraceEvent[]) {
  const work = new Map<string, { ms: number; count: number; elements: number }>();
  for (const event of events) {
    if (!INTERFACE_WORK.includes(event.name)) continue;
    const kept = work.get(event.name) ?? { ms: 0, count: 0, elements: 0 };
    kept.ms += (event.dur ?? 0) / 1000;
    kept.count++;
    kept.elements += elementsOf(event);
    work.set(event.name, kept);
  }
  return INTERFACE_WORK.filter((name) => work.has(name)).map((name) => {
    const { ms, count, elements } = work.get(name)!;
    return { name, ms, count, restyled: elements ? `, ${Math.round(elements / count)} elements each` : "" };
  });
}

// The main process's tasks in `events`, its main thread's, by the function
// or the file that posted them, and the time they took, longest first.
function postedTasks(events: TraceEvent[]): [string, number][] {
  const tasks = new Map<string, number>();
  for (const event of events) {
    const from = event.args?.src_func ?? event.args?.src_file;
    if (!from) continue;
    tasks.set(String(from), (tasks.get(String(from)) ?? 0) + (event.dur ?? 0) / 1000);
  }
  return [...tasks].sort((a, b) => b[1] - a[1]);
}

// The main process's main thread, by the names Chromium gives its process
// and thread.
function mainProcessThread(events: TraceEvent[]): Thread | null {
  const browserPid = events.find(
    (event) => event.ph === "M" && event.name === "process_name" && event.args?.name === "Browser"
  )?.pid;
  const thread = events.find(
    (event) =>
      event.ph === "M" &&
      event.pid === browserPid &&
      event.name === "thread_name" &&
      event.args?.name === "CrBrowserMain"
  );
  return thread ? { pid: thread.pid, tid: thread.tid } : null;
}

// How many elements a style update touched, where Chromium says.
function elementsOf(event: TraceEvent): number {
  const count = event.args?.elementCount ?? event.args?.data?.elementCount;
  return typeof count === "number" ? count : 0;
}

// `events` with each begin and end on a thread made one complete event, as
// Chromium records some, the end's arguments with the begin's.
function completed(events: TraceEvent[]): TraceEvent[] {
  const open = new Map<string, TraceEvent[]>();
  const all: TraceEvent[] = [];
  for (const event of events) {
    const thread = `${event.pid}:${event.tid}`;
    if (event.ph === "B") {
      const stack = open.get(thread) ?? [];
      stack.push(event);
      open.set(thread, stack);
    } else if (event.ph === "E") {
      const begun = open.get(thread)?.pop();
      if (begun) {
        all.push({ ...begun, ph: "X", dur: event.ts - begun.ts, args: { ...begun.args, ...event.args } });
      }
    } else all.push(event);
  }
  return all;
}
