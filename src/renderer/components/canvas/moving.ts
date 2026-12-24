// How a page goes to its new place along its row, as its tab is moved there: it
// slides, over those it passes, which slide the other way. A page moved to
// another row is there at once, and the canvas slides to that (slide.ts).

import { type MotionValue, motionValue } from "motion/react";
import { useState } from "react";
import { prefersReducedMotion } from "@/utils/motion";
import type { Row } from "./layout";
import { RESIZE } from "./resizing";
import { useRunOut } from "./run-out";

/** A page on its way: `by` is how far past its place it set off from, and the active one goes `over` those it passes. */
export type Move = { tab: number; by: number; over: boolean };

/** A move under way: `left` is how much of `by` is left, from 1 to 0. */
export type Moving = Move & { left: MotionValue<number> };

const inOrder = (tabs: readonly number[]) => String(tabs.toSorted((a, b) => a - b));

/** The moves that take a row from `was` to `now`, with `shown` active, over those under way: none unless it has the same tabs in another order. */
export function movesOf(was: Row, now: Row, shown: number | null, under: readonly (Move & { left: number })[]): Move[] {
  if (was.id !== now.id || String(was.tabs) === String(now.tabs) || inOrder(was.tabs) !== inOrder(now.tabs)) return [];
  return now.tabs.flatMap((tab, at) => {
    const before = under.find((each) => each.tab === tab);
    const from = was.starts[was.tabs.indexOf(tab)] + (before ? before.by * before.left : 0);
    const by = from - now.starts[at];
    return by === 0 ? [] : [{ tab, by, over: tab === shown }];
  });
}

/** The pages of `row`, the one that shows, that are on their way along it. `shown` is the active one. */
export function useMoving(row: Row | null, shown: number | null): readonly Moving[] {
  const [seen, setSeen] = useState(row);
  const [moving, setMoving] = useState<readonly Moving[]>([]);

  // Worked out as it is drawn, so that no page is in its new place for a frame first.
  let now = moving;
  if (seen !== row) {
    setSeen(row);
    const under = moving.map((each) => ({ ...each, left: each.left.get() }));
    const moves = seen && row && !prefersReducedMotion() ? movesOf(seen, row, shown, under) : [];
    if (moves.length > 0) now = moves.map((each) => ({ ...each, left: motionValue(1) }));
    // As its tabs come, go or are resized, those still on their way are there.
    else if (moving.length > 0 && String(seen?.starts) !== String(row?.starts)) now = [];
    if (now !== moving) setMoving(now);
  }
  useRunOut(moving, RESIZE, (each) => setMoving((moving) => moving.filter((other) => other !== each)));
  return now;
}
