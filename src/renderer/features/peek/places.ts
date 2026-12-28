// Where the window's peeks are among its tabs, and where one's card and
// buttons go in the box of the tab behind it (peek.tsx).

import type { CSSProperties } from "react";
import { pageInset } from "@/features/window/margins";
import type { Peek, TabSplit } from "@/ipc";
import { splitOf } from "@/stores/tabs";

// How far in the card sits from the box of the tab behind it: a share of
// the box's width at each side, which leaves room for the buttons at its
// right, and a little of its height at the top and bottom, never under 10
// points. In whole points, as a page placed at a fraction blurs its text.
// The height is the box's by `cqh`, as the box is a size container
// (tab-view.tsx).
const SIDE = "round(nearest, 9%, 1px)";
const END = "round(nearest, max(10px, 1.2cqh), 1px)";
// Its top is further down by what the box keeps clear (`--peek-below`).
const TOP = `calc(var(--peek-below, 0px) + ${END})`;

/**
 * Where a peek's card sits in the box of the tab behind it. Its corners are
 * worked out from the gap round a page with Window Margins on, whether or
 * not they are (card.css).
 */
export const PEEK_FRAME = {
  top: TOP,
  right: SIDE,
  bottom: END,
  left: SIDE,
  "--page-inset": `${pageInset(true)}px`
} as CSSProperties;
/** The buttons' column: beside the card's right edge, a little below its top. */
export const PEEK_BUTTONS: CSSProperties = {
  top: `calc(${TOP} + 8px)`,
  left: `calc(100% - ${SIDE} + 14px)`
};

/**
 * The tabs that are peeks, and which peek each tab behind one is behind:
 * the tab that opened it, and the other side of that tab's split, which the
 * peek covers too. A hidden peek counts as the shown one does. Its card keeps
 * its size, so its page never lays itself out again as it is switched back
 * to. The tabs behind it stay darkened, so they don't darken again then
 * (peek/peek.css).
 */
export function peekPlaces(
  peeks: readonly Peek[],
  splits: readonly TabSplit[]
): { peekTabs: Set<number>; peekBehind: Map<number, number> } {
  const peekTabs = new Set<number>();
  const peekBehind = new Map<number, number>();
  for (const peek of peeks) {
    peekTabs.add(peek.tab);
    const split = splitOf(splits, peek.behind);
    for (const id of split ? [split.first, split.second] : [peek.behind]) peekBehind.set(id, peek.tab);
  }
  return { peekTabs, peekBehind };
}
