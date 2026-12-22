// The colour along the top of a tab's page, which the address bar atop it is
// drawn in (components/address/page-bar.tsx). The app reads it from the page's
// pixels (src/main/tabs/top_colour.rs).

import { useEffect, useState } from "react";
import { browser, hasApp } from "@/ipc";
import { logFailure } from "@/utils/log";

/**
 * The colour along the top of the tab's page, as "#rrggbb", followed while
 * `shown`; null until the app says. What a hidden tab's was stays, so its bar
 * comes back in it.
 */
export function useTopColour(tab: number, shown: boolean) {
  const [colour, setColour] = useState<string | null>(null);
  useEffect(() => {
    if (!hasApp || !shown) return;
    const stop = browser.onTopColour((top) => {
      if (top.tab === tab) setColour(top.colour);
    });
    void browser.followTopColour(tab, true).catch(logFailure);
    return () => {
      stop();
      void browser.followTopColour(tab, false).catch(logFailure);
    };
  }, [tab, shown]);
  return colour;
}
