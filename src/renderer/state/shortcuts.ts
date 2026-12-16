// The main menu's shortcuts, as Settings' Shortcuts pane shows and changes
// them: each command with the keys Wren gives it and whether a site that
// uses the same keys gets them first, as src/main/menus/shortcuts.rs has
// them. They are placeholders: a change is kept in this page alone, until
// the window closes, and no key in Wren changes with it. Real shortcuts
// would come from the main process, and this file is the one to change.

import { useSyncExternalStore } from "react";
import { strings } from "@/strings";
import type { Keys } from "@/ipc";
import { sameKeys } from "@/utils/shortcut";

/** Who gets a shortcut that a site uses too. */
export type Preference = "site" | "wren";

/** Who can get a shortcut, as the menu names each. */
export const preferenceOptions: { id: Preference; label: string }[] = [
  { id: "site", label: strings.settings.shortcuts.preferSite },
  { id: "wren", label: strings.settings.shortcuts.preferWren }
];

/**
 * A command of the main menu, by its item's ID, with the key Wren gives it,
 * and `prefers`, who gets that key when a site uses it too: Wren for the
 * few Wren keeps from pages, the site for the rest.
 */
export type ShortcutCommand = { id: string; name: string; byDefault: Keys; prefers: Preference };

/** Commands that act on one kind of thing, such as windows or tabs, under its name. */
export type ShortcutGroup = { title: string; commands: ShortcutCommand[] };

/** The commands with shortcuts, by what they act on. Their IDs are their main menu items' (src/main/menus/main_menu.rs). */
export const SHORTCUT_GROUPS: ShortcutGroup[] = [
  {
    title: strings.settings.shortcuts.windows,
    commands: [
      { id: "new-window", name: strings.menus.file.newWindow, byDefault: { key: "n", primary: true }, prefers: "wren" },
      {
        id: "new-incognito-window",
        name: strings.menus.file.newIncognitoWindow,
        byDefault: { key: "n", primary: true, shift: true },
        prefers: "wren"
      },
      {
        id: "new-mini-wren",
        name: strings.menus.file.newMiniWren,
        byDefault: { key: "n", primary: true, alt: true },
        prefers: "site"
      },
      {
        id: "close-window",
        name: strings.menus.file.closeWindow,
        byDefault: { key: "w", primary: true, shift: true },
        prefers: "wren"
      },
      {
        id: "toggle-sidebar",
        name: strings.menus.view.toggleSidebar,
        byDefault: { key: "s", primary: true },
        prefers: "site"
      },
      {
        id: "toggle-address-bar",
        name: strings.menus.view.toggleAddressBar,
        byDefault: { key: "d", primary: true, shift: true },
        prefers: "site"
      }
    ]
  },
  {
    title: strings.settings.shortcuts.tabs,
    commands: [
      { id: "new-tab", name: strings.menus.file.newTab, byDefault: { key: "t", primary: true }, prefers: "wren" },
      {
        id: "open-location",
        name: strings.menus.file.openCommandBar,
        byDefault: { key: "l", primary: true },
        prefers: "site"
      },
      {
        id: "open-as-tab",
        name: strings.menus.file.openAsTab,
        byDefault: { key: "o", primary: true },
        prefers: "site"
      },
      {
        id: "duplicate-tab",
        name: strings.menus.tab.duplicateTab,
        byDefault: { key: "d", alt: true, shift: true },
        prefers: "site"
      },
      {
        id: "move-tab-up",
        name: strings.menus.tab.moveTabUp,
        byDefault: { key: "ArrowUp", primary: true, alt: true },
        prefers: "site"
      },
      {
        id: "move-tab-down",
        name: strings.menus.tab.moveTabDown,
        byDefault: { key: "ArrowDown", primary: true, alt: true },
        prefers: "site"
      },
      { id: "close-tab", name: strings.menus.file.closeTab, byDefault: { key: "w", primary: true }, prefers: "wren" }
    ]
  },
  {
    title: strings.settings.shortcuts.page,
    commands: [
      { id: "back", name: strings.menus.history.back, byDefault: { key: "[", primary: true }, prefers: "site" },
      {
        id: "copy-url",
        name: strings.menus.edit.copyUrl,
        byDefault: { key: "c", primary: true, shift: true },
        prefers: "site"
      }
    ]
  },
  {
    title: strings.common.app.name,
    commands: [
      {
        id: "show-settings",
        name: strings.menus.app.settings,
        byDefault: { key: ",", primary: true },
        prefers: "site"
      },
      {
        id: "show-downloads",
        name: strings.menus.window.downloads,
        byDefault: { key: "l", primary: true, alt: true },
        prefers: "site"
      }
    ]
  }
];

const COMMANDS = SHORTCUT_GROUPS.flatMap(({ commands }) => commands);

// What has changed so far, by the command's ID: the keys chosen in place of
// its default's, null for none, and who it prefers in place of its default.
type Changes = { keys: ReadonlyMap<string, Keys | null>; preferences: ReadonlyMap<string, Preference> };

let changes: Changes = { keys: new Map(), preferences: new Map() };
const listeners = new Set<() => void>();

function change(next: Partial<Changes>) {
  changes = { ...changes, ...next };
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

const keysOf = (from: Changes, command: ShortcutCommand) =>
  from.keys.has(command.id) ? (from.keys.get(command.id) ?? null) : command.byDefault;

/**
 * `command` as it is now: its keys, its default's, others or none (null);
 * who gets them when a site uses them too; and whether either differs from
 * its default.
 */
export function useShortcut(command: ShortcutCommand) {
  const now = useSyncExternalStore(subscribe, () => changes);
  return {
    keys: keysOf(now, command),
    preference: now.preferences.get(command.id) ?? command.prefers,
    changed: now.keys.has(command.id) || now.preferences.has(command.id)
  };
}

/** Gives `command` other keys, or none. Its default's keys take it back to its default. */
export function chooseKeys(command: ShortcutCommand, chosen: Keys | null) {
  const keys = new Map(changes.keys);
  if (chosen && sameKeys(chosen, command.byDefault)) keys.delete(command.id);
  else keys.set(command.id, chosen);
  change({ keys });
}

/** Sets who gets `command`'s keys when a site uses them too. */
export function choosePreference(command: ShortcutCommand, preference: Preference) {
  const preferences = new Map(changes.preferences);
  if (preference === command.prefers) preferences.delete(command.id);
  else preferences.set(command.id, preference);
  change({ preferences });
}

/** Takes `command` back to its default keys and preference. */
export function restoreDefault(command: ShortcutCommand) {
  const keys = new Map(changes.keys);
  const preferences = new Map(changes.preferences);
  keys.delete(command.id);
  preferences.delete(command.id);
  change({ keys, preferences });
}

/** The command other than `command` that has `keys` now, if one does. */
export const commandWith = (keys: Keys, command: ShortcutCommand) =>
  COMMANDS.find((other) => {
    const its = keysOf(changes, other);
    return other.id !== command.id && its !== null && sameKeys(its, keys);
  });
