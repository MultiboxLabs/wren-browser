import { expect, test } from "bun:test";
import { rubberBand, rubberBandTaken } from "./rubber-band";

test("gives less the further it is taken, either way, and never as much as its most", () => {
  expect(rubberBand(0, 0.5, 100)).toBe(0);
  expect(rubberBand(1, 0.5, 100)).toBeCloseTo(0.5, 1);
  expect(rubberBand(-200, 0.5, 100)).toBe(-rubberBand(200, 0.5, 100));
  expect(rubberBand(1e6, 0.5, 100)).toBeLessThan(100);
});

test("how far it was taken is found from what shows, and stays within reach past its most", () => {
  for (const past of [-80, 3, 40, 300])
    expect(rubberBandTaken(rubberBand(past, 0.15, 255), 0.15, 255, 1)).toBeCloseTo(past);
  expect(rubberBandTaken(500, 0.5, 100, 1)).toBe(rubberBandTaken(99, 0.5, 100, 1));
});
