import { logFailure } from "@/utils/log";

/**
 * Keeps `set` to a value the app keeps: the page asks for it once, and hears
 * it whenever it changes. A change heard before the answer is newer, so the
 * answer is dropped. `failed` hears why the page could not be answered, which
 * is logged unless the caller expects it (`noBrowserYet`). Returns what stops
 * the listening.
 */
export function follow<T>(
  ask: () => Promise<T>,
  listen: (listener: (value: T) => void) => () => void,
  set: (value: T) => void,
  failed: (error: unknown) => void = logFailure
) {
  let heard = false;
  const stop = listen((value) => {
    heard = true;
    set(value);
  });
  ask().then((value) => heard || set(value), failed);
  return stop;
}

/**
 * For `follow`, where the app answers from the Browser in front
 * (`with_browser`, src/main/ipc/page.rs): the call fails while the window has
 * none, as one that has just opened, and the message follows once it has.
 */
export const noBrowserYet = () => {};
