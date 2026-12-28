import { describe, expect, test } from "bun:test";
import { channelsOf } from "@/utils/theme/color";
import { inkOn, legibility } from "./ink";

describe("ink on any colour", () => {
  test("inkOn puts white on middling blues, purples and pinks, and black on golds, greens and soft colours", () => {
    // The middling ones are light by luminance alone, or nearly.
    for (const color of ["#4ba2e7", "#5eb0ef", "#b497e7", "#ff69b4"]) expect(inkOn(color).scheme, color).toBe("dark");
    for (const color of ["#ccaa00", "#bfa940", "#c69f9f", "#10c58c", "#00bfa5", "#a6a6a6", "#ff9900"])
      expect(inkOn(color).scheme, color).toBe("light");
  });

  test("legibility gives APCA's published values", () => {
    const [black, grey, white] = ["#000000", "#888888", "#ffffff"].map(channelsOf);
    expect(legibility(grey, white)).toBeCloseTo(63.06, 1);
    expect(legibility(white, grey)).toBeCloseTo(68.54, 1);
    expect(legibility(black, white)).toBeCloseTo(106.04, 1);
    expect(legibility(white, black)).toBeCloseTo(107.88, 1);
    expect(legibility(grey, grey)).toBe(0);
  });

  test("inkOn gives the light palette's tones on white, and stronger ones where they would fade", () => {
    // `--glyph-2` and `--glyph-3` in index.css.
    expect(inkOn("#ffffff")).toMatchObject({ scheme: "light", second: 0.68, third: 0.58 });
    expect(inkOn("#000000").scheme).toBe("dark");
    expect(inkOn("#000000").second).toBeGreaterThan(0.75);
    // White falls short on a mid-grey, so it is solid.
    expect(inkOn("#8c8c8c")).toMatchObject({ scheme: "dark", second: 1 });
  });

  test("inkOn keeps the address readable, and what is disabled fainter, on any colour", () => {
    const steps = ["00", "33", "66", "99", "cc", "ff"];
    for (const r of steps) {
      for (const g of steps) {
        for (const b of steps) {
          const color = `#${r}${g}${b}`;
          const { scheme, second, third, fourth } = inkOn(color);
          const under = channelsOf(color);
          const glyph = scheme === "light" ? 0 : 1;
          const drawn = under.map((value) => value + (glyph - value) * second);
          expect(legibility(drawn, under), color).toBeGreaterThan(45);
          expect(second, color).toBeGreaterThanOrEqual(third);
          expect(third, color).toBeGreaterThan(fourth);
        }
      }
    }
  });
});
