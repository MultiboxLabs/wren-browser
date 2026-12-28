import { describe, expect, test } from "bun:test";
import type { Shortcut } from "@/ipc";
import { strings } from "@/strings";
import { commandName, groupOf, searchShortcuts, SHORTCUT_GROUPS, shortcutsHolding } from "./commands";

const idsOf = (groups: ReturnType<typeof searchShortcuts>) =>
  groups.flatMap(({ commands }) => commands.map(({ id }) => id));

describe("searchShortcuts", () => {
  test("finds every command for no text", () => {
    expect(searchShortcuts("  ")).toEqual(SHORTCUT_GROUPS);
  });

  test("finds a group whole by its title, and a command alone by its name", () => {
    const windows = SHORTCUT_GROUPS.find(({ title }) => title === strings.settings.shortcuts.windows)!;
    expect(searchShortcuts(windows.title.toUpperCase())).toContainEqual(windows);
    expect(idsOf(searchShortcuts(strings.menus.tab.duplicateTab))).toEqual(["duplicate-tab"]);
  });

  test("leaves no group empty", () => {
    expect(searchShortcuts("no such command")).toEqual([]);
  });
});

test("shortcutsHolding finds the commands whose keys hold every modifier held, and maybe more", () => {
  const none = { primary: false, alt: false, shift: false, control: false };
  const keyed = (id: string, held: Partial<typeof none>) =>
    [id, { id, keys: { ...none, ...held, key: "n" } } as unknown as Shortcut] as const;
  const all = new Map([
    keyed("new-window", { primary: true }),
    keyed("new-incognito-window", { primary: true, shift: true })
  ]);
  expect(idsOf(shortcutsHolding({ ...none, primary: true }, all))).toEqual(["new-window", "new-incognito-window"]);
  expect(idsOf(shortcutsHolding({ ...none, primary: true, shift: true }, all))).toEqual(["new-incognito-window"]);
  expect(shortcutsHolding({ ...none, primary: true }, undefined)).toEqual([]);
});

test("groupOf and commandName find a command by its ID", () => {
  expect(idsOf(groupOf("find"))).toEqual(["find"]);
  expect(commandName("find")).toBe(strings.settings.shortcutCommands.find);
  expect(commandName("gone")).toBe("gone");
});
