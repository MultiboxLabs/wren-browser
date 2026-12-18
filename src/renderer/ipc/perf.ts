import type { PerfResults } from "@/perf/budgets";
import type { ItemRef, MenuChoice } from "./items";
import type { ItemsMenuOf, PerfChoose, PerfCounts, PerfOpenPeek } from "./types.generated";

// `RunConfig` and `PerfEntry` are relayed opaquely as `serde_json::Value` by
// `src/main/perf.rs` between the Bun runner scripts (`scripts/perf.ts`,
// `scripts/e2e.ts`) and `src/renderer/perf/` / `src/renderer/e2e/`, so they
// live on the TS side.

/** The settings of the sidebar's performance run (scripts/perf.ts). */
export type PerfConfig = {
  run: "perf";
  /** How many tabs to open. */
  tabs: number;
  /** The script's server: a tab's page is `${url}/tab/<n>`. */
  url: string;
  /** How long to watch the titles change. */
  seconds: number;
  /** Opens the tabs, then leaves the window to the user and reports slow frames as they come. */
  manual: boolean;
  /** The port of DevTools' protocol, for a run that records a trace (scripts/trace.ts). */
  tracePort?: number;
};

/** The settings of an end-to-end test run (scripts/e2e.ts). */
export type E2EConfig = {
  run: "e2e";
  /** The script's primary server, as `PerfConfig.url`. */
  url: string;
  /** A second local origin on another port, for cross-origin flows such as peeks. */
  otherOrigin: string;
  /** The scenarios to run, in order. */
  scenarios: string[];
};

/** The settings of a run the page drives (scripts/page-run.ts): which it is, and what it takes. */
export type RunConfig = PerfConfig | E2EConfig;

/** What the page has been sent of its tabs since it last asked. */
export type { PerfCounts };

/** What the page reports, each a line of the run's output. */
export type PerfEntry =
  | { kind: "results"; results: PerfResults }
  /** A slow interaction or frame, in a manual run. */
  | { kind: "slow"; what: string; ms: number }
  /** A scene of the run starts or ends (`<scene>:start`, `<scene>:end`): the script reads what the app's processes use then. */
  | { kind: "mark"; name: string }
  /** What React rendered during a scene, by component, in a run built with --renders. */
  | { kind: "renders"; scene: string; counts: Record<string, number> }
  /**
   * One check of an E2E scenario, by its scenario, scene and step name: what
   * went wrong with it, or null, and the checks after it in its scene, which
   * were then not tried. `known` is why it went wrong, for a check marked as
   * failing until a change to come (`Step.fails`).
   */
  | {
      kind: "e2e";
      scenario: string;
      scene: string;
      name: string;
      wrong: string | null;
      known: string | null;
      untried: string[];
    }
  | { kind: "failed"; error: string };

export const perf = {
  /** Null outside a run. */
  config: () => wren.invoke<RunConfig | null>("perf.config"),
  report: (entry: PerfEntry) => wren.invoke<null>("perf.report", entry),
  /** Answers at once, to time the channel by. */
  ping: () => wren.invoke<null>("perf.ping"),
  /** What the page has been sent since the last call, which starts the counts again. */
  counts: () => wren.invoke<PerfCounts>("perf.counts"),
  /** Puts tabs of the window's list in a new group, as the tab's menu does, which no drag can. Only in a run. */
  group: (tabs: number[]) => wren.invoke<null>("perf.group", tabs),
  /**
   * What an item's menu holds, without showing it: its items' labels, with
   * " | " for each line between them, a disabled one in brackets, and a
   * submenu's label followed by ">". `marked` is as `items.menu` takes it.
   * Only in a run.
   */
  menu: (item: ItemRef, side: number, marked: ItemRef[] = []) =>
    wren.invoke<string>("perf.menu", { item, side, marked } satisfies ItemsMenuOf),
  /** Does what the item of a label would, chosen from an item's menu (`items.menu`). Only in a run. */
  choose: (item: ItemRef, side: number, label: string, marked: ItemRef[] = []) =>
    wren.invoke<MenuChoice>("perf.choose", { item, side, label, marked } satisfies PerfChoose),
  /** Reopens what the window's space closed last, as Reopen Closed Tab does, which no call of the page's does. Only in a run. */
  reopenClosedTab: () => wren.invoke<null>("perf.reopenClosedTab"),
  /** Moves the tab in front one place up (-1) or down (1), as Move Tab Up and Move Tab Down do, which no call of the page's does. Only in a run. */
  moveTab: (by: -1 | 1) => wren.invoke<null>("perf.moveTab", by),
  /** The addresses of the window's tabs that are closing for a pin that has gone, which no sidebar draws until they have. Only in a run. */
  leaving: () => wren.invoke<string[]>("perf.leaving"),
  /** Tells the page the pointer is over the sidebar or the window's left edge, or not, as the app does as it moves. Only in a run. */
  hover: (over: boolean) => wren.invoke<null>("perf.hover", over),
  /** Opens Chromium's find bar on the active tab, as Edit ▸ Find (⌘F) does. Only in a run. */
  openFind: () => wren.invoke<null>("perf.openFind"),
  /** Opens `url` in a peek in front of tab `behind`, as Development's Open Peek Tab does. Only in a run. */
  openPeek: (behind: number, url: string) => wren.invoke<null>("perf.openPeek", { behind, url } satisfies PerfOpenPeek),
  /** Ends the run: the app quits. */
  done: () => wren.invoke<null>("perf.done")
};
