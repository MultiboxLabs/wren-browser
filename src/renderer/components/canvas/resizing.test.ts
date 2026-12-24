import { describe, expect, test } from "bun:test";
import { layOut } from "./layout";
import { resizesOf } from "./resizing";

const row = (tabs: number[], widths: (number | null)[], id = "a") => layOut({ id, tabs, widths }, 0);

describe("resizesOf", () => {
  test("a page has the wider of its two widths until its card is there", () => {
    const [half, wider] = [row([1, 2], [null, null]), row([1, 2], [0.75, null])];
    expect(resizesOf(half, wider, [])).toEqual([{ tab: 1, extra: -0.25, page: 0.75 }]);
    expect(resizesOf(wider, half, [])).toEqual([{ tab: 1, extra: 0.25, page: 0.75 }]);
  });

  test("one resized again goes on from where its card has got", () => {
    const [from, to] = [row([1], [0.75]), row([1], [1])];
    const under = [{ tab: 1, extra: -0.25, page: 0.75, left: 0.5 }];
    expect(resizesOf(from, to, under)).toEqual([{ tab: 1, extra: -0.375, page: 1 }]);
    expect(resizesOf(from, row([1], [0.5]), under)).toEqual([{ tab: 1, extra: 0.125, page: 0.75 }]);
  });

  test("a tab that comes or goes, or another row, resizes at once", () => {
    expect(resizesOf(row([1], [null]), row([1, 2], [null, null]), [])).toEqual([]);
    expect(resizesOf(row([1], [1]), row([1], [0.5], "b"), [])).toEqual([]);
  });
});
