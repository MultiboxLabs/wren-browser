import { describe, expect, test } from "bun:test";
import { motionValue } from "motion/react";
import { listShift, RAIL_PANEL, railShift, shownAt, sidebarShift } from "./motion";

const steps = Array.from({ length: 21 }, (_, i) => i / 20);
const placed = (at: number, still = false) => ({ rail: motionValue(at), still });
/** Where the rail's edge is, from the window's. */
const edge = (at: number) => RAIL_PANEL + railShift(placed(at));

describe("a Library pulled part of the way in", () => {
  test("never shows its list and the sidebar's content through each other", () => {
    for (const at of steps) {
      const { sidebar, list } = shownAt(at);
      expect(Math.min(sidebar, list)).toBe(0);
    }
    expect(shownAt(0)).toEqual({ sidebar: 1, list: 0 });
    expect(shownAt(1)).toEqual({ sidebar: 0, list: 1 });
  });

  test("pushes the sidebar's content by as much as the rail comes in, so its margin stays", () => {
    for (const at of steps) expect(sidebarShift(placed(at))).toBeCloseTo(edge(at));
  });

  test("moves its list at one pace with the rail", () => {
    const paces = steps
      .slice(1)
      .map((at, i) => (listShift(placed(at)) - listShift(placed(steps[i]))) / (edge(at) - edge(steps[i])));
    for (const pace of paces) expect(pace).toBeCloseTo(paces[0]);
  });

  test("slides nothing beside the rail with Reduced Motion", () => {
    expect(sidebarShift(placed(1, true))).toBe(0);
    expect(listShift(placed(1, true))).toBeCloseTo(0);
  });
});
