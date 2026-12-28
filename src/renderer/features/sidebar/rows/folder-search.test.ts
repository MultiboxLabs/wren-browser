import { describe, expect, test } from "bun:test";
import type { BrowserTab, PinPage } from "@/ipc";
import { drawnSides, type FolderItem, type TabItem } from "@/features/sidebar/items";
import { matches, pinsIn } from "./folder-search";

const page = (url: string, title: string): PinPage => ({ url, title, favicon: null });

function pinned(pin: number, kept: PinPage, open: Partial<TabItem> = {}): TabItem {
  return {
    kind: "tab",
    type: "pinned",
    pin,
    name: null,
    lastActive: null,
    sides: [{ tab: null, page: kept, away: false, elsewhere: null }],
    list: null,
    ...open
  };
}

test("pinsIn finds pins at any depth, the last used first and the rest in order", () => {
  const [a, b, c] = [1, 2, 3].map((id) => pinned(id, page("https://a.test", "A")));
  const inner: FolderItem = { kind: "folder", pin: 9, name: "Inner", open: false, items: [b] };
  const used = new Map([[3, 5]]);
  expect(pinsIn([a, inner, c], ({ pin }) => used.get(pin!) ?? 0).map(({ pin }) => pin)).toEqual([3, 1, 2]);
});

describe("matches", () => {
  const kept = page("https://mail.test/inbox", "Inbox");
  const open = pinned(1, kept, { sides: [{ tab: 7, page: kept, away: true, elsewhere: null }] });
  const sides = drawnSides(open, [{ id: 7, title: "Trip to Lisbon" } as BrowserTab]);

  test("finds an open pin by the title its row shows, and by the one kept for it", () => {
    expect(matches(open, sides, "lisbon")).toBe(true);
    expect(matches(open, sides, "inbox")).toBe(true);
    expect(matches(open, sides, "calendar")).toBe(false);
  });

  test("finds an unopened pin by its title and its address", () => {
    const pin = pinned(1, kept);
    expect(matches(pin, drawnSides(pin, [undefined]), "inbox")).toBe(true);
    expect(matches(pin, drawnSides(pin, [undefined]), "mail.test")).toBe(true);
  });

  test("finds a named pin by its name, not by the title the name stands in for", () => {
    const named = { ...open, name: "Holidays" };
    expect(matches(named, sides, "holidays")).toBe(true);
    expect(matches(named, sides, "lisbon")).toBe(false);
  });
});
