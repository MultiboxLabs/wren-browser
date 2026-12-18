// The commands' keys, as the main process has them (src/main/shortcuts/):
// every window reads them for the labels that show one, and Settings'
// Shortcuts pane changes them. src/main/ipc/shortcuts.rs is the app's side.

import type {
  DbKeys,
  DbPreference,
  ShortcutsOwner,
  ShortcutsPrefer,
  ShortcutsRecord,
  ShortcutsRecorded,
  ShortcutsShortcut
} from "./types.generated";

/** A key and the modifiers held with it, as Wren Runtime's shortcut list names them: `key` is one character, a letter in lower case, or a key's name, such as "ArrowUp" or "F5". `primary` is ⌘ on the Mac and Ctrl elsewhere, and `control` the Mac's ⌃. */
export type Keys = DbKeys;

/** Who gets a command's key when a site uses it too. */
export type Preference = DbPreference;

/** A command, by its ID, as it is now. */
export type Shortcut = ShortcutsShortcut;

/** What became of the keys asked for a command: it has them, another command `by` has them, or Wren keeps them for itself. */
export type Recorded = ShortcutsRecorded;

/** What has some keys now: command `id`, Wren itself, or nothing. */
export type Owner = ShortcutsOwner;

export const shortcuts = {
  get: () => wren.invoke<Shortcut[]>("shortcuts.get"),
  /** A command changed, in the Settings window. */
  onChanged: (listener: (shortcuts: Shortcut[]) => void) => wren.on<Shortcut[]>("shortcuts.changed", listener),
  /** Gives command `id` `keys`, or no key (the Settings window). */
  record: (id: string, keys: Keys | null) =>
    wren.invoke<Recorded>("shortcuts.record", { id, keys } satisfies ShortcutsRecord),
  /** What has `keys` now (the Settings window). */
  owner: (keys: Keys) => wren.invoke<Owner>("shortcuts.owner", keys),
  /** Sets who gets command `id`'s key when a site uses it too (the Settings window). */
  prefer: (id: string, preference: Preference) =>
    wren.invoke<null>("shortcuts.prefer", { id, preference } satisfies ShortcutsPrefer),
  /** Takes command `id` back to its default key and preference (the Settings window). */
  restoreDefault: (id: string) => wren.invoke<null>("shortcuts.restoreDefault", id),
  /** Says the Settings window records a key, or stopped, so that every key reaches it while it does. */
  setRecording: (on: boolean) => wren.invoke<null>("shortcuts.setRecording", on)
};
