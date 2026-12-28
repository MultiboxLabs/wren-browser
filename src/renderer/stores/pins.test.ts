import { describe, expect, test } from "bun:test";
import type { Pin } from "@/ipc";
import { withLook, withPin, withUsed } from "./pins";

const page = (title: string) => ({ url: `https://${title}.test`, title, favicon: null });
const tab = (id: number): Extract<Pin, { kind: "tab" }> => ({
  kind: "tab",
  id,
  name: null,
  page: page(`p${id}`),
  lastActive: 1
});
const split: Extract<Pin, { kind: "split" }> = {
  kind: "split",
  id: 3,
  name: null,
  pages: [page("left"), page("right")],
  layout: "sideBySide",
  ratio: 0.5,
  lastActive: 1
};
const pins: Pin[] = [tab(1), { kind: "folder", id: 2, name: "Work", open: true, items: [split, tab(4)] }];

describe("withPin", () => {
  test("changes a pin in a folder, and keeps the others as the objects they were", () => {
    const next = withPin(pins, 4, (pin) => withUsed(pin, { pin: 4, lastActive: 9 }));
    expect(next[0]).toBe(pins[0]);
    const folder = next[1] as Extract<Pin, { kind: "folder" }>;
    expect(folder.items[0]).toBe(split);
    expect(folder.items[1]).toEqual({ ...tab(4), lastActive: 9 });
  });

  test("is the list it was if the pin isn't in it, or is the same", () => {
    expect(withPin(pins, 9, (pin) => withUsed(pin, { pin: 9, lastActive: 9 }))).toBe(pins);
    expect(withPin(pins, 1, (pin) => withUsed(pin, { pin: 1, lastActive: 1 }))).toBe(pins);
  });
});

describe("withLook", () => {
  test("gives a tab's page, or one of a split's two, its new look", () => {
    const look = page("new");
    expect(withLook(tab(1), { pin: 1, side: 0, page: look })).toEqual({ ...tab(1), page: look });
    expect(withLook(split, { pin: 3, side: 1, page: look })).toEqual({ ...split, pages: [page("left"), look] });
    expect(withLook(split, { pin: 3, side: 0, page: look })).toEqual({ ...split, pages: [look, page("right")] });
  });
});
