import { describe, expect, test } from "bun:test";
import { columnAt, drawnIn, lengthOf, restFor, type Row, sightAt, withinEnds } from "./layout";

const row = (count: number): Row => ({
  id: "a",
  at: 2,
  tabs: Array.from({ length: count }, (_, at) => at + 1),
  width: count > 1 ? 1 / 2 : 1
});

describe("a canvas's row", () => {
  test("is as long as its columns, each knowing its neighbours", () => {
    expect(lengthOf(row(1))).toBe(1);
    expect(lengthOf(row(5))).toBe(2.5);
    expect(columnAt(row(3), 0)).toEqual({ row: 2, start: 0, width: 0.5, before: false, after: true });
    expect(columnAt(row(3), 2)).toEqual({ row: 2, start: 1, width: 0.5, before: true, after: false });
  });

  test("scrolls only as far as shows the whole of a column", () => {
    // Already in sight, it stays.
    expect(restFor(row(5), 1, 0)).toBe(0);
    // Past the right edge, then past the left.
    expect(restFor(row(5), 3, 0)).toBe(1);
    expect(restFor(row(5), 0, 1)).toBe(0);
    // Partly in sight.
    expect(restFor(row(5), 1, 0.7)).toBe(0.5);
  });

  test("never scrolls past its ends", () => {
    expect(withinEnds(row(5), -1)).toBe(0);
    expect(withinEnds(row(5), 9)).toBe(1.5);
    expect(withinEnds(row(2), 0.4)).toBe(0);
    // The last tab closed while scrolled to the end.
    expect(restFor(row(4), 3, 1.5)).toBe(1);
  });

  test("has in sight the columns any of which shows", () => {
    expect(sightAt(row(1), 0)).toEqual({ first: 0, last: 0 });
    expect(sightAt(row(8), 1.5)).toEqual({ first: 3, last: 4 });
    expect(sightAt(row(8), 1.4)).toEqual({ first: 2, last: 4 });
  });

  test("draws one more on each side than is in sight", () => {
    expect(drawnIn(row(1), sightAt(row(1), 0))).toEqual([1]);
    expect(drawnIn(row(8), sightAt(row(8), 0))).toEqual([1, 2, 3]);
    expect(drawnIn(row(8), sightAt(row(8), 1.5))).toEqual([3, 4, 5, 6]);
  });
});
