import { describe, expect, test } from "bun:test";
import { rowsAt, scrollToShow } from "./use-rows-in-sight";

// Rows 50px apart, as the omnibox's are, in a list that shows 260px of them.
const layout = { height: 46, gap: 4, above: 6, below: 10 };
const ROOM = 260;

describe("rowsAt", () => {
  test("has the rows in sight and a few past each edge, never before the first", () => {
    expect(rowsAt(0, ROOM, layout)).toEqual({ from: 0, to: 10 });
    expect(rowsAt(5006, ROOM, layout)).toEqual({ from: 96, to: 110 });
  });
});

describe("scrollToShow", () => {
  test("stays while the row is whole in sight", () => {
    expect(scrollToShow(0, 0, ROOM, layout)).toBe(0);
    expect(scrollToShow(3, 0, ROOM, layout)).toBe(0);
    expect(scrollToShow(10, 400, ROOM, layout)).toBe(400);
  });

  test("goes down only as far as shows the row and the room below it, and up as far as the room above", () => {
    // Row 10 is from 506 to 552.
    expect(scrollToShow(10, 0, ROOM, layout)).toBe(552 + 10 - ROOM);
    expect(scrollToShow(10, 2000, ROOM, layout)).toBe(500);
  });

  test("reaches the list's end from its start, as the up key does", () => {
    const whole = 6 + 200 * 50 - 4 + 10;
    expect(scrollToShow(199, 0, ROOM, layout)).toBe(whole - ROOM);
  });
});
