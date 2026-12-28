// Each command's key and preference as the main process has them
// (src/main/features/shortcuts/). Every window follows them, for the labels
// that show a command's key. The main process decides whether a command may
// have a key, and Settings' Shortcuts pane asks it as it records one.

import { type Shortcut, shortcuts } from "@/ipc";
import { appValue, useKept } from "./app-value";

// By command ID.
const byId = (all: Shortcut[]): ReadonlyMap<string, Shortcut> => new Map(all.map((each) => [each.id, each]));
const known = appValue<ReadonlyMap<string, Shortcut> | undefined>({
  ask: () => shortcuts.get().then(byId),
  listen: (listener) => shortcuts.onChanged((all) => listener(byId(all))),
  initial: undefined
});

/** Command `id` as it is now: its key, its preference and whether either differs from its default. None until the main process says. */
export const useShortcut = (id: string) => useKept(known, (all) => all?.get(id));

/** Every command as it is now, by ID. None until the main process says. */
export const useShortcuts = () => useKept(known);
