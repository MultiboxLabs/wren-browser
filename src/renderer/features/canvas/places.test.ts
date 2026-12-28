import { describe, expect, test } from "bun:test";
import { moveIn, orderAt, unitsOf } from "./places";

const units = (pinned: number[] = [], splits: [number, number][] = []) =>
  unitsOf(
    [
      { tab: 1, start: 0, end: 0.5 },
      { tab: 2, start: 0.5, end: 0.75 },
      { tab: 3, start: 0.75, end: 1.25 }
    ],
    splits.map(([first, second]) => ({ id: "s", first, second, ratio: 0.5, stacked: false })),
    (tab) => pinned.includes(tab)
  );

describe("orderAt", () => {
  test("a page held passes another once it is over half of it", () => {
    const first = (left: number) => orderAt(units(), 1, left);
    expect(first(0)).toEqual([1, 2, 3]);
    expect(first(0.12)).toEqual([1, 2, 3]);
    expect(first(0.13)).toEqual([2, 1, 3]);
    // Past the third too, which starts a quarter on with the first away.
    expect(first(0.49)).toEqual([2, 1, 3]);
    expect(first(0.51)).toEqual([2, 3, 1]);
    const last = (left: number) => orderAt(units(), 3, left);
    expect(last(0.75)).toEqual([1, 2, 3]);
    expect(last(0.6)).toEqual([1, 3, 2]);
    expect(last(0.2)).toEqual([3, 1, 2]);
  });

  test("the same place gives the same order, whichever way it came", () => {
    expect(orderAt(units(), 1, 5)).toEqual([2, 3, 1]);
    expect(orderAt(units(), 1, -5)).toEqual([1, 2, 3]);
  });

  test("a split's two go together, and nothing goes before a pin's", () => {
    const split = units([], [[1, 2]]);
    expect(orderAt(split, 2, 1)).toEqual([3, 1, 2]);
    expect(orderAt(split, 3, 0.3)).toEqual([3, 1, 2]);
    expect(orderAt(split, 3, 0.4)).toEqual([1, 2, 3]);
    expect(orderAt(units([1]), 3, -1)).toEqual([1, 3, 2]);
  });
});

describe("moveIn", () => {
  test("names the tab before it, or with none, the one after", () => {
    expect(moveIn(units(), [2, 1, 3], 1)).toEqual({ beside: 2, after: true, alone: false });
    expect(moveIn(units(), [3, 1, 2], 3)).toEqual({ beside: 1, after: false, alone: false });
    expect(moveIn(units(), [1, 2, 3], 1)).toBeNull();
    const split = units([], [[1, 2]]);
    expect(moveIn(split, [3, 1, 2], 2)).toEqual({ beside: 3, after: true, alone: false });
    expect(moveIn(split, [3, 1, 2], 3)).toEqual({ beside: 1, after: false, alone: false });
  });
});
