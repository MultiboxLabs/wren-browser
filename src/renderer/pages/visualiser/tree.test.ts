import { describe, expect, test } from "bun:test";
import type { VisualisedBrowser, VisualisedTab, VisualisedWindow } from "@/ipc";
import { findProblems } from "./problems";
import { above, nodesOf, search } from "./tree";

const tab = (id: number, more: Partial<VisualisedTab> = {}): VisualisedTab => ({
  id,
  persistentId: `tab-${id}`,
  title: `Tab ${id}`,
  url: `https://example.com/${id}`,
  active: false,
  role: "listed",
  pin: null,
  pinSide: null,
  behind: null,
  pinned: false,
  expectsPinned: false,
  sessionExcluded: false,
  loading: false,
  discarded: false,
  unloaded: false,
  crashed: false,
  audible: false,
  muted: false,
  devTools: false,
  ignoresInput: false,
  group: null,
  split: null,
  openedBy: null,
  lastActive: 0,
  ...more
});

const placeholder = (id: number) => tab(id, { role: "placeholder", pinned: true, expectsPinned: true });

const browser = (id: number, tabs: VisualisedTab[], more: Partial<VisualisedBrowser> = {}): VisualisedBrowser => ({
  id,
  kind: "Normal",
  place: String(id),
  spaceName: `Space ${id}`,
  profile: "Default",
  offTheRecord: false,
  front: true,
  sessionTag: "",
  tabs,
  ...more
});

const shownIn = (browsers: VisualisedBrowser[], more: Partial<VisualisedWindow> = {}): VisualisedWindow => ({
  id: "1",
  kind: "tabbed",
  active: true,
  closing: false,
  place: "1",
  browsers,
  ...more
});

const texts = (...windows: VisualisedWindow[]) => findProblems(windows).map(({ text }) => text);

describe("problems", () => {
  test("a Browser with its placeholder first has none", () => {
    expect(texts(shownIn([browser(1, [placeholder(1), tab(2, { active: true })])]))).toEqual([]);
  });

  test("a browser window's Browser needs one placeholder, first in its order", () => {
    const active = tab(2, { active: true });
    expect(texts(shownIn([browser(1, [active])]))).toEqual(["Space 1 has no placeholder"]);
    expect(texts(shownIn([browser(1, [placeholder(1), placeholder(3), active])]))).toEqual([
      "Space 1 has 2 placeholders"
    ]);
    expect(texts(shownIn([browser(1, [active, placeholder(1)])]))).toEqual(["Space 1’s placeholder isn’t first"]);
    expect(texts(shownIn([browser(1, [active])], { kind: "miniWren" }))).toEqual([]);
  });

  test("a role and Chromium's pinning that disagree, a peek of nothing, and a Browser no window shows", () => {
    const pinned = tab(2, { active: true, pinned: true });
    expect(texts(shownIn([browser(1, [placeholder(1), pinned])]))).toEqual([
      "“Tab 2” is listed, but pinned in Chromium"
    ]);
    const peek = tab(2, { active: true, role: "peek", behind: 9, pinned: true, expectsPinned: true });
    expect(texts(shownIn([browser(1, [placeholder(1), peek])]))).toEqual(["“Tab 2” is a peek with no tab behind it"]);
    expect(texts(shownIn([browser(1, [])], { kind: "missing" }))).toEqual(["No window shows Browser #1, Space 1"]);
  });
});

test("a node is under its Browser and window", () => {
  const windows = [shownIn([browser(1, [tab(2)])])];
  expect(above(windows, "tab:2")).toEqual(["window:1", "browser:1"]);
  expect(above(windows, "browser:1")).toEqual(["window:1"]);
  expect(above(windows, "window:1")).toEqual([]);
});

describe("search", () => {
  const windows = [shownIn([browser(1, [placeholder(1), tab(2)]), browser(3, [tab(4)])])];

  test("keeps the tabs it finds under their Browser and window", () => {
    expect([...nodesOf(search(windows, "example.com/4")).keys()]).toEqual(["window:1", "browser:3", "tab:4"]);
    expect([...nodesOf(search(windows, "placeholder")).keys()]).toEqual(["window:1", "browser:1", "tab:1"]);
  });

  test("keeps all of a Browser found by its name, and everything for no query", () => {
    expect([...nodesOf(search(windows, "space 1")).keys()]).toEqual(["window:1", "browser:1", "tab:1", "tab:2"]);
    expect(search(windows, " ")).toBe(windows);
  });
});
