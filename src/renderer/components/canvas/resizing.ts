// How a page of the canvas takes a new width: its card opens or closes to it, and
// those after it in its row move along, as its row glides to show the whole of it.
//
// Chromium would lay the page out again for each frame of its own size, so it has
// one size all the while, the wider of the two, and its card cuts it off
// (`Resize.page`, `heldPage` in layout.ts). A page that widens is laid out once
// before its card moves, which waits for it to have drawn (`useHeldPage`), and one
// that narrows once after.

import { animate, type MotionValue, motionValue } from "motion/react";
import { type RefObject, useEffect, useEffectEvent, useState } from "react";
import { EASE_OUT, prefersReducedMotion } from "@/utils/motion";
import type { Row } from "./layout";

/**
 * How a card takes its width, in seconds, and its row glides meanwhile: alike, so
 * that the edge of a card at the canvas's side stays there. Over almost at once, as
 * a key held to it resizes a page again and again.
 */
export const RESIZE = { duration: 0.14, ease: EASE_OUT } as const;

/** The longest a card waits for its page to draw, in milliseconds: a slow one shows its colour where it widens. */
const DRAWN_WAIT = 60;

/** A page taking a new width. */
export type Resize = {
  tab: number;
  /** How much wider its card was than it will be; below 0, narrower. */
  extra: number;
  /** The page's own width, until its card is there. */
  page: number;
};

/** A resize under way: `left` is how much of `extra` is left, from 1 to 0. */
export type Resizing = Resize & { left: MotionValue<number> };

/** Whether both are one row, with the same tabs. */
const sameTabs = (a: Row | null, b: Row | null) => a?.id === b?.id && String(a?.tabs) === String(b?.tabs);

/** The resizes that take a row from `was` to `now`, over those already under way. Tabs that come or go resize others at once. */
export function resizesOf(was: Row, now: Row, under: readonly (Resize & { left: number })[]): Resize[] {
  if (!sameTabs(was, now)) return [];
  return now.tabs.flatMap((tab, at): Resize[] => {
    const [from, to] = [was.widths[at], now.widths[at]];
    if (from === to) return [];
    const before = under.find((each) => each.tab === tab);
    const card = from + (before ? before.extra * before.left : 0);
    return [{ tab, extra: card - to, page: Math.max(card, to, before?.page ?? 0) }];
  });
}

/** The pages of `row`, the one that shows, that are taking a new width. */
export function useResizing(row: Row | null) {
  const [seen, setSeen] = useState(row);
  const [resizing, setResizing] = useState<readonly Resizing[]>([]);
  const [waiting, setWaiting] = useState<readonly Resizing[]>([]);

  // Worked out as it is drawn, so that no page has its new width for a frame first.
  let [now, still] = [resizing, waiting];
  if (seen !== row) {
    setSeen(row);
    if (!seen || !row || !sameTabs(seen, row) || prefersReducedMotion()) [now, still] = [[], []];
    else {
      const under = resizing.map((each) => ({ ...each, left: each.left.get() }));
      const come = resizesOf(seen, row, under).map((each) => ({ ...each, left: motionValue(1) }));
      const goOn = (each: Resizing) => !come.some(({ tab }) => tab === each.tab);
      if (come.length > 0)
        [now, still] = [
          [...resizing.filter(goOn), ...come],
          [...waiting.filter(goOn), ...come]
        ];
    }
    if (now !== resizing) setResizing(now);
    if (still !== waiting) setWaiting(still);
  }

  return {
    resizing: now,
    /** A card has yet to move, as its page has not drawn. */
    waiting: still.length > 0,
    /** A tab's page has drawn, and its card moves. Answers whether one waited for it. */
    begin: (tab: number) => {
      const each = still.find((each) => each.tab === tab);
      if (!each) return false;
      setWaiting((waiting) => waiting.filter((other) => other !== each));
      const done = () => setResizing((resizing) => resizing.filter((other) => other !== each));
      void animate(each.left, 0, { ...RESIZE, onComplete: done });
      return true;
    }
  };
}

/** Says, by `onDrawn`, that the page in `slot` has drawn at the width a resize holds it at. */
export function useHeldPage(slot: RefObject<HTMLElement | null>, resize: Resize | undefined, onDrawn: () => void) {
  const drawn = useEffectEvent(onDrawn);
  useEffect(() => {
    const view = resize && slot.current?.querySelector("wren-view");
    if (!view) return;
    let over = false;
    const once = () => {
      if (!over) drawn();
      over = true;
    };
    const timer = setTimeout(once, DRAWN_WAIT);
    // Laid out now, so the size it waits for is the new one.
    view.getBoundingClientRect();
    view.whenDrawn().then(once, once);
    return () => {
      over = true;
      clearTimeout(timer);
    };
  }, [slot, resize]);
}
