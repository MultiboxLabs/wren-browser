import { describe, expect, test } from "bun:test";
import type { FolderItem, GroupItem, Item, TabItem } from "@/features/sidebar/items";
import { itemKey } from "@/features/sidebar/items";
import { kindOf } from "./item-drag";
import {
  boxMark,
  type DraggedInfo,
  indexAt,
  linesBetween,
  nearest,
  onMiddle,
  pinnedFirst,
  type Placed,
  placeBetween,
  type Rect,
  resolveGridLanding,
  resolveListLanding,
  sizeOf,
  startOf,
  TAKES
} from "./item-landing";

const rect = (left: number, top: number, width: number, height: number): Rect => ({
  left,
  top,
  right: left + width,
  bottom: top + height,
  width,
  height
});

function normalTab(id: number, start: number): TabItem {
  return {
    kind: "tab",
    type: "normal",
    pin: null,
    name: null,
    lastActive: null,
    sides: [{ tab: id, page: null, away: false, elsewhere: null }],
    list: { start, lead: id }
  };
}

function normalSplit(first: number, second: number, start: number): TabItem {
  return {
    kind: "tab",
    type: "normal",
    pin: null,
    name: null,
    lastActive: null,
    sides: [
      { tab: first, page: null, away: false, elsewhere: null },
      { tab: second, page: null, away: false, elsewhere: null }
    ],
    list: { start, lead: first }
  };
}

function pinnedTab(pin: number): TabItem {
  return {
    kind: "tab",
    type: "pinned",
    pin,
    name: `Pin ${pin}`,
    lastActive: 1000,
    sides: [
      {
        tab: null,
        page: { url: `https://p${pin}.test`, title: `Pin ${pin}`, favicon: null },
        away: false,
        elsewhere: null
      }
    ],
    list: null
  };
}

function folderItem(pin: number, open: boolean, items: Item[]): FolderItem {
  return { kind: "folder", pin, name: `Folder ${pin}`, open, items };
}

function groupItem(id: string, collapsed: boolean, start: number, items: TabItem[]): GroupItem {
  return {
    kind: "group",
    group: { id, title: `Group ${id}`, color: "blue", collapsed, carry: null },
    start,
    items
  };
}

function makePlaced(
  item: Item,
  el: string,
  index: number,
  box: Rect,
  up: Placed<string> | null = null,
  end = box.bottom
): Placed<string> {
  return {
    item,
    key: itemKey(item),
    kind: kindOf(item),
    el,
    up,
    index,
    depth: up ? up.depth + 1 : 0,
    box,
    end
  };
}

describe("item-landing geometry helpers", () => {
  test("TAKES enforces section acceptance rules", () => {
    expect(TAKES.favorites({ kind: "tab" })).toBe(true);
    expect(TAKES.favorites({ kind: "split" })).toBe(true);
    expect(TAKES.favorites({ kind: "folder" })).toBe(false);
    expect(TAKES.favorites({ kind: "group" })).toBe(false);

    expect(TAKES.pinned({ kind: "folder" })).toBe(true);
    expect(TAKES.pinned({ kind: "group" })).toBe(true);

    expect(TAKES.tabs({ kind: "tab" })).toBe(true);
    expect(TAKES.tabs({ kind: "group" })).toBe(true);
    expect(TAKES.tabs({ kind: "folder" })).toBe(false);
  });

  test("indexAt shifts gap down when moving past own start", () => {
    expect(indexAt(0, 2, 1)).toBe(0);
    expect(indexAt(2, 2, 1)).toBe(2);
    expect(indexAt(3, 2, 1)).toBe(2);
    expect(indexAt(5, 1, 2)).toBe(3);
  });

  test("linesBetween, nearest, onMiddle, boxMark, sizeOf, startOf, pinnedFirst", () => {
    expect(
      linesBetween(
        [
          [10, 40],
          [44, 74]
        ],
        4
      )
    ).toEqual([8, 42, 76]);

    expect(nearest([10, 50, 90], 46)).toBe(1);
    expect(nearest([10, 50, 90], 95)).toBe(2);

    const row = rect(10, 20, 200, 40); // middle is y=40, middle band is (30, 50)
    expect(onMiddle(row, 40)).toBe(true);
    expect(onMiddle(row, 31)).toBe(true);
    expect(onMiddle(row, 29)).toBe(false);
    expect(onMiddle(row, 51)).toBe(false);

    const content = rect(10, 0, 200, 300);
    expect(boxMark(row, content)).toEqual({ kind: "box", top: 20, left: 0, width: 200, height: 40 });
    expect(boxMark(row, content, "left")).toEqual({ kind: "box", top: 20, left: 0, width: 98, height: 40 });
    expect(boxMark(row, content, "right")).toEqual({ kind: "box", top: 20, left: 102, width: 98, height: 40 });

    const grp = groupItem("g1", false, 2, [normalTab(10, 2), normalSplit(11, 12, 3)]);
    expect(sizeOf(grp)).toBe(3);
    expect(startOf(grp)).toBe(2);
    expect(pinnedFirst()).toEqual({ to: { to: "pinned", folder: null, index: 0 } });
  });

  test("placeBetween resolves nesting depth and respects container permission", () => {
    const f1 = folderItem(1, true, [pinnedTab(2)]);
    const pFolder = makePlaced(f1, "f1", 0, rect(0, 0, 200, 32));
    const pChild = makePlaced(pinnedTab(2), "p2", 0, rect(0, 36, 200, 32), pFolder);
    const pAfter = makePlaced(pinnedTab(3), "p3", 1, rect(0, 72, 200, 32));

    // Before first row -> top index 0.
    expect(placeBetween(undefined, pFolder, 0, () => true)).toEqual({ up: null, index: 0, depth: 0 });
    // Between folder and its first child -> inside folder at index 0.
    expect(placeBetween(pFolder, pChild, 0, () => true)).toEqual({ up: pFolder, index: 0, depth: 1 });
    // Denied container returns null.
    expect(placeBetween(pFolder, pChild, 0, () => false)).toBeNull();
    // After last child of folder before top-level item: wanted=1 stays inside, wanted=0 exits to top level.
    expect(placeBetween(pChild, pAfter, 1, () => true)).toEqual({ up: pFolder, index: 1, depth: 1 });
    expect(placeBetween(pChild, pAfter, 0, () => true)).toEqual({ up: null, index: 1, depth: 0 });
  });
});

