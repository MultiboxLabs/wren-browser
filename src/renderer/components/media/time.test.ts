import { expect, test } from "bun:test";
import { clock } from "./time";

test("a clock has hours only from the first", () => {
  expect(clock(0)).toBe("0:00");
  expect(clock(187_900)).toBe("3:07");
  expect(clock(3_729_000)).toBe("1:02:09");
});
