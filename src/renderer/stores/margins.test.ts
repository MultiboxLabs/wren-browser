import { describe, expect, test } from "bun:test";
import { marginsFor } from "./margins";

describe("marginsFor", () => {
  test("a stack always has its margins, whatever was chosen", () => {
    for (const choice of [true, false]) {
      expect(marginsFor("vertical", choice)).toBe(choice);
      expect(marginsFor("stack", choice)).toBe(true);
    }
  });
});
