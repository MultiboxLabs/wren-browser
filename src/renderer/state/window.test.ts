import { describe, expect, test } from "bun:test";
import { hasNativeWindowButtons } from "./window";

describe("hasNativeWindowButtons", () => {
  test("returns true only on macOS", () => {
    expect(hasNativeWindowButtons("mac")).toBe(true);
    expect(hasNativeWindowButtons("windows")).toBe(false);
    expect(hasNativeWindowButtons("linux")).toBe(false);
    expect(hasNativeWindowButtons(undefined)).toBe(false);
  });
});
