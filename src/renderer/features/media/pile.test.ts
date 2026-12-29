import { expect, test } from "bun:test";
import { CARD, heldOrder, pileHeight, placeInPile } from "./pile";

test("a pile shows the edges of two cards behind the front one, at most", () => {
  expect(pileHeight(0, false)).toBe(0);
  expect(pileHeight(1, false)).toBe(CARD.closed);
  expect(pileHeight(3, false)).toBe(pileHeight(9, false));
  expect([0, 1, 2].map((depth) => placeInPile(depth, false).opacity)).toEqual([1, 1, 1]);
  expect(placeInPile(3, false)).toEqual({ ...placeInPile(2, false), opacity: 0 });
});

test("a pile is as high as its last edge reaches", () => {
  for (const count of [1, 2, 3]) {
    expect(pileHeight(count, false)).toBe(CARD.closed - placeInPile(count - 1, false).y);
  }
});

test("a fan is as high as its cards reach", () => {
  expect(pileHeight(3, true)).toBe(CARD.open - placeInPile(2, true).y);
});

test("an open pile keeps its order, and one that comes goes first", () => {
  expect(heldOrder(null, [2, 1])).toEqual([2, 1]);
  expect(heldOrder([1, 2], [2, 3, 1])).toEqual([3, 1, 2]);
  expect(heldOrder([1, 2], [2])).toEqual([2]);
});
