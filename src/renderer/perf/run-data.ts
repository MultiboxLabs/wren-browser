// What a run's script and its page tell each other (scripts/run/page-run.ts).
// The app only carries it, as `RunData`, so its types are here, not in Rust.

import { perf, type ScreenFrame } from "@/ipc";
import type { PerfResults } from "./budgets";

/** The settings of the sidebar's performance run (scripts/perf.ts). */
export type PerfConfig = {
  run: "perf";
  /** How many tabs to open. */
  tabs: number;
  /** The script's server (scripts/run/test-site.ts): a tab's page is `${url}/tab/<n>`. */
  url: string;
  /** How long to watch the titles change. */
  seconds: number;
  /** Runs the still scenes or the busy ones, and not the others; null for both. */
  only: "still" | "busy" | null;
  /** Opens the tabs, then leaves the window to the user and reports slow frames as they come. */
  manual: boolean;
  /** The port of DevTools' protocol, for a run that records a trace (scripts/run/trace.ts). */
  devtoolsPort?: number;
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

/** The settings of a run that opens one of the website's screenshots (scripts/shots.ts). */
export type ShotConfig = {
  run: "shot";
  /** The shot, by its name in src/renderer/e2e/shots/catalog.ts. */
  shot: string;
  /** The window's size, in points. */
  size: [width: number, height: number];
  /** The room for its windows on the display it is taken on, which may not be the one they open on. */
  room: ScreenFrame;
  /** The port of DevTools' protocol, by which the script sees into the tabs' pages. */
  devtoolsPort: number;
  /** The run's profiles get the ad blocker. */
  blockAds: true;
};

/** The settings of a run the page drives (scripts/run/page-run.ts): which it is, and what it takes. */
export type RunConfig = PerfConfig | E2EConfig | ShotConfig;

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
  /** Pages of a shot to be made still, by their addresses: the script answers with `SETTLED_EVENT` on the window. */
  | { kind: "settle"; urls: string[] }
  /** Pages of a shot whose media should start playing: the script answers with `PLAYED_EVENT` on the window. */
  | { kind: "play"; urls: string[] }
  /** Everything of the shot has loaded, behind the other windows: the script answers with `TURN_EVENT` once Wren is in front. */
  | { kind: "prepared" }
  /** The shot is as it is to be captured. */
  | { kind: "ready" }
  | { kind: "failed"; error: string };

/** The settings of the run this is; null outside one. */
export const runConfig = () => perf.config() as Promise<RunConfig | null>;

/** Adds a line to the run's output. */
export const report = (entry: PerfEntry) => perf.report(entry);
