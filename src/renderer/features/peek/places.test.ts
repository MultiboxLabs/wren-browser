import { expect, test } from "bun:test";
import type { Peek, TabSplit } from "@/ipc";
import { peekPlaces } from "./places";

const peek = (tab: number, behind: number): Peek => ({ tab, behind, from: null, returned: false });
const split: TabSplit = { id: "s", first: 1, second: 2, ratio: 0.5, stacked: false };

test("a peek is in front of the tab that opened it, and of the other side of that one's split", () => {
  const { peekTabs, peekBehind } = peekPlaces([peek(7, 2), peek(8, 3)], [split]);
  expect([...peekTabs]).toEqual([7, 8]);
  expect([...peekBehind]).toEqual([
    [1, 7],
    [2, 7],
    [3, 8]
  ]);
});
