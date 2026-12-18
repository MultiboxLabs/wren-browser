import { describe, expect, test } from "bun:test";
import {
  colorCss,
  colorScheme,
  contentScheme,
  defaultTheme,
  derivedColors,
  hueOffsets,
  isBlank,
  p3ToHsb,
  primaryHex,
  rotate,
  themeColors,
  themeLine,
  themeNoise,
  themeStyle
} from "./theme";

describe("theme colour math", () => {
  test("p3ToHsb converts primaries, greys, and black accurately", () => {
    expect(p3ToHsb([0, 0, 0])).toEqual({ hue: 0, saturation: 0, brightness: 0 });
    expect(p3ToHsb([1, 1, 1])).toEqual({ hue: 0, saturation: 0, brightness: 1 });
    expect(p3ToHsb([1, 0, 0])).toEqual({ hue: 0, saturation: 1, brightness: 1 });
    const green = p3ToHsb([0, 1, 0]);
    expect(green.hue).toBeCloseTo(1 / 3, 6);
    expect(green.saturation).toBe(1);
    expect(green.brightness).toBe(1);
    const blue = p3ToHsb([0, 0, 1]);
    expect(blue.hue).toBeCloseTo(2 / 3, 6);
  });

  test("colorCss formats opaque and translucent Display P3 colours", () => {
    expect(colorCss({ hue: 0, saturation: 1, brightness: 1 })).toBe("color(display-p3 1.0000 0.0000 0.0000)");
    expect(colorCss({ hue: 0, saturation: 1, brightness: 1 }, 0.5)).toBe(
      "color(display-p3 1.0000 0.0000 0.0000 / 0.5000)"
    );
  });

  test("rotate wraps hues cleanly in [0, 1) for positive and negative angles", () => {
    expect(rotate({ hue: 0.75, saturation: 0.5, brightness: 0.8 }, 180).hue).toBeCloseTo(0.25, 6);
    expect(rotate({ hue: 0.1, saturation: 0.5, brightness: 0.8 }, -72).hue).toBeCloseTo(0.9, 6);
  });

  test("hueOffsets produces expected harmonies for 1, 2, and 3 colours", () => {
    expect(hueOffsets({ colors: 1, wheel: "complimentary" })).toEqual([0]);
    expect(hueOffsets({ colors: 2, wheel: "complimentary" })).toEqual([0, 180]);
    expect(hueOffsets({ colors: 2, wheel: "analogous" })).toEqual([0, 40]);
    expect(hueOffsets({ colors: 3, wheel: "complimentary" })).toEqual([0, 150, 210]);
    expect(hueOffsets({ colors: 3, wheel: "analogous" })).toEqual([0, 40, -40]);
  });

  test("defaultTheme, isBlank, primaryHex, derivedColors, and contentScheme", () => {
    const blank = defaultTheme();
    expect(isBlank(blank)).toBe(true);
    expect(primaryHex(blank)).toBe("#000000");
    expect(contentScheme(blank)).toBe("dark");

    // Blank theme in explicit light appearance draws white primary.
    const blankLight = { ...blank, appearance: "light" as const };
    expect(isBlank(blankLight)).toBe(true);
    expect(primaryHex(blankLight)).toBe("#ffffff");
    expect(contentScheme(blankLight)).toBe("light");

    const yellow = defaultTheme("#ffff00");
    expect(isBlank(yellow)).toBe(false);
    expect(primaryHex(yellow)).toBe("#ffff00");
    expect(colorScheme(yellow.primary)).toBe("light");
    expect(contentScheme(yellow)).toBe("light");
    expect(contentScheme({ ...yellow, appearance: "dark" })).toBe("dark");

    const tri = derivedColors({ ...yellow, colors: 3, wheel: "analogous" });
    expect(tri).toHaveLength(3);
  });
});

describe("theme layers", () => {
  test("themeLine computes diagonal gradient geometry for square and wide boxes", () => {
    const square = themeLine(1, 1);
    expect(square.angle).toBe("135.00deg");
    expect(square.first).toMatch(/^-?\d+\.\d{2}%$/);
    expect(parseFloat(square.first)).toBeCloseTo(0, 2);
    expect(square.second).toBe("75.00%");

    const stretched = themeLine(0.5, 2);
    expect(stretched.angle.endsWith("deg")).toBe(true);
    expect(stretched.first.endsWith("%")).toBe(true);
    expect(stretched.second.endsWith("%")).toBe(true);
  });

  test("themeNoise returns null at zero noise and scales opacity by texture factor", () => {
    const theme = defaultTheme("#336699");
    expect(themeNoise(theme)).toBeNull();
    const noisy = themeNoise({ ...theme, noise: 0.5, texture: "grain" });
    expect(noisy).not.toBeNull();
    expect(noisy!.mixBlendMode).toBe("multiply");
    expect(noisy!.opacity).toBeCloseTo(0.15, 6);
  });

  test("themeStyle and themeColors handle 1/2/3 colour themes, material blur, and inactive windows", () => {
    const base = defaultTheme("#336699");

    const single = themeStyle(base, { aspect: 1.5 });
    expect(single.material).toBeNull();
    expect(single.colors.backgroundColor).toContain("color(display-p3");
    expect(single.colors.backgroundImage).toBeUndefined();
    expect(single.underlay.backgroundColor).toBe("rgb(255 255 255 / 0.18)");

    const inactiveFloating = themeStyle(
      { ...base, colors: 2 },
      { aspect: 1, active: false, floating: true, material: 0.8 }
    );
    expect(inactiveFloating.material).toEqual({ backgroundColor: "rgb(30 30 30)", opacity: 0.8 });
    expect(inactiveFloating.underlay.backgroundColor).toBe("rgb(0 0 0 / 0.14)");
    expect(inactiveFloating.colors.backgroundImage).toContain("linear-gradient(");

    const triple = themeStyle({ ...base, colors: 3 }, { aspect: 1 });
    expect(triple.colors.backgroundImage).toContain("linear-gradient(to bottom in oklab");

    const singleColors = themeColors(base, { material: 0 });
    expect(singleColors.material).toBe("transparent");
    expect(singleColors.first).toBe(singleColors.second);
    expect(singleColors.third).toBe("transparent");

    const tripleColors = themeColors({ ...base, colors: 3 }, { material: 0.5 });
    expect(tripleColors.material).toBe("rgb(30 30 30 / 0.5)");
    expect(tripleColors.third).toContain("color(display-p3");
  });
});
