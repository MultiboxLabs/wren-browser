import { describe, expect, test } from "bun:test";
import type { BrowserTab, Pin, PinLink, PinPage, TabGroup, TabSplit } from "@/ipc";
import {
  buildItems,
  type DrawnSide,
  itemKey,
  itemTitle,
  listedTabs,
  listItems,
  markIds,
  openStacks,
  sideTitle,
  type TabItem
} from "./items";
import type { SpaceLink, TabShape } from "./tabs";

const page = (url: string, title: string): PinPage => ({ url, title, favicon: null });

describe("listItems", () => {
  test("groups tabs, deduplicates splits, and keeps broken splits as single tabs", () => {
    const listed: TabShape[] = [
      { id: 1, group: null, split: null },
      { id: 2, group: "g1", split: "s1" },
      { id: 3, group: "g1", split: "s1" },
      { id: 4, group: "g1", split: null },
      // Broken split: tab 99 is not in `listed`.
      { id: 5, group: null, split: "s-broken" },
      // Non-contiguous group tab still merges into existing group item to keep React keys unique.
      { id: 6, group: "g1", split: null }
    ];
    const groups: TabGroup[] = [{ id: "g1", title: "Docs", color: "blue", collapsed: false, carry: null }];
    const splits: TabSplit[] = [
      { id: "s1", first: 2, second: 3, ratio: 0.5, stacked: false },
      { id: "s-broken", first: 5, second: 99, ratio: 0.5, stacked: false }
    ];

    const items = listItems(listed, groups, splits);
    expect(items).toHaveLength(3);

    expect(items[0]).toMatchObject({
      kind: "tab",
      type: "normal",
      list: { start: 0, lead: 1 },
      sides: [{ tab: 1, page: null, away: false, elsewhere: null }]
    });

    const group = items[1];
    expect(group.kind).toBe("group");
    if (group.kind === "group") {
      expect(group.start).toBe(1);
      expect(group.items).toHaveLength(3);
      expect(group.items[0].sides.map((s) => s.tab)).toEqual([2, 3]);
      expect(group.items[0].list).toEqual({ start: 1, lead: 2 });
      expect(group.items[1].sides.map((s) => s.tab)).toEqual([4]);
      expect(group.items[2].sides.map((s) => s.tab)).toEqual([6]);
    }

    expect(items[2]).toMatchObject({
      kind: "tab",
      list: { start: 4, lead: 5 },
      sides: [{ tab: 5, page: null, away: false, elsewhere: null }]
    });
  });
});

describe("buildItems", () => {
  test("links favorites across spaces, ignores folders in favorites, and keeps pinned local to space", () => {
    const favorites: Pin[] = [
      { kind: "tab", id: 1, name: "Mail", page: page("https://mail.test", "Inbox"), lastActive: 1000 },
      { kind: "tab", id: 2, name: null, page: page("https://cal.test", "Calendar"), lastActive: 2000 },
      // Folders are filtered out of favorites.
      { kind: "folder", id: 3, name: "Ignored", open: true, items: [] }
    ];
    const pinned: Pin[] = [
      {
        kind: "folder",
        id: 10,
        name: "Work",
        open: true,
        items: [
          {
            kind: "split",
            id: 11,
            name: "Pair",
            pages: [page("https://a.test", "A"), page("https://b.test", "B")],
            layout: "sideBySide",
            ratio: 0.5,
            lastActive: 3000
          }
        ]
      }
    ];
    const ownLinks: PinLink[] = [
      { pin: 1, tabs: [101], away: [false] },
      { pin: 11, tabs: [201, 202], away: [false, true] }
    ];
    const otherLink: PinLink = { pin: 2, tabs: [301], away: [true] };
    const every: SpaceLink[] = [
      { space: 1, link: ownLinks[0] },
      { space: 1, link: ownLinks[1] },
      { space: 2, link: otherLink }
    ];

    const built = buildItems({
      space: 1,
      favorites,
      pinned,
      listed: [{ id: 50, group: null, split: null }],
      groups: [],
      splits: [],
      links: ownLinks,
      every
    });

    expect(built.favorites).toHaveLength(2);
    expect(built.favorites[0].sides).toEqual([
      { page: page("https://mail.test", "Inbox"), tab: 101, away: false, elsewhere: null }
    ]);
    expect(built.favorites[1].sides).toEqual([
      { page: page("https://cal.test", "Calendar"), tab: 301, away: true, elsewhere: 2 }
    ]);

    expect(built.pinned).toHaveLength(1);
    const folder = built.pinned[0];
    expect(folder.kind).toBe("folder");
    if (folder.kind === "folder") {
      expect(folder.pin).toBe(10);
      expect(folder.items).toHaveLength(1);
      const splitPin = folder.items[0];
      expect(splitPin.kind).toBe("tab");
      if (splitPin.kind === "tab") {
        expect(splitPin.sides).toEqual([
          { page: page("https://a.test", "A"), tab: 201, away: false, elsewhere: null },
          { page: page("https://b.test", "B"), tab: 202, away: true, elsewhere: null }
        ]);
      }
    }

    expect(built.tabs).toHaveLength(1);
  });
});

