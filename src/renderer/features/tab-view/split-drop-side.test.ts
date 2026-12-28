import { expect, test } from "bun:test";
import { sideAt } from "./split-drop-side";

test("near an edge, the split is on that side, the nearest of two at a corner", () => {
  expect(sideAt(0.1, 0.5, null)).toBe("left");
  expect(sideAt(0.9, 0.5, null)).toBe("right");
  expect(sideAt(0.5, 0.1, null)).toBe("top");
  expect(sideAt(0.5, 0.9, null)).toBe("bottom");
  expect(sideAt(0.1, 0.05, null)).toBe("top");
  expect(sideAt(0.05, 0.1, "right")).toBe("left");
});

test("in the middle, there is none, unless one shows and the drag is still in its half", () => {
  expect(sideAt(0.4, 0.5, null)).toBeNull();
  expect(sideAt(0.4, 0.5, "left")).toBe("left");
  expect(sideAt(0.6, 0.5, "left")).toBeNull();
  expect(sideAt(0.6, 0.5, "right")).toBe("right");
  expect(sideAt(0.5, 0.5, "right")).toBeNull();
  expect(sideAt(0.6, 0.4, "top")).toBe("top");
});
