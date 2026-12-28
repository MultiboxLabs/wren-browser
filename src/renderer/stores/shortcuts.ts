// The commands Settings' Shortcuts pane lists, by what they act on, under
// the names it gives them, and each one's key and preference as the main
// process has them (src/main/shortcuts/). Every window follows those, for
// the labels that show a command's key. The main process decides whether a
// command may have a key, and the pane asks it as it records one.

import { useSyncExternalStore } from "react";
import { follow, hasApp, type Preference, type Shortcut, shortcuts } from "@/ipc";
import { strings } from "@/strings";
import type { Modifiers } from "@/utils/shortcut";

/** Who can get a command's key, as the menu names each. */
export const preferenceOptions: { id: Preference; label: string }[] = [
  { id: "site", label: strings.settings.shortcuts.preferSite },
  { id: "wren", label: strings.settings.shortcuts.preferWren }
];

/** A command of the pane's, by the main process's ID (src/main/shortcuts/commands.rs), under its name. */
export type ShortcutCommand = { id: string; name: string };

/** Commands that act on one kind of thing, such as windows or tabs, under its name. */
export type ShortcutGroup = { title: string; commands: ShortcutCommand[] };

/**
 * The commands with shortcuts, by what they act on. Each of the main
 * process's is here once, which a test in src/main/shortcuts/commands.rs
 * checks. A main menu item's command has the item's name.
 */
export const SHORTCUT_GROUPS: ShortcutGroup[] = [
  {
    title: strings.settings.shortcuts.windows,
    commands: [
      { id: "new-window", name: strings.menus.file.newWindow },
      { id: "new-incognito-window", name: strings.menus.file.newIncognitoWindow },
      { id: "new-mini-wren", name: strings.menus.file.newMiniWren },
      { id: "close-window", name: strings.menus.file.closeWindow },
      { id: "toggle-sidebar", name: strings.menus.view.toggleSidebar },
      { id: "toggle-address-bar", name: strings.menus.view.toggleAddressBar }
    ]
  },
  {
    title: strings.settings.shortcuts.tabs,
    commands: [
      { id: "new-tab", name: strings.menus.file.newTab },
      { id: "open-command-bar", name: strings.settings.shortcutCommands.openCommandBar },
      { id: "open-as-tab", name: strings.menus.file.openAsTab },
      { id: "close-tab", name: strings.menus.file.closeTab },
      { id: "duplicate-tab", name: strings.menus.tab.duplicateTab },
      { id: "move-tab-up", name: strings.menus.tab.moveTabUp },
      { id: "move-tab-down", name: strings.menus.tab.moveTabDown },
      { id: "move-tab-left", name: strings.menus.tab.moveTabLeft },
      { id: "move-tab-right", name: strings.menus.tab.moveTabRight },
      { id: "move-tab-to-row-above", name: strings.menus.tab.moveTabToRowAbove },
      { id: "move-tab-to-row-below", name: strings.menus.tab.moveTabToRowBelow },
      { id: "widen-page", name: strings.menus.tab.widenPage },
      { id: "narrow-page", name: strings.menus.tab.narrowPage },
      { id: "reopen-closed-tab", name: strings.settings.shortcutCommands.reopenClosedTab }
    ]
  },
  {
    title: strings.settings.shortcuts.tabSwitching,
    commands: [
      { id: "tab-switcher-forward", name: strings.settings.shortcutCommands.tabSwitcherForward },
      { id: "tab-switcher-back", name: strings.settings.shortcutCommands.tabSwitcherBack },
      { id: "select-next-tab", name: strings.menus.chromium.selectNextTab },
      { id: "select-previous-tab", name: strings.menus.chromium.selectPreviousTab }
    ]
  },
  {
    title: strings.settings.shortcuts.spaces,
    // The space at each place in the Spaces menu, which follows the Library's order.
    commands: [
      { id: "space-1", name: strings.settings.shortcutCommands.switchToSpace({ number: 1 }) },
      { id: "space-2", name: strings.settings.shortcutCommands.switchToSpace({ number: 2 }) },
      { id: "space-3", name: strings.settings.shortcutCommands.switchToSpace({ number: 3 }) },
      { id: "space-4", name: strings.settings.shortcutCommands.switchToSpace({ number: 4 }) },
      { id: "space-5", name: strings.settings.shortcutCommands.switchToSpace({ number: 5 }) },
      { id: "space-6", name: strings.settings.shortcutCommands.switchToSpace({ number: 6 }) },
      { id: "space-7", name: strings.settings.shortcutCommands.switchToSpace({ number: 7 }) },
      { id: "space-8", name: strings.settings.shortcutCommands.switchToSpace({ number: 8 }) },
      { id: "space-9", name: strings.settings.shortcutCommands.switchToSpace({ number: 9 }) }
    ]
  },
  {
    title: strings.settings.shortcuts.page,
    commands: [
      { id: "back", name: strings.settings.shortcutCommands.goBack },
      { id: "back-alternate", name: strings.settings.shortcutCommands.goBackAlternate },
      { id: "forward", name: strings.settings.shortcutCommands.goForward },
      { id: "forward-alternate", name: strings.settings.shortcutCommands.goForwardAlternate },
      { id: "reload", name: strings.settings.shortcutCommands.reload },
      { id: "force-reload", name: strings.settings.shortcutCommands.forceReload },
      { id: "stop", name: strings.settings.shortcutCommands.stopLoading },
      { id: "copy-url", name: strings.settings.shortcutCommands.copyUrl },
      { id: "find", name: strings.settings.shortcutCommands.find },
      { id: "find-next", name: strings.settings.shortcutCommands.findNext },
      { id: "find-previous", name: strings.settings.shortcutCommands.findPrevious },
      { id: "zoom-in", name: strings.settings.shortcutCommands.zoomIn },
      { id: "zoom-out", name: strings.settings.shortcutCommands.zoomOut },
      { id: "reset-zoom", name: strings.settings.shortcutCommands.resetZoom },
      { id: "save-page", name: strings.settings.shortcutCommands.savePageAs },
      { id: "print", name: strings.settings.shortcutCommands.print },
      { id: "developer-tools", name: strings.settings.shortcutCommands.toggleDeveloperTools }
    ]
  },
  {
    title: strings.common.app.name,
    commands: [
      { id: "show-settings", name: strings.settings.shortcutCommands.openSettings },
      { id: "show-downloads", name: strings.settings.shortcutCommands.showDownloads },
      { id: "history", name: strings.settings.shortcutCommands.showFullHistory }
    ]
  }
];