describe("resolveListLanding", () => {
  const content = rect(0, 0, 200, 400);

  test("empty pinned list returns pinnedFirst; empty tabs list returns null", () => {
    const external: DraggedInfo<string> = { kind: "tab", mine: null };
    expect(resolveListLanding(content, [], "pinned", [], external, 50, 20)).toEqual(pinnedFirst());
    expect(resolveListLanding(content, [], "tabs", [], external, 50, 20)).toBeNull();
  });

  test("dragging a lone tab onto the middle of another tab row creates a left or right split", () => {
    const t1 = normalTab(1, 0);
    const t2 = normalTab(2, 1);
    const rows = [makePlaced(t1, "el1", 0, rect(0, 0, 200, 36)), makePlaced(t2, "el2", 1, rect(0, 40, 200, 36))];
    const dragged: DraggedInfo<string> = {
      kind: "tab",
      mine: { key: "tab:1", keys: ["tab:1"], grab: 10, element: "el1" }
    };

    const leftSplit = resolveListLanding(content, rows, "tabs", [t1, t2], dragged, 40, 58);
    expect(leftSplit?.to).toEqual({ to: "split", with: { tab: 2 }, side: "left" });
    expect(leftSplit?.room).toEqual({ row: "el2", side: "left" });

    const rightSplit = resolveListLanding(content, rows, "tabs", [t1, t2], dragged, 160, 58);
    expect(rightSplit?.to).toEqual({ to: "split", with: { tab: 2 }, side: "right" });
    expect(rightSplit?.room).toEqual({ row: "el2", side: "right" });
  });

  test("reordering tabs adjusts index for splits and returns null for no-op position", () => {
    // Tab 1 (index 0), Split 2+3 (indices 1..2), Tab 4 (index 3)
    const t1 = normalTab(1, 0);
    const sp = normalSplit(2, 3, 1);
    const t4 = normalTab(4, 3);
    const items: Item[] = [t1, sp, t4];
    const rows = [
      makePlaced(t1, "el1", 0, rect(0, 0, 200, 36)),
      makePlaced(sp, "elsp", 1, rect(0, 40, 200, 36)),
      makePlaced(t4, "el4", 2, rect(0, 80, 200, 36))
    ];

    // Dragging split (size 2) after Tab 4 (gap=4) lands at index 4 - 2 = 2.
    const draggedSplit: DraggedInfo<string> = {
      kind: "split",
      mine: { key: "tab:2", keys: ["tab:2"], grab: 0, element: "elsp" }
    };
    const afterAll = resolveListLanding(content, rows, "tabs", items, draggedSplit, 20, 120);
    expect(afterAll?.to).toEqual({ to: "tabs", group: null, index: 2 });

    // Dragging split right above itself (between t1 and sp) is a no-op -> null.
    const sameSpot = resolveListLanding(content, rows, "tabs", items, draggedSplit, 20, 38);
    expect(sameSpot).toBeNull();
  });

  test("dropping on open folder goes to index 0, closed folder goes to null (last), folded group goes to last", () => {
    const openFolder = folderItem(10, true, [pinnedTab(11)]);
    const closedFolder = folderItem(20, false, [pinnedTab(21)]);
    const pinnedItems: Item[] = [openFolder, closedFolder];
    const pOpen = makePlaced(openFolder, "f10", 0, rect(0, 0, 200, 36));
    const pChild = makePlaced(pinnedTab(11), "p11", 0, rect(0, 40, 200, 36), pOpen);
    const pClosed = makePlaced(closedFolder, "f20", 1, rect(0, 80, 200, 36));
    const external: DraggedInfo<string> = { kind: "tab", mine: null };

    const intoOpen = resolveListLanding(content, [pOpen, pChild, pClosed], "pinned", pinnedItems, external, 50, 18);
    expect(intoOpen?.to).toEqual({ to: "pinned", folder: 10, index: 0 });
    expect(intoOpen?.mark?.kind).toBe("box");

    const intoClosed = resolveListLanding(content, [pOpen, pChild, pClosed], "pinned", pinnedItems, external, 50, 98);
    expect(intoClosed?.to).toEqual({ to: "pinned", folder: 20, index: null });

    const foldedGroup = groupItem("g1", true, 0, [normalTab(1, 0), normalTab(2, 1)]);
    const pGroup = makePlaced(foldedGroup, "g1", 0, rect(0, 0, 200, 36));
    const intoGroup = resolveListLanding(content, [pGroup], "tabs", [foldedGroup], external, 50, 18);
    expect(intoGroup?.to).toEqual({ to: "tabs", group: "g1", index: 2 });
  });

  test("dragging multiple marked rows adjusts destination index for every carried row before gap", () => {
    const p1 = pinnedTab(1);
    const p2 = pinnedTab(2);
    const p3 = pinnedTab(3);
    const p4 = pinnedTab(4);
    const items: Item[] = [p1, p2, p3, p4];
    const rows = items.map((item, i) => makePlaced(item, `p${i + 1}`, i, rect(0, i * 40, 200, 36)));

    // Dragging p1 and p3 together past p4 (gap=4): 2 carried rows precede gap -> index 2.
    const multi: DraggedInfo<string> = {
      kind: "tabs",
      mine: { key: "pin:1", keys: ["pin:1", "pin:3"], grab: 0, element: "p1" }
    };
    const landing = resolveListLanding(content, rows, "pinned", items, multi, 20, 165);
    expect(landing?.to).toEqual({ to: "pinned", folder: null, index: 2 });
  });
});

