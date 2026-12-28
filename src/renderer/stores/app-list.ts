// A list the app keeps, of which it says only that it changed, as it does of
// the spaces and the profiles: read again each time, and kept once for the
// whole page, as an `appValue` is.

import { hasApp } from "@/ipc";
import { logFailureThen } from "@/utils/log";
import { settle } from "@/utils/settle";
import { kept } from "./app-value";

export type AppList<T> = {
  /** Null until it is first read. */
  list: T[] | null;
  /** The last reading failed. The list is still the last one read, if one was. */
  failed: boolean;
};

const sameText = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/**
 * Keeps the list that `ask` reads, from when it is first read, and reads it
 * again as `changed` tells. An item that says what it said before stays the
 * object it was. With no `app`, there is nothing to wait for, and it is empty.
 */
export function appList<T extends { id: unknown }>(
  ask: () => Promise<T[]>,
  changed: (listener: () => void) => () => void,
  app = hasApp
) {
  const shown = kept<AppList<T>>(
    { list: app ? null : [], failed: false },
    (was, next) => was.list === next.list && was.failed === next.failed
  );
  /** Changes the list here, for what is known of it before the app says. */
  const change = (next: (list: T[]) => T[]) => {
    const { list, failed } = shown.get();
    if (list) shown.set({ list: settle(list, next(list), sameText), failed });
  };
  // Two readings can be on their way at once, and only the last to be asked
  // for says how things are.
  let last = 0;
  /** Reads it again. */
  const reload = async () => {
    const reading = ++last;
    shown.set({ ...shown.get(), failed: false });
    const list = await ask().catch(logFailureThen(() => null));
    if (reading !== last) return;
    const was = shown.get().list;
    shown.set(list ? { list: settle(was ?? undefined, list, sameText), failed: false } : { list: was, failed: true });
  };
  let following = !app;
  const subscribe = (listener: () => void) => {
    if (!following) {
      following = true;
      changed(() => void reload());
      void reload();
    }
    return shown.subscribe(listener);
  };
  return { ...shown, subscribe, change, reload };
}
