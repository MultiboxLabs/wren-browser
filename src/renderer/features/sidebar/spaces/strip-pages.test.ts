import { describe, expect, test } from "bun:test";
import { personal, type Space } from "@/stores/space-look";
import { stripPages } from "./strip-pages";

const space = (id: number): Space => ({ ...personal, id });
const [one, two, three, four] = [1, 2, 3, 4].map(space);
const order = [1, 2, 3, 4];

describe("stripPages", () => {
  test("draws the window's space in place, and those near it ahead, out of sight on their sides", () => {
    expect(stripPages(order, two, [], [one, three])).toEqual([
      { key: 1, space: one, page: -1, layer: 0, ahead: true },
      { key: 2, space: two, page: 0, layer: 0, ahead: false },
      { key: 3, space: three, page: 1, layer: 0, ahead: true }
    ]);
  });

  test("keeps each page's place in the order, whichever the window is on, so no list is laid out anew", () => {
    const keys = (window: Space, ahead: Space[]) => stripPages(order, window, [], ahead).map(({ key }) => key);
    expect(keys(one, [two, three])).toEqual([1, 2, 3]);
    expect(keys(three, [one, two])).toEqual([1, 2, 3]);
  });

  test("draws one beside the window's in its slot, over it, the last chosen on top, and not ahead too", () => {
    const beside = [
      { slot: 1, space: three },
      { slot: 2, space: four }
    ];
    expect(stripPages(order, two, beside, [one, two, three])).toEqual([
      { key: 1, space: one, page: -1, layer: 0, ahead: true },
      { key: 2, space: two, page: 0, layer: 0, ahead: false },
      { key: 3, space: three, page: 1, layer: 1, ahead: false },
      { key: 4, space: four, page: 2, layer: 2, ahead: false }
    ]);
  });

  test("draws the form of a space being made last, with every other space before it", () => {
    expect(stripPages(order, null, [], [four])).toEqual([
      { key: 4, space: four, page: -1, layer: 0, ahead: true },
      { key: "new-space", space: null, page: 0, layer: 0, ahead: false }
    ]);
  });
});
