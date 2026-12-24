import { describe, expect, test } from "bun:test";
import { layOut } from "./layout";
import { movesOf } from "./moving";

const row = (tabs: number[], widths: (number | null)[] = tabs.map(() => null), id = "a") =>
  layOut({ id, tabs, widths }, 0);

describe("movesOf", () => {
  test("two that trade places set off from where they were", () => {
    expect(movesOf(row([1, 2, 3]), row([2, 1, 3]), 1, [])).toEqual([
      { tab: 2, by: 0.5, over: false },
      { tab: 1, by: -0.5, over: true }
    ]);
    // Each goes as far as the other is wide.
    expect(movesOf(row([1, 2], [0.75, 0.25]), row([2, 1], [0.25, 0.75]), 1, [])).toEqual([
      { tab: 2, by: 0.75, over: false },
      { tab: 1, by: -0.25, over: true }
    ]);
  });

  test("one moved again goes on from where it has got", () => {
    const under = [{ tab: 1, by: -0.5, over: true, left: 0.5 }];
    expect(movesOf(row([2, 1, 3]), row([2, 3, 1]), 1, under)).toEqual([
      { tab: 3, by: 0.5, over: false },
      { tab: 1, by: -0.75, over: true }
    ]);
  });

  test("a tab that comes or goes, or another row, moves none", () => {
    expect(movesOf(row([1, 2]), row([2, 1, 3]), 1, [])).toEqual([]);
    expect(movesOf(row([1, 2]), row([1, 2]), 1, [])).toEqual([]);
    expect(movesOf(row([1, 2]), row([2, 1], [null, null], "b"), 1, [])).toEqual([]);
  });
});
