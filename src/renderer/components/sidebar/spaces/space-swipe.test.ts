import { describe, expect, test } from "bun:test";
import { landing, type Stop } from "./space-swipe";

const library: Stop = { page: "library", at: -240 };
const first: Stop = { page: 0, at: 0 };
const next: Stop = { page: 1, at: 340 };

describe("landing", () => {
  const stops = [library, first, next];

  test("opens the Library once it is pulled more than halfway in", () => {
    expect(landing(stops, -130, 0, false).page).toBe("library");
    expect(landing(stops, -110, 0, false).page).toBe(0);
  });

  test("opens the Library with a flick, and not with one back", () => {
    expect(landing(stops, -30, -600, false).page).toBe("library");
    expect(landing(stops, -150, 600, false).page).toBe(0);
  });

  test("goes no further than a stop from the one behind, however fast", () => {
    expect(landing(stops, -120, 5000, false).page).toBe(0);
    expect(landing(stops, 340, -5000, false).page).toBe(0);
  });

  test("throws content caught moving to the stop beyond", () => {
    expect(landing(stops, -120, -10, true).page).toBe("library");
    expect(landing(stops, -120, 10, true).page).toBe(0);
  });
});
