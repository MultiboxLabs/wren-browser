import { describe, expect, test } from "bun:test";
import { landingAt, type PillBox } from "./landing";

// Pills as the strip draws them: 32 points a tab, 2 between and round them, and 8
// between pills. A split's two are given together, and a pin's below 0.
function pills(...rows: (number | number[])[][]): PillBox[] {
  let top = 0;
  return rows.map((row) => {
    const from = top;
    let y = top + 2;
    const units = row.map((unit) => {
      const tabs = Array.isArray(unit) ? unit : [unit];
      const box = { tabs, top: y, bottom: y + tabs.length * 34 - 2, pinned: tabs[0] < 0 };
      y = box.bottom + 2;
      return box;
    });
    top = y + 8;
    return { top: from, bottom: y, left: 8, width: 36, units };
  });
}

const to = (...args: Parameters<typeof landingAt>) => landingAt(...args)?.to ?? null;

describe("landingAt", () => {
  // The first pill is from 0 to 70, and the second from 78 to 114.
  const two = pills([1, 2], [3]);

  test("between a pill's tabs, before or after the one it is over", () => {
    expect(to(two, 12, 3)).toEqual({ beside: 1, after: false, alone: false });
    expect(to(two, 30, 3)).toEqual({ beside: 2, after: false, alone: false });
    expect(to(two, 60, 3)).toEqual({ beside: 2, after: true, alone: false });
    expect(landingAt(two, 30, 3)).toMatchObject({ joins: 0, mark: { top: 35 } });
  });

  test("between two pills and past the ends, in a row of its own", () => {
    expect(to(two, 74, 1)).toEqual({ beside: 3, after: false, alone: true });
    expect(to(two, 66, 1)).toEqual({ beside: 3, after: false, alone: true });
    expect(to(two, -20, 2)).toEqual({ beside: 1, after: false, alone: true });
    expect(to(two, 400, 2)).toEqual({ beside: 3, after: true, alone: true });
  });

  test("nowhere that would change nothing", () => {
    expect(to(two, 12, 1)).toBeNull();
    expect(to(two, 30, 1)).toBeNull();
    expect(to(two, 60, 1)).toEqual({ beside: 2, after: true, alone: false });
    // A tab alone in its row, beside that.
    expect(to(two, 74, 3)).toBeNull();
    expect(to(two, 400, 3)).toBeNull();
    expect(to(two, 96, 3)).toBeNull();
    // Along its own row, no pill lights up.
    expect(landingAt(two, 60, 1)?.joins).toBeNull();
  });

  test("never within a split, nor before a pin's tab", () => {
    // The split is from 36 to 102.
    const split = pills([1, [2, 3]], [4]);
    expect(to(split, 60, 4)).toEqual({ beside: 2, after: false, alone: false });
    expect(to(split, 80, 4)).toEqual({ beside: 2, after: true, alone: false });
    expect(to(split, 80, 3)).toBeNull();
    const pinned = pills([-1, 2], [3]);
    expect(to(pinned, 12, 3)).toBeNull();
    expect(to(pinned, -20, 3)).toBeNull();
    expect(to(pinned, 30, 3)).toEqual({ beside: 2, after: false, alone: false });
  });
});
