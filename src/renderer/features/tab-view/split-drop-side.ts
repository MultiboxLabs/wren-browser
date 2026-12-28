import type { SplitSide } from "@/ipc";

/** How far in from each edge of the page a drop makes a split on that side, as a share of its width or height. */
const EDGE = 0.25;

/**
 * The side a drop at `x` and `y`, as shares of the page's width and height,
 * makes the split on: the edge of the page it is near, the nearest; or past
 * the edges, the side `shown` already, while it is in that one's half. None
 * in the page's middle.
 */
export function sideAt(x: number, y: number, shown: SplitSide | null): SplitSide | null {
  const from: Record<SplitSide, number> = { left: x, right: 1 - x, top: y, bottom: 1 - y };
  const sides: SplitSide[] = ["left", "right", "top", "bottom"];
  const nearest = sides.reduce((near, side) => (from[side] < from[near] ? side : near));
  if (from[nearest] < EDGE) return nearest;
  return shown && from[shown] < 0.5 ? shown : null;
}
