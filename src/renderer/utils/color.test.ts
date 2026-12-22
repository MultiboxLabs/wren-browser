import { describe, expect, test } from "bun:test";
import { cssColor, schemeFor } from "./color";

describe("color helpers", () => {
  test("cssColor converts #rrggbb to Display P3 with 4 decimal places", () => {
    expect(cssColor("#000000")).toBe("color(display-p3 0.0000 0.0000 0.0000)");
    expect(cssColor("#ffffff")).toBe("color(display-p3 1.0000 1.0000 1.0000)");
    expect(cssColor("#ff8000")).toBe("color(display-p3 1.0000 0.5020 0.0000)");
  });

  test("schemeFor picks dark on dark/saturated tones and light above 0.36 luminance", () => {
    expect(schemeFor("#000000")).toBe("dark");
    expect(schemeFor("#0a0a0a")).toBe("dark");
    expect(schemeFor("#ffffff")).toBe("light");
    expect(schemeFor("#f0f0f0")).toBe("light");
    // Pure blue has low luminance (~0.072), pure yellow has high luminance (~0.928).
    expect(schemeFor("#0000ff")).toBe("dark");
    expect(schemeFor("#ffff00")).toBe("light");
    // Mid-gray (#9e9e9e -> ~0.34 luminance) stays dark, (#a6a6a6 -> ~0.38) flips light.
    expect(schemeFor("#9e9e9e")).toBe("dark");
    expect(schemeFor("#a6a6a6")).toBe("light");
  });

  test("schemeFor takes a lighter colour for dark with leeway", () => {
    expect(schemeFor("#a6a6a6", 0.06)).toBe("dark");
    expect(schemeFor("#b4b4b4", 0.06)).toBe("light");
  });
});
