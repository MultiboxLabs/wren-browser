import { describe, expect, test } from "bun:test";
import type { Exit } from "./closing";
import {
  columnsOf,
  drawnIn,
  isCut,
  layOut,
  placeOf,
  leftRoom,
  lengthOf,
  restFor,
  type Row,
  sightAt,
  snapWidth,
  stepWidth,
  withinEnds
} from "./layout";

const row = (count: number, widths: (number | null)[] = Array(count).fill(null)): Row =>
  layOut({ id: "a", tabs: Array.from({ length: count }, (_, at) => at + 1), widths }, 2);

const exit = (tab: number, before: number, closesUp = true): Exit => ({
  tab,
  row: "a",
  before,
  start: 0.5,
  width: 0.5,
  closesUp,
  toward: "left"
});

describe("a canvas's row", () => {
  test("is as long as its columns, each knowing its neighbours", () => {
    expect(lengthOf(row(1))).toBe(1);
    expect(lengthOf(row(5))).toBe(2.5);
    const columns = new Map(columnsOf(row(3), [], [], []));
    expect(columns.get(1)).toEqual({ row: 2, start: 0, width: 0.5, shared: true, slack: [], over: false });
    expect(columns.get(3)).toEqual({ row: 2, start: 1, width: 0.5, shared: true, slack: [], over: false });
  });

  test("gives each page the width the user set, and the rest a half", () => {
    expect(row(3, [0.25, null, 1])).toMatchObject({ starts: [0, 0.25, 0.75], widths: [0.25, 0.5, 1] });
    expect(row(1, [0.75])).toMatchObject({ widths: [0.75] });
  });

  test("a page is resized by a quarter, from a quarter to all of the room", () => {
    expect(stepWidth(0.5, 1)).toBe(0.75);
    expect(stepWidth(0.5, -1)).toBe(0.25);
    expect(stepWidth(0.25, -1)).toBe(0.25);
    expect(stepWidth(1, 1)).toBe(1);
    // Dragged, it takes the nearest.
    expect([0.1, 0.37, 0.38, 0.9, 1.4].map(snapWidth)).toEqual([0.25, 0.25, 0.5, 1, 1]);
  });

  test("closes up over a page that leaves, those after it alone", () => {
    const columns = new Map(columnsOf(row(3), [exit(9, 1)], [], []));
    expect(columns.get(1)?.slack).toEqual([]);
    expect(columns.get(2)?.slack.map(({ tab }) => tab)).toEqual([9]);
    expect(columns.get(9)).toMatchObject({ start: 0.5, leaves: { tab: 9 } });
    // Past the last, it leaves from the row's end.
    expect(new Map(columnsOf(row(3), [exit(9, 3)], [], [])).get(9)?.start).toBe(1.5);
    // Over those already in place, none moves.
    expect(new Map(columnsOf(row(1), [exit(9, 0, false)], [], [])).get(1)?.slack).toEqual([]);
  });

  test("a page taking a new width moves those after it alone", () => {
    const resize = { tab: 2, extra: -0.25, page: 0.75 };
    const columns = new Map(columnsOf(row(3, [null, 0.75, null]), [], [resize], []));
    expect(columns.get(1)).toMatchObject({ slack: [], resize: undefined });
    expect(columns.get(2)).toMatchObject({ slack: [], resize });
    expect(columns.get(3)).toMatchObject({ start: 1.25, slack: [{ tab: 2, width: -0.25 }] });
  });

  test("has room for a glow at its left only with no page across it", () => {
    const [half, room] = [row(3), "clamp(0px, max(8px - 4 * (100% + 10px) * "];
    expect(leftRoom(half, 0)).toStartWith(`${room}0, `);
    expect(leftRoom(half, 0.5)).toStartWith(`${room}0, `);
    expect(leftRoom(half, 0.75)).toBe(`${room}0.25, 10px - (100% + 10px) * 0.25), 8px)`);
  });

  test("cuts a page off at its left only while one is across it", () => {
    expect([0, 0.5, 0.495].map((offset) => isCut(row(3), offset))).toEqual([false, false, false]);
    expect([0.01, 0.25, 0.48].map((offset) => isCut(row(3), offset))).toEqual([true, true, true]);
  });

  test("a page on its way along the row is moved by itself, over the rest if it is active", () => {
    const moves = [
      { tab: 1, by: 0.5, over: false },
      { tab: 2, by: -0.5, over: true }
    ];
    const columns = new Map(columnsOf(row(3), [], [], moves));
    expect(columns.get(1)).toMatchObject({ slack: [{ tab: 1, width: 0.5 }], over: false });
    expect(columns.get(2)).toMatchObject({ slack: [{ tab: 2, width: -0.5 }], over: true });
    expect(columns.get(3)).toMatchObject({ slack: [], over: false });
  });

  test("a page held is wherever it is dragged, and not moved with the rest", () => {
    const columns = new Map(columnsOf(row(3), [], [], [{ tab: 2, by: 0.5, over: true }], 2));
    expect(columns.get(2)).toMatchObject({ start: 0, width: 0.5, slack: [{ tab: 2, width: 1 }], over: true });
    expect(columns.get(3)).toMatchObject({ start: 1, slack: [] });
    // Its card closes in on it, and the page keeps its size.
    const { style, held } = placeOf(columns.get(2)!);
    expect(style?.width).toContain("- 8px * var(--canvas-picked-up, 0)");
    expect(held?.page.width).toBe("round(down, calc((100cqw + 10px) * 0.5 - 10px), 1px)");
    expect(placeOf(columns.get(3)!).held).toBeUndefined();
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
    // Four quarters, all of them seen.
    expect(sightAt(row(5, [0.25, 0.25, 0.25, 0.25, 0.25]), 0)).toEqual({ first: 0, last: 3 });
  });

  test("draws one more on each side than is in sight", () => {
    expect(drawnIn(row(1), sightAt(row(1), 0))).toEqual([1]);
    expect(drawnIn(row(8), sightAt(row(8), 0))).toEqual([1, 2, 3]);
    expect(drawnIn(row(8), sightAt(row(8), 1.5))).toEqual([3, 4, 5, 6]);
  });
});
