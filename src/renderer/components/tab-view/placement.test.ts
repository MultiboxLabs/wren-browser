import { describe, expect, test } from "bun:test";
import { joinOf, WHOLE } from "./placement";
import { HALVES, splitPlaces } from "./split";

describe("joinOf", () => {
  test("a page with all of the room meets the side panel alone", () => {
    expect(joinOf(WHOLE, false)).toBeUndefined();
    expect(joinOf(WHOLE, true)).toBe("right");
  });

  test("a split's halves meet each other, and those at the right the side panel", () => {
    expect([HALVES.left, HALVES.right].map((half) => joinOf(half, true))).toEqual(["right", "left right"]);
    expect([HALVES.top, HALVES.bottom].map((half) => joinOf(half, true))).toEqual(["bottom right", "top right"]);
    expect([HALVES.top, HALVES.bottom].map((half) => joinOf(half, false))).toEqual(["bottom", "top"]);
  });
});

describe("splitPlaces", () => {
  const split = { id: "s", first: 1, second: 2, ratio: 0.3, stacked: false };

  test("puts a split's two side by side, the first as wide as its share", () => {
    const [[first, left], [second, right]] = splitPlaces(split, split.ratio);
    expect([first, second]).toEqual([1, 2]);
    expect(left.style).toMatchObject({ left: 0, width: "round(nearest, calc((100% - 10px) * 0.3), 1px)" });
    expect(right.style).toMatchObject({ right: 0 });
    expect(left.meets).toEqual(["right"]);
  });

  test("or one above the other", () => {
    const [[, top], [, bottom]] = splitPlaces({ ...split, stacked: true }, 0.5);
    expect(top.style).toMatchObject({ top: 0, left: 0, right: 0 });
    expect(bottom.style).toMatchObject({ bottom: 0 });
    expect(bottom.meets).toEqual(["top"]);
  });
});
