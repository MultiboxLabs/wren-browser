import { expect, test } from "bun:test";
import { ARROW, popoverOutline, type PopoverSide } from "./popover-shape";

const SIDES: PopoverSide[] = ["top", "right", "bottom", "left"];

/** The end of each of the outline's steps: its last two numbers. */
const points = (outline: string) =>
  [...outline.matchAll(/(-?[\d.]+) (-?[\d.]+)(?= [A-Z]|$)/g)].map(([, x, y]) => [Number(x), Number(y)]);

test("the arrow and the body stay in the box, whose fill reaches no further", () => {
  for (const side of SIDES) {
    // Past either end of the edge too, where the arrow is kept off the corners.
    for (const center of [-50, 100, 900]) {
      for (const [x, y] of points(popoverOutline(240, 160, 20, side, center))) {
        expect(x).toBeWithin(0, 240.01);
        expect(y).toBeWithin(0, 160.01);
      }
    }
  }
});

test("the body leaves the arrow's room on the edge by the trigger, drawn or not", () => {
  const ys = (outline: string) => points(outline).map(([, y]) => y);
  const plain = popoverOutline(240, 160, 20, "bottom", null);
  expect(Math.min(...ys(plain))).toBe(ARROW.height);
  expect(Math.max(...ys(plain))).toBe(160);
  expect(popoverOutline(60, 160, 20, "bottom", 30)).not.toContain("Q");
  expect(popoverOutline(240, 160, 20, "bottom", 120)).toContain("Q");
});
