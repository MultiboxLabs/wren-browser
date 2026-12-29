import { describe, expect, test } from "bun:test";
import { clock, positionAt } from "./time";

test("a clock has hours only from the first", () => {
  expect(clock(0)).toBe("0:00");
  expect(clock(187_900)).toBe("3:07");
  expect(clock(3_729_000)).toBe("1:02:09");
});

describe("positionAt", () => {
  const position = { at: 1000, duration: 5000, rate: 2, seekable: true };

  test("moves on by the rate since it was heard, to the end", () => {
    expect(positionAt({ position, heardAt: 100 }, 600)).toBe(2000);
    expect(positionAt({ position, heardAt: 100 }, 60_000)).toBe(5000);
    expect(positionAt({ position: { ...position, rate: 0 }, heardAt: 100 }, 600)).toBe(1000);
    expect(positionAt({ position: null, heardAt: 100 }, 600)).toBeNull();
  });
});
