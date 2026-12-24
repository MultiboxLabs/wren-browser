import { describe, expect, test } from "bun:test";
import { WINDOW_BUTTONS } from "@/components/window/native-buttons";
import { revealRegions } from "./hover";

describe("revealRegions", () => {
  test("includes the left edge and top-left button strip when native window buttons are present", () => {
    expect(revealRegions(10, 800, true)).toEqual([
      { x: -100, y: 0, width: 110, height: 800 },
      { x: 0, y: 0, width: WINDOW_BUTTONS.inset + WINDOW_BUTTONS.width, height: 10 }
    ]);
  });

  test("includes only the left edge when native window buttons are absent", () => {
    expect(revealRegions(10, 800, false)).toEqual([{ x: -100, y: 0, width: 110, height: 800 }]);
  });
});
