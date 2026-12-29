import { expect, test } from "bun:test";
import { progress } from "./format";

test("a size that rounds up to a thousand of a unit is said in the next", () => {
  // The decimal mark is the system's.
  expect(progress(999_400, 0)).toBe("999 KB");
  expect(progress(999_999, 0)).toMatch(/^1[.,]0 MB$/);
  expect(progress(999_960_000, 0)).toMatch(/^1[.,]00 GB$/);
  expect(progress(999_999, 999_999)).toMatch(/^1[.,]0\/1[.,]0 MB$/);
});
