// The app's windows as they are now, asked for again and again while the page
// is seen. A message for each change would need a sender wherever a window, a
// Browser or a tab changes, and one left out would show here as a bug
// elsewhere.

import { visualiser } from "@/ipc";
import type { VisualisedWindow } from "@/ipc";
import { appValue } from "@/stores/app-value";
import { logFailure } from "@/utils/log";

const ASK_EVERY_MS = 500;

/** Null until the app has said. */
export const windows = appValue<VisualisedWindow[] | null>({
  ask: visualiser.windows,
  listen: (listener) => {
    let asking = false;
    const timer = setInterval(() => {
      if (asking || document.hidden) return;
      asking = true;
      visualiser
        .windows()
        .then(listener, logFailure)
        .finally(() => (asking = false));
    }, ASK_EVERY_MS);
    return () => clearInterval(timer);
  },
  initial: null,
  // Most answers say what the last did, and draw nothing again.
  same: (was, next) => JSON.stringify(was) === JSON.stringify(next)
});