// The groups with the commands `keeps` keeps, without a group left empty.
const groupsKeeping = (keeps: (command: ShortcutCommand, group: ShortcutGroup) => boolean) =>
  SHORTCUT_GROUPS.map((group) => ({
    ...group,
    commands: group.commands.filter((command) => keeps(command, group))
  })).filter((group) => group.commands.length > 0);

/**
 * The groups as a search for `text` in the pane finds them: a group whose
 * title has it whole, and in each other, the commands whose names have it.
 * All of them for no text.
 */
export function searchShortcuts(text: string): ShortcutGroup[] {
  const search = text.trim().toLowerCase();
  const has = (name: string) => name.toLowerCase().includes(search);
  return groupsKeeping((command, group) => has(group.title) || has(command.name));
}

/**
 * The commands whose keys, as `all` has them, hold every modifier in
 * `held`, and maybe more: with ⌘ held, ⌘N and ⇧⌘N alike.
 */
export function shortcutsHolding(held: Modifiers, all: ReadonlyMap<string, Shortcut> | undefined): ShortcutGroup[] {
  const modifiers = Object.keys(held) as (keyof Modifiers)[];
  return groupsKeeping(({ id }) => {
    const keys = all?.get(id)?.keys;
    return !!keys && modifiers.every((modifier) => !held[modifier] || keys[modifier]);
  });
}

/** Command `id` alone, in its group. */
export const groupOf = (id: string): ShortcutGroup[] => groupsKeeping((command) => command.id === id);

/** The name of command `id`, as the pane lists it. */
export const commandName = (id: string) =>
  SHORTCUT_GROUPS.flatMap(({ commands }) => commands).find((command) => command.id === id)?.name ?? id;

// The commands as the main process said last, by ID, followed while any
// component reads them; none until it says.
let known: ReadonlyMap<string, Shortcut> | undefined;
let stopFollowing: (() => void) | undefined;
const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
  listeners.add(listener);
  if (hasApp && !stopFollowing) {
    stopFollowing = follow(shortcuts.get, shortcuts.onChanged, (all) => {
      known = new Map(all.map((shortcut) => [shortcut.id, shortcut]));
      for (const listener of listeners) listener();
    });
  }
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) {
      stopFollowing?.();
      stopFollowing = undefined;
    }
  };
}

/** Command `id` as it is now: its key, its preference and whether either differs from its default. None until the main process says. */
export const useShortcut = (id: string) => useSyncExternalStore(subscribe, () => known?.get(id));

/** Every command as it is now, by ID. None until the main process says. */
export const useShortcuts = () => useSyncExternalStore(subscribe, () => known);
