// A setting the window's layout follows, such as Window Margins or where the
// address shows: read as the window opens, and followed as it changes, here
// or in another window. They are read once for every setting asked for
// here, so what is drawn later has them from its first frame. What shows or
// changes the settings themselves goes by `useSettings` (settings.ts).

import { useSyncExternalStore } from "react";
import { follow, hasApp, type Settings, settings } from "@/ipc";
import { logFailureThen } from "@/utils/log";

// Undefined until the app says, and null if it couldn't.
let kept: Settings | null | undefined;
let following = false;
const readers = new Set<() => void>();

function subscribe(read: () => void) {
  readers.add(read);
  // From the first that asks, for as long as the page is there.
  if (hasApp && !following) {
    following = true;
    follow<Settings | null>(
      () => settings.get().catch(logFailureThen(() => null)),
      settings.onChanged,
      (values) => {
        kept = values;
        for (const read of readers) read();
      }
    );
  }
  return () => {
    readers.delete(read);
  };
}

/** The setting `key`: undefined until the app says, and `fallback` with no app or if it can't say. */
export function useWindowSetting<K extends keyof Settings>(key: K, fallback: Settings[K]): Settings[K] | undefined {
  return useSyncExternalStore(subscribe, () => (!hasApp || kept === null ? fallback : kept?.[key]));
}
