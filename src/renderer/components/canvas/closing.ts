// How a page leaves the canvas as its tab closes: it is squeezed to nothing
// sideways, and those after it in its row slide in by as much. Tabs close all
// day, so it is over almost at once.
//
// The page is gone as its tab is, so what is squeezed is a picture of its last
// frame, which its <wren-view> gives as it closes (peek/closing.ts), a little
// after the app says the tab has gone. Until it comes, the canvas is held as it
// was (`shown`), with the element holding the frame. Then the canvas is as it
// now is, and the closed page's slot, kept a moment longer, leaves it (`exits`).
//
// Only transforms and places change on the way, never the size of a page that
// stays, which Chromium would lay out again each frame. Where closing one gives
// another more room, that takes it at once, under the page that leaves.

import { animate, type MotionValue, motionValue } from "motion/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useWindowTabIds } from "@/state/browser";
import type { TabRow } from "@/state/rows";
import { EASE_OUT, prefersReducedMotion } from "@/utils/motion";
import { layOut, type Sight } from "./layout";

/** In seconds. */
const SQUEEZE = { duration: 0.14, ease: EASE_OUT } as const;

/** The longest the canvas is held for a picture, in milliseconds: a tab moved to another window gives none. */
const PICTURE_WAIT = 300;

/** What a canvas shows: a space's rows, scrolled to one's tab. */
export type Shown = { space: number | null; rows: TabRow[]; tab: number | null };

/** A page on its way out. */
export type Exit = {
  tab: number;
  /** The row it leaves; null if that has gone with it, and it leaves from where it was on the canvas. */
  row: string | null;
  /** How many of the row's tabs that stay are before it. */
  before: number;
  /** Where it was: in its row, or with none, on the canvas. */
  start: number;
  width: number;
  /** Those after it in the row slide in as it goes. Otherwise it goes over them, as they are already where they will be. */
  closesUp: boolean;
  /** The side it is squeezed toward. */
  toward: "left" | "right" | "center";
};

/** How the tabs `closed` leave a row that was `was`, scrolled to `scroll`, and is `now`, if it is still there. */
export function exitsOf(was: TabRow, now: TabRow | undefined, closed: readonly number[], scroll: number): Exit[] {
  const [from, to] = [layOut(was, 0), now && layOut(now, 0)];
  const staying = was.tabs.filter((tab) => now?.tabs.includes(tab));
  const widthIn = (row: typeof from, tab: number) => row.widths[row.tabs.indexOf(tab)];
  const resized = to !== undefined && staying.some((tab) => widthIn(from, tab) !== widthIn(to, tab));
  return was.tabs.flatMap((tab, at): Exit[] => {
    if (!closed.includes(tab)) return [];
    const before = was.tabs.slice(0, at).filter((each) => staying.includes(each)).length;
    const [start, width] = [from.starts[at], from.widths[at]];
    if (!now) return [{ tab, row: null, before, start: start - scroll, width, closesUp: false, toward: "center" }];
    const toward = resized && before > 0 ? "right" : "left";
    return [{ tab, row: now.id, before, start, width, closesUp: !resized, toward }];
  });
}

const rowShown = ({ rows, tab }: Shown) => rows.find(({ tabs }) => tab !== null && tabs.includes(tab));

/** The canvas as it was, and the tabs closed since. */
type Held = { was: Shown; closed: number[] };

/** An exit under way: `left` is how much of its width is left, from 1 to 0. */
export type Leaving = Exit & { left: MotionValue<number> };

/**
 * `live` as the canvas shows it, and the pages on their way out of it. `sight` is
 * what of its row is in sight, as only those pages are seen to leave, and
 * `scrollOf` how far a row is scrolled.
 */
export function useClosing(live: Shown, sight: Sight, scrollOf: (row: string) => number) {
  const open = useWindowTabIds();
  const [seen, setSeen] = useState(live);
  const [held, setHeld] = useState<Held | null>(null);
  const [pictured, setPictured] = useState<readonly number[]>([]);
  const [leaving, setLeaving] = useState<readonly Leaving[]>([]);

  // Worked out as it is drawn, not after, so that the closed page is never gone
  // for a frame, nor is another row gone to and come back from. In a window with
  // a sidebar, nothing shows, and nothing is kept.
  let [holding, going] = [held, leaving];
  const changed = seen.rows !== live.rows || seen.tab !== live.tab || seen.space !== live.space;
  if (changed && (live.tab !== null || seen.tab !== null)) {
    setSeen(live);
    const was = held?.was ?? seen;
    if (live.space !== was.space) [holding, going] = [null, []];
    else if (!prefersReducedMotion()) {
      const inSight = rowShown(was)?.tabs.slice(sight.first, sight.last + 1) ?? [];
      const closed = inSight.filter((tab) => !open.includes(tab) && !held?.closed.includes(tab));
      if (closed.length > 0) holding = { was, closed: [...(held?.closed ?? []), ...closed] };
    }
  } else if (held?.closed.every((tab) => pictured.includes(tab))) {
    const { was, closed } = held;
    holding = null;
    setPictured(pictured.filter((tab) => !closed.includes(tab)));
    const row = rowShown(was);
    if (row) {
      const now = live.rows.find(({ id }) => id === row.id);
      const exits = exitsOf(row, now, closed, scrollOf(row.id));
      going = [...leaving, ...exits.map((exit) => ({ ...exit, left: motionValue(1) }))];
    }
  }
  if (holding !== held) setHeld(holding);
  if (going !== leaving) setLeaving(going);

  const picture = (...tabs: number[]) => setPictured((pictured) => [...new Set([...pictured, ...tabs])]);
  useEffect(() => {
    if (!held) return;
    const timer = setTimeout(() => picture(...held.closed), PICTURE_WAIT);
    return () => clearTimeout(timer);
  }, [held]);

  const started = useRef(new WeakSet<Leaving>());
  useLayoutEffect(() => {
    for (const each of leaving) {
      if (started.current.has(each)) continue;
      started.current.add(each);
      const gone = () => setLeaving((leaving) => leaving.filter((other) => other !== each));
      void animate(each.left, 0, { ...SQUEEZE, onComplete: gone });
    }
  }, [leaving]);

  return {
    shown: holding?.was ?? live,
    leaving: going,
    /** The closed tabs whose slots are still on the page. */
    kept: [...(holding?.closed ?? []), ...going.map(({ tab }) => tab)],
    /** A tab's picture has come, or none ever will. */
    pictured: (tab: number) => picture(tab)
  };
}