describe("resolveGridLanding", () => {
  const content = rect(0, 0, 220, 120);

  test("empty grid lands at favorites index null", () => {
    expect(resolveGridLanding(content, [], undefined, 10, 10)).toEqual({ to: { to: "favorites", index: null } });
  });

  test("resolves nearest row and gap, adjusts index when moving right, and returns null on own slot", () => {
    // 2x2 grid: tiles 0,1 on row 0 (y=0..40), tiles 2,3 on row 1 (y=48..88).
    const placed = [
      { el: "t0", box: rect(0, 0, 100, 40) },
      { el: "t1", box: rect(108, 0, 100, 40) },
      { el: "t2", box: rect(0, 48, 100, 40) },
      { el: "t3", box: rect(108, 48, 100, 40) }
    ];

    // External drag before tile 2 (row 1, left edge).
    const ext = resolveGridLanding(content, placed, undefined, 2, 70);
    expect(ext?.to).toEqual({ to: "favorites", index: 2 });
    expect(ext?.mark).toEqual({ kind: "upright", top: 48, left: -4, width: 0, height: 40 });

    // Dragging t0 to its own left or right edge is a no-op -> null.
    expect(resolveGridLanding(content, placed, "t0", 2, 20)).toBeNull();
    expect(resolveGridLanding(content, placed, "t0", 104, 20)).toBeNull();

    // Dragging t0 to after t3 (gap=4): index shifts to 4 - 1 = 3.
    const moved = resolveGridLanding(content, placed, "t0", 215, 70);
    expect(moved?.to).toEqual({ to: "favorites", index: 3 });
    expect(moved?.mark?.kind).toBe("upright");
  });
});
