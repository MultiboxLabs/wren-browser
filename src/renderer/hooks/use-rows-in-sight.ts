// Which rows of a long list are in sight as it scrolls, so that only those are
// drawn: a list of hundreds then comes up as fast as one of ten. Every row is
// as high as the next, so where each goes is worked out, not measured.

import { type CSSProperties, type RefObject, useLayoutEffect, useState } from "react";
import { useStableCallback } from "./use-stable-callback";

/** How a list's rows are laid out, in pixels: how high each is, the gap between two, and the room above the first and below the last. */
export type RowLayout = { height: number; gap: number; above: number; below: number };

/** Rows of a list, from the first of them to one past the last. */
type Span = { from: number; to: number };

/** How many rows are drawn past each edge of what is in sight, for the next frame of a scroll. */
const PAST = 4;
/** The rows drawn before the list is measured. */
const FIRST: Span = { from: 0, to: 12 };

/** The rows in sight, and `PAST` more each way, of a list scrolled to `scrolled` that shows `room` of it. */
export function rowsAt(scrolled: number, room: number, { height, gap, above }: RowLayout): Span {
  const pitch = height + gap;
  const top = scrolled - above;
  return { from: Math.max(0, Math.floor(top / pitch) - PAST), to: Math.ceil((top + room) / pitch) + PAST };
}

/** Where a list scrolled to `scrolled`, that shows `room` of it, scrolls to have row `index` whole in sight, with the room round it. */
export function scrollToShow(index: number, scrolled: number, room: number, { height, gap, above, below }: RowLayout) {
  const top = index * (height + gap);
  return Math.min(Math.max(scrolled, above + top + height + below - room), top);
}

/**
 * The rows of `count` to draw in `scroller`, whose row `selected` it scrolls
 * into sight as that changes, and the style of the box in it that holds them,
 * which keeps the room of the rest. Not the scroller's own: padding never
 * shrinks, and it would be as high as the whole list.
 */
export function useRowsInSight(
  scroller: RefObject<HTMLElement | null>,
  count: number,
  selected: number,
  layout: RowLayout
): Span & { style: CSSProperties } {
  const [seen, setSeen] = useState(FIRST);
  const look = useStableCallback(() => {
    const element = scroller.current;
    if (!element) return;
    const now = rowsAt(element.scrollTop, element.clientHeight, layout);
    setSeen((was) => (was.from === now.from && was.to === now.to ? was : now));
  });
  // The scroller comes with the first row.
  const listed = count > 0;
  useLayoutEffect(() => {
    const element = scroller.current;
    if (!element) return;
    element.addEventListener("scroll", look, { passive: true });
    const observer = new ResizeObserver(look);
    observer.observe(element);
    return () => {
      element.removeEventListener("scroll", look);
      observer.disconnect();
    };
  }, [scroller, listed]);
  useLayoutEffect(() => {
    const element = scroller.current;
    element?.scrollTo(0, scrollToShow(selected, element.scrollTop, element.clientHeight, layout));
  }, [selected, listed]);
  // In the same frame, for a row just scrolled to, or a list now shorter than
  // where it was scrolled to.
  useLayoutEffect(look, [selected, count]);
  const to = Math.min(seen.to, count);
  const from = Math.min(seen.from, to);
  const { height, gap, above, below } = layout;
  const room = (rows: number) => rows * (height + gap);
  return { from, to, style: { paddingTop: above + room(from), paddingBottom: below + room(count - to), gap } };
}
