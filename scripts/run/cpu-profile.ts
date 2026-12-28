// Reads V8's CPU profile from Chromium's trace (trace.ts): the samples of
// what a thread's script was running, taken a fraction of a millisecond
// apart, which say which functions its time went to. Chromium records them
// as a "Profile" event, with when sampling started, and "ProfileChunk"
// events, each with more of the call tree's nodes, the node each sample was
// in, and the time from the sample before.

import type { TraceEvent } from "./trace";

/**
 * A node of the call tree: the function it is in, and the node that called
 * it. What runs outside any script, as the garbage collector, has no
 * address or line.
 */
type CallNode = {
  id: number;
  parent?: number;
  callFrame: { functionName?: string; url?: string; lineNumber?: number };
};

type Chunk = { cpuProfile?: { nodes?: CallNode[]; samples?: number[] }; timeDeltas?: number[] };

/** A thread's samples: when each was taken, in the trace's microseconds, and the node it was in. */
export type Samples = { times: number[]; nodes: number[]; tree: Map<number, CallNode> };

/** What V8 names time no script ran in, which is not counted. */
const NOT_SCRIPT = new Set(["(idle)", "(root)", "(program)"]);

/**
 * The samples of the thread `thread` in `events`, or of the profile of its
 * process with the most, as Chromium may record a profile's chunks on a
 * thread of their own; null if none was recorded.
 */
export function samplesOf(events: TraceEvent[], thread: { pid: number; tid: number }): Samples | null {
  const started = new Map<string, TraceEvent>();
  const chunks = new Map<string, Chunk[]>();
  for (const event of events) {
    if (event.pid !== thread.pid || event.id === undefined) continue;
    if (event.name === "Profile") started.set(event.id, event);
    if (event.name === "ProfileChunk") {
      const profile = chunks.get(event.id) ?? [];
      profile.push(event.args?.data as Chunk);
      chunks.set(event.id, profile);
    }
  }
  const profiles = [...started].map(([id, start]) => ({ start, samples: read(start, chunks.get(id) ?? []) }));
  const own = profiles.find(({ start }) => start.tid === thread.tid);
  const most = profiles.sort((a, b) => b.samples.times.length - a.samples.times.length)[0];
  return (own ?? most)?.samples ?? null;
}

// The samples of the profile that `start` starts, from its `chunks`.
function read(start: TraceEvent, chunks: Chunk[]): Samples {
  const tree = new Map<number, CallNode>();
  const times: number[] = [];
  const nodes: number[] = [];
  let at = Number(start.args?.data?.startTime ?? start.ts);
  for (const chunk of chunks) {
    for (const node of chunk.cpuProfile?.nodes ?? []) tree.set(node.id, node);
    const samples = chunk.cpuProfile?.samples ?? [];
    const deltas = chunk.timeDeltas ?? [];
    samples.forEach((node, index) => {
      at += deltas[index] ?? 0;
      times.push(at);
      nodes.push(node);
    });
  }
  return { times, nodes, tree };
}

/** A function as the report names it: its name, and its file and line. */
function nameOf({ functionName, url, lineNumber }: CallNode["callFrame"]) {
  const file = url?.split("/").pop();
  const line = lineNumber === undefined || lineNumber < 0 ? "" : `:${lineNumber + 1}`;
  return `${functionName || "(anonymous)"}${file ? ` ${file}${line}` : ""}`;
}

/**
 * Where the script's time went between `from` and `to`, by function, in
 * milliseconds: in each function itself (`self`), and in it and what it
 * called (`total`), each the `top` longest.
 */
export function timeByFunction(samples: Samples, from: number, to: number, top: number) {
  const self = new Map<string, number>();
  const total = new Map<string, number>();
  const { times, nodes, tree } = samples;
  for (let index = 0; index < times.length - 1; index++) {
    if (times[index] < from || times[index] > to) continue;
    // A sample stands for the time until the next.
    const ms = (times[index + 1] - times[index]) / 1000;
    let node = tree.get(nodes[index]);
    if (!node || NOT_SCRIPT.has(node.callFrame.functionName ?? "")) continue;
    const own = nameOf(node.callFrame);
    self.set(own, (self.get(own) ?? 0) + ms);
    // Each function on the stack once, however often it recurs.
    const seen = new Set<string>();
    while (node) {
      const name = nameOf(node.callFrame);
      if (!NOT_SCRIPT.has(node.callFrame.functionName ?? "") && !seen.has(name)) {
        seen.add(name);
        total.set(name, (total.get(name) ?? 0) + ms);
      }
      node = node.parent === undefined ? undefined : tree.get(node.parent);
    }
  }
  const longest = (times: Map<string, number>) => [...times].sort((a, b) => b[1] - a[1]).slice(0, top);
  return { self: longest(self), total: longest(total) };
}
