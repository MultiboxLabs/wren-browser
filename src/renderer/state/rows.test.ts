import { describe, expect, test } from "bun:test";
import type { BrowserTab } from "@/ipc";
import { rowsOf, settleRows } from "./rows";

const tab = (id: number, row: string, role: BrowserTab["role"] = "listed", width: number | null = null) =>
  ({ id, row, role, width }) as BrowserTab;

describe("rowsOf", () => {
  test("puts tabs of a row together, in the Browser's order", () => {
    // Tab 5 is of the first row, though another row's tabs come before it.
    const tabs = [tab(3, "a"), tab(1, "b"), tab(2, "b"), tab(5, "a")];
    expect(rowsOf(tabs)).toEqual([
      { id: "a", tabs: [3, 5], widths: [null, null] },
      { id: "b", tabs: [1, 2], widths: [null, null] }
    ]);
  });

  test("has a pin's tab as any other, and no peek or hidden tab", () => {
    const tabs = [tab(1, "a", "pin"), tab(2, "a"), tab(3, "a", "peek"), tab(4, "b", "hidden")];
    expect(rowsOf(tabs)).toEqual([{ id: "a", tabs: [1, 2], widths: [null, null] }]);
  });
});

test("settleRows keeps the rows it had while they say the same", () => {
  const kept = rowsOf([tab(1, "a"), tab(2, "b")]);
  expect(settleRows(kept, rowsOf([tab(1, "a"), tab(2, "b")]))).toBe(kept);
  const moved = rowsOf([tab(1, "a"), tab(2, "a")]);
  expect(settleRows(kept, moved)).toBe(moved);
  const resized = rowsOf([tab(1, "a"), tab(2, "b", "listed", 0.75)]);
  expect(settleRows(kept, resized)).toBe(resized);
  expect(settleRows(undefined, moved)).toBe(moved);
});
