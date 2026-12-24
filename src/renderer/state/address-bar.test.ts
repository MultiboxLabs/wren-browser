import { describe, expect, test } from "bun:test";
import { addressBarFor } from "./address-bar";

describe("addressBarFor", () => {
  test("is the user's choice beside a sidebar, and always atop the page in a stack", () => {
    for (const choice of ["sidebar", "top"] as const) {
      expect(addressBarFor("vertical", choice)).toBe(choice);
      expect(addressBarFor("stack", choice)).toBe("top");
    }
  });
});
