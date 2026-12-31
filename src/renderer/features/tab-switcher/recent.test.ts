import { expect, test } from "bun:test";
import { firstStep, recentEntries } from "./recent";

const tabs = (...ids: number[]) => ids.map((id) => ({ id, split: null as string | null }));

test("the tabs used come first, last used first, and then the rest in the sidebar's order, five at most", () => {
  expect(recentEntries([3, 1], tabs(1, 2, 3, 4), [])).toEqual([3, 1, 2, 4]);
  expect(recentEntries([], tabs(1, 2, 3, 4, 5, 6), [])).toEqual([1, 2, 3, 4, 5]);
});

test("a split is one entry, by its tab used last", () => {
  const list = tabs(1, 2, 3).map((tab) => (tab.id === 3 ? tab : { ...tab, split: "s" }));
  expect(recentEntries([2, 3, 1], list, [])).toEqual([2, 3]);
});

test("a peek is one entry with the tab behind it, by that tab, where either was used last", () => {
  const peeks = [{ tab: 4, behind: 1 }];
  expect(recentEntries([4, 2], tabs(1, 2, 4), peeks)).toEqual([1, 2]);
  expect(recentEntries([2, 1, 4], tabs(1, 2, 4), peeks)).toEqual([2, 1]);
});

test("it starts on the tab used before the active one, or on the one used last with none active", () => {
  expect(firstStep(1, 7)).toBe(1);
  expect(firstStep(1, null)).toBe(0);
  expect(firstStep(-1, 7)).toBe(-1);
  expect(firstStep(-1, null)).toBe(-1);
});
