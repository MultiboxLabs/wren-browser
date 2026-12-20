import { describe, expect, test } from "bun:test";
import { hasNativeWindowButtons, isMac } from "./platform";

describe("isMac", () => {
  test("is true only on macOS", () => {
    expect(isMac("mac")).toBe(true);
    expect(isMac("windows")).toBe(false);
    expect(isMac(undefined)).toBe(false);
  });
});

describe("hasNativeWindowButtons", () => {
  test("returns true only on macOS", () => {
    expect(hasNativeWindowButtons("mac")).toBe(true);
    expect(hasNativeWindowButtons("windows")).toBe(false);
    expect(hasNativeWindowButtons("linux")).toBe(false);
    expect(hasNativeWindowButtons(undefined)).toBe(false);
  });
});
