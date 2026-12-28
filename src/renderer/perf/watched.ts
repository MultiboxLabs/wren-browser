// The window's Browser as the performance run (run.tsx) last saw it
// committed, when the message it committed for came, and the run's waits
// on it.

import type { useBrowser } from "@/stores/browser";
import { receivedAt } from "./measure";

export type BrowserState = ReturnType<typeof useBrowser>;

let state: BrowserState | null = null;
let heardAt: number | null = null;
const waiting = new Set<() => void>();

/** The page committed `current`: in a layout effect, before the frame that shows it. */
export function committed(current: BrowserState) {
  state = current;
  heardAt = receivedAt();
  waiting.forEach((wake) => wake());
}

/** The Browser as last committed; the run reads it once `until` has said it is there. */
export const current = () => state!;

/** When the message of the last commit came, or null if it was for something else. */
export const lastHeardAt = () => heardAt;

/** The page's state once `ready` holds of it, or a failure after `timeout`. */
export function until(ready: (state: BrowserState) => boolean, timeout = 10_000) {
  return new Promise<BrowserState>((resolve, reject) => {
    const check = () => {
      if (!state || !ready(state)) return;
      done();
      resolve(state);
    };
    const timer = setTimeout(() => {
      done();
      reject(new Error(`Timed out waiting for the page, after ${timeout} ms.`));
    }, timeout);
    const done = () => {
      clearTimeout(timer);
      waiting.delete(check);
    };
    waiting.add(check);
    check();
  });
}
