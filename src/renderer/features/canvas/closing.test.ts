import { describe, expect, test } from "bun:test";
import type { TabRow } from "@/stores/rows";
import { exitsOf } from "./closing";

const row = (tabs: number[], widths: (number | null)[] = tabs.map(() => null)): TabRow => ({ id: "a", tabs, widths });

describe("exitsOf", () => {
  test("those after a closed page close up, squeezing it toward the one before", () => {
    expect(exitsOf(row([1, 2, 3, 4]), row([1, 3, 4]), [2], 0)).toEqual([
      { tab: 2, row: "a", before: 1, start: 0.5, width: 0.5, closesUp: true, toward: "left" }
    ]);
  });

  test("a page that gains the room takes it at once, under the one that leaves", () => {
    // Two halves, then one that fills the row.
    const right = exitsOf(row([1, 2]), row([1]), [2], 0);
    expect(right).toMatchObject([{ start: 0.5, closesUp: false, toward: "right" }]);
    const left = exitsOf(row([1, 2]), row([2]), [1], 0);
    expect(left).toMatchObject([{ start: 0, closesUp: false, toward: "left" }]);
    // One whose width the user set stays as wide.
    const set = exitsOf(row([1, 2], [0.75, 0.25]), row([2], [0.25]), [1], 0);
    expect(set).toMatchObject([{ width: 0.75, closesUp: true }]);
  });

  test("the last of a row leaves from where it was on the canvas", () => {
    expect(exitsOf(row([1]), undefined, [1], 0)).toMatchObject([{ row: null, start: 0, width: 1, toward: "center" }]);
    const both = exitsOf(row([1, 2, 3]), undefined, [2, 3], 0.5);
    expect(both.map(({ start }) => start)).toEqual([0, 0.5]);
  });
});