describe("item helpers", () => {
  test("itemKey, markIds, and listedTabs handle normal tabs, splits, pins, folders, and groups", () => {
    const splitNormal: TabItem = {
      kind: "tab",
      type: "normal",
      pin: null,
      name: null,
      lastActive: null,
      sides: [
        { tab: 10, page: null, away: false, elsewhere: null },
        { tab: 20, page: null, away: false, elsewhere: null }
      ],
      // Lead is 20 (second side) to verify lead comes first.
      list: { start: 3, lead: 20 }
    };
    expect(itemKey(splitNormal)).toBe("tab:20");
    expect(listedTabs(splitNormal)).toEqual([20, 10]);
    expect(markIds(splitNormal)).toEqual(["tab:20", "tab:10"]);

    const pinnedTab: TabItem = {
      kind: "tab",
      type: "pinned",
      pin: 7,
      name: "Custom",
      lastActive: 500,
      sides: [{ tab: 11, page: page("https://x.test", "X"), away: false, elsewhere: null }],
      list: null
    };
    expect(itemKey(pinnedTab)).toBe("pin:7");
    expect(markIds(pinnedTab)).toEqual(["pin:7"]);
    expect(listedTabs(pinnedTab)).toEqual([11]);

    expect(itemKey({ kind: "folder", pin: 8, name: "F", open: false, items: [] })).toBe("pin:8");
    expect(
      itemKey({
        kind: "group",
        group: { id: "g9", title: "G", color: "red", collapsed: false, carry: null },
        start: 0,
        items: []
      })
    ).toBe("group:g9");
  });

  test("sideTitle and itemTitle prefer user name, then tab title, then kept page title", () => {
    const liveTab = { title: "Live Title" } as BrowserTab;
    const s1: DrawnSide = { tab: liveTab, page: page("https://a.test", "Kept A"), away: false };
    const s2: DrawnSide = { tab: undefined, page: page("https://b.test", "Kept B"), away: false };
    const s3: DrawnSide = { tab: undefined, page: null, away: false };

    expect(sideTitle(s1)).toBe("Live Title");
    expect(sideTitle(s2)).toBe("Kept B");
    expect(sideTitle(s3)).toBe("");

    const unnamed: TabItem = {
      kind: "tab",
      type: "pinned",
      pin: 1,
      name: null,
      lastActive: null,
      sides: [],
      list: null
    };
    expect(itemTitle(unnamed, [s1, s2])).toBe("Live Title | Kept B");
    expect(itemTitle({ ...unnamed, name: "Pinned Name" }, [s1, s2])).toBe("Pinned Name");
  });
});

describe("openStacks", () => {
  test("keeps a group together, and shows a kept tab only while it is open here", () => {
    const kept = (pin: number, tab: number | null, elsewhere: number | null = null): TabItem => ({
      kind: "tab",
      type: "pinned",
      pin,
      name: null,
      lastActive: null,
      sides: [{ tab, page: page("https://a.test", "A"), away: false, elsewhere }],
      list: null
    });
    const groups: TabGroup[] = [{ id: "g1", title: "Docs", color: "blue", collapsed: true, carry: null }];
    const listed: TabShape[] = [
      { id: 1, group: null, split: null },
      { id: 2, group: "g1", split: null },
      { id: 3, group: "g1", split: null }
    ];
    const stacks = openStacks({
      favorites: [kept(10, 20), kept(11, 21, 5), kept(12, null)],
      pinned: [{ kind: "folder", pin: 13, name: "Work", open: false, items: [kept(14, 22), kept(15, null)] }],
      tabs: listItems(listed, groups, [])
    });
    expect(stacks.map(({ key, tabs }) => [key, tabs.flatMap(({ sides }) => sides.map(({ tab }) => tab))])).toEqual([
      ["pin:10", [20]],
      ["pin:14", [22]],
      ["tab:1", [1]],
      ["group:g1", [2, 3]]
    ]);
  });
});
