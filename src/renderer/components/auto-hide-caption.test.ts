import { describe, expect, test } from "bun:test";
import { captionRegions } from "./auto-hide-caption";

describe("captionRegions", () => {
  test("comes out at the window's top edge, right of the sidebar, and stays over its whole height and past the edges", () => {
    expect(captionRegions(300, 1200, 10)).toEqual({
      reveal: [{ x: 300, y: -10, width: 900, height: 20 }],
      keep: [{ x: 300, y: -100, width: 1000, height: 140 }],
      revealWhilePressed: false,
      out: false
    });
  });
});
