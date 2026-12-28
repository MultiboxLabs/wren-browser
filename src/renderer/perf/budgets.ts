// The sidebar's performance budget: what a run (run.tsx) measures, and how
// much of each it may take. scripts/perf.ts checks a run's results against
// these; the page and the script share this file.

/** Milliseconds, over a scenario's samples. */
export type Stats = { count: number; p50: number; p95: number; max: number };

/**
 * A long animation frame's length, the longest of a scenario's: Chromium
 * reports frames of 50 ms or more, so 0 is none.
 */
type Frames = { longestFrame: number };

export type PerfResults = {
  tabs: number;
  /** The display's refresh rate, in Hz, as the page's frames come. */
  refreshRate: number;
  /** Opening the tabs, one after another. */
  open: Frames & { seconds: number };
  /**
   * The app's word on the tabs or a favicon, while the tabs' titles change:
   * `work` is the page's from rendering to the commit, `latency` from the
   * message to the commit, and `bytes` the size of a message of tabs, as
   * the app counts them. `messages` is how many messages of tabs came, in
   * how many `batches` of Chromium's changes, and `commits` how many times
   * the window's tabs committed.
   */
  updates: Frames & {
    perSecond: number;
    work: Stats;
    latency: Stats;
    bytes: Stats;
    messages: number;
    batches: number;
    commits: number;
  };
  /** A call that does nothing, from the page to the app and back, before the tabs open and while their titles change. */
  channel: { idle: Stats; busy: Stats };
  /**
   * From switching to a tab to the frame that shows it selected, and where
   * that goes: `call` until the app answers, `heard` until the page hears
   * the tabs with the new one active, both from the switch, and `render`
   * from then to the frame.
   */
  select: Frames & Stats & { call: Stats; heard: Stats; render: Stats };
  /** Scrolling the list from top to bottom. */
  scroll: Frames & FramesDrawn;
  /** The scenes run with the window's tabs still (still-scenes.ts); null in a run without them. */
  still: StillResults | null;
  /** The scenes run with all the tabs open (busy-scenes.ts); null in a run without them. */
  busy: BusyResults | null;
  /** The page's JavaScript heap after opening the tabs, if Chromium says. */
  heapMB: number | null;
};

/**
 * The frames the page drew during a scene, how many it missed, and how long
 * each took of its main thread (`work`): from when the display asked for the
 * frame until its script, style, layout and painting were done. It rises long
 * before a frame is missed.
 */
export type FramesDrawn = { frames: number; dropped: number; work: Stats };

/**
 * The scenes that need all the run's tabs open: gliding to another space and
 * back, opening the omnibox and typing in it, each from the press to its
 * frame, pinned pages whose titles keep changing, and closing tabs.
 */
export type BusyResults = {
  glide: FramesDrawn;
  omnibox: { open: Stats; type: Stats };
  pinned: FramesDrawn;
  close: FramesDrawn;
};

/**
 * The scenes that need the window's tabs still: gliding to another space
 * and back, the docked sidebar hidden and kept, the hidden one floating out
 * and away, a split's divider dragged to and fro, with what the app sent
 * the page of its tabs meanwhile, and a page loading in front.
 */
export type StillResults = {
  /** The window left alone: the animations running on its page, which should be none. */
  idle: { animations: string[] };
  glide: FramesDrawn;
  dock: FramesDrawn;
  float: FramesDrawn;
  divider: FramesDrawn & { messages: number; kilobytes: number };
  loading: FramesDrawn;
};

/** How much a run may take of one thing: `max` is a number, or worked out from the run, as a frame's length is. */
export type Budget = {
  label: string;
  /** None for a count. */
  unit?: "ms" | "%";
  max: number | ((results: PerfResults) => number);
  /** Null in a run without the scene it is measured in. */
  value: (results: PerfResults) => number | null;
};

/** How long a frame of the run's display is, in milliseconds. */
export const frameMs = (results: PerfResults) => 1000 / results.refreshRate;

export const budgets: Budget[] = [
  {
    label: "Selecting a tab, to its frame (p95)",
    unit: "ms",
    // Until the page hears the app's answer, then two frames of the display:
    // one the page draws in, and the one that shows it. A number of
    // milliseconds would be too loose for a slow display, and one a fast
    // display could meet none could.
    max: (results) => results.select.heard.p95 + 2 * frameMs(results),
    value: (results) => results.select.p95
  },
  {
    label: "Work per update from the app (p95)",
    unit: "ms",
    // Each row reads its own tab from the store, so a change draws one row,
    // in under 1 ms: any more, and the whole list is drawn for it again.
    max: 3,
    value: (results) => results.updates.work.p95
  },
  {
    label: "Work per frame while gliding between spaces, with every tab open (p95)",
    unit: "ms",
    // Half a frame at 60 Hz, and a whole one at 120. Twice as much is what it
    // takes as something every element inherits changes on each frame, which
    // styles the whole page again.
    max: 8,
    value: ({ busy }) => busy && busy.glide.work.p95
  },
  {
    label: "Opening the omnibox, to its frame (p50)",
    unit: "ms",
    // What it draws, then two frames of the display: one it is drawn in, and
    // the one that shows its list. A row for every tab, drawn at once, takes it
    // past this on a fast display.
    max: (results) => 6 + 2 * frameMs(results),
    value: ({ busy }) => busy && busy.omnibox.open.p50
  },
  {
    label: "Frames dropped while scrolling",
    unit: "%",
    max: 1,
    value: ({ scroll }) => (100 * scroll.dropped) / Math.max(1, scroll.frames + scroll.dropped)
  },
  {
    label: "Longest frame while opening the tabs",
    unit: "ms",
    max: 50,
    value: (results) => results.open.longestFrame
  },
  {
    label: "Animations running while the window is left alone",
    max: 0,
    value: (results) => results.still && results.still.idle.animations.length
  },
  {
    label: "Longest frame while in use",
    unit: "ms",
    max: 50,
    value: (results) => Math.max(results.updates.longestFrame, results.select.longestFrame, results.scroll.longestFrame)
  }
];
