// How the canvas slides from row to row, up or down to the one that shows, past
// those between (canvas.ts). It slides only as another row is gone to. A row
// that takes the place of the one that showed, as when that closes, is simply
// there, and so is another space's; and as rows come or go above, the row that
// shows stays where it is.

import { animate, type MotionValue, useMotionValue } from "motion/react";
import { useLayoutEffect, useState } from "react";
import { prefersReducedMotion } from "@/utils/motion";
import type { Row } from "./layout";

const spring = { type: "spring", visualDuration: 0.3, bounce: 0 } as const;

/** Rows from the first of these to the last. */
export type Span = { first: number; last: number };

/** Where the canvas is: at a space's row, having come `by` rows further than it was as rows came or went, and past `span` on its way. */
export type Stop = { space: number | null; id: string; at: number; by: number; span: Span | null };

/**
 * Where the canvas goes as `row` shows, from where it was last (`was`), with the
 * rows as they are now.
 */
export function nextStop(was: Stop | null, space: number | null, row: Row, rows: readonly Row[]): Stop {
  const stop = { space, id: row.id, at: row.at, by: 0, span: null };
  if (!was || was.space !== space) return stop;
  // The row that showed may have moved, or gone, and one be in its place.
  const from = rows.find(({ id }) => id === was.id)?.at ?? was.at;
  const by = from - was.at;
  const passed = was.span ? [was.span.first + by, was.span.last + by] : [];
  // Still on its way, it goes on past the rows it was among.
  if (from === row.at && !was.span) return { ...stop, by };
  const ends = [from, row.at, ...passed];
  return { ...stop, by, span: { first: Math.max(0, Math.min(...ends)), last: Math.max(...ends) } };
}

/** Which row the canvas is at, as it slides, and the rows it goes past until it is there. */
export function useRowSlide(
  space: number | null,
  row: Row | null,
  rows: readonly Row[]
): { place: MotionValue<number>; span: Span | null } {
  const place = useMotionValue(row?.at ?? 0);
  // Set as it is drawn, not after, so that no row is hidden for a frame as the
  // canvas sets off from it.
  const [stop, setStop] = useState<Stop | null>(null);
  if (row && (!stop || stop.space !== space || stop.id !== row.id || stop.at !== row.at)) {
    setStop(nextStop(stop, space, row, rows));
  }
  useLayoutEffect(() => {
    if (!stop) return;
    if (!stop.span) return place.jump(stop.at);
    const settle = () => setStop((now) => (now === stop ? { ...stop, by: 0, span: null } : now));
    if (stop.by !== 0) place.jump(place.get() + stop.by);
    if (prefersReducedMotion()) {
      place.jump(stop.at);
      return settle();
    }
    const sliding = animate(place, stop.at, { ...spring, onComplete: settle });
    return () => sliding.stop();
  }, [stop]);
  return { place, span: stop?.span ?? null };
}
