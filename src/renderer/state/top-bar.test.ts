import { describe, expect, test } from "bun:test";
import { partsOf } from "./layout-mode";
import { topBarFor } from "./top-bar";

describe("topBarFor", () => {
  test("has no bar only where the platform's own buttons have a sidebar to be in", () => {
    for (const layout of ["vertical", "stack"] as const) {
      for (const nativeButtons of [true, false]) {
        const none = nativeButtons && partsOf(layout).sidebar;
        expect(topBarFor(layout, false, nativeButtons)).toBe(none ? "none" : "fixed");
        expect(topBarFor(layout, true, nativeButtons)).toBe(none ? "none" : "autoHide");
      }
    }
  });

  test("a stack has a bar on every platform", () => {
    expect(topBarFor("stack", false, true)).toBe("fixed");
    expect(topBarFor("stack", false, false)).toBe("fixed");
    expect(topBarFor("vertical", false, true)).toBe("none");
  });
});
