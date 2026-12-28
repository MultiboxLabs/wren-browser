import { expect, test } from "bun:test";
import { ARROW, popoverLight, popoverShape, type PopoverSide } from "./popover-shape";

const SIDES: PopoverSide[] = ["top", "right", "bottom", "left"];

/** The end of each of the outline's steps: its last two numbers. */
const points = (outline: string) =>
  [...outline.matchAll(/(-?[\d.]+) (-?[\d.]+)(?= [A-Z]|$)/g)].map(([, x, y]) => [Number(x), Number(y)]);

test("the arrow points at the trigger, and stays in the box with the body, whose fill reaches no further", () => {
  for (const side of SIDES) {
    const { w, h, arrow, outline } = popoverShape(240, 160, 20, side, 90);
    const across = side === "left" || side === "right";
    expect(arrow).toBe(side);
    expect([w, h]).toEqual(across ? [240 + ARROW.height, 160] : [240, 160 + ARROW.height]);
    for (const [x, y] of points(outline)) {
      expect(x).toBeWithin(0, w + 0.01);
      expect(y).toBeWithin(0, h + 0.01);
    }
    // Its tip is what is nearest the trigger.
    const from = ([x, y]: number[]) => ({ top: h - y, right: x, bottom: y, left: w - x })[side];
    const tip = points(outline).reduce((a, b) => (from(b) < from(a) ? b : a));
    expect(from(tip)).toBeLessThan(1);
    expect(tip[across ? 1 : 0]).toBeCloseTo(90, 1);
  }
});

test("there is no arrow, nor room for one, where it would run into a corner", () => {
  for (const side of SIDES) {
    const length = side === "left" || side === "right" ? 160 : 240;
    const plain = popoverShape(240, 160, 20, side, null);
    expect(plain).toMatchObject({ w: 240, h: 160, arrow: null });
    for (const center of [-50, 12, 37, length - 37, 900]) {
      expect(popoverShape(240, 160, 20, side, center)).toEqual(plain);
    }
    expect(popoverShape(240, 160, 20, side, 38).arrow).toBe(side);
    // Nor on an edge too short for both.
    expect(popoverShape(60, 60, 20, side, 30).arrow).toBeNull();
  }
});

test("the light goes down the box in order, full at the tip and the body's edges", () => {
  // One a single row tall too, whose corners meet.
  for (const h of [40, 243]) {
    for (const arrow of [...SIDES, null]) {
      const lights = popoverLight({ h, radius: 20, arrow });
      const ys = lights.map(({ y }) => y);
      expect(ys).toEqual([...new Set(ys)].sort((a, b) => a - b));
      expect(lights.at(0)?.light).toBe(1);
      expect(lights.at(-1)?.light).toBe(1);
    }
  }
});
