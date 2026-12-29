// The colour along the top of a tab's page, which the address bar atop it is
// drawn in (features/address/page-bar.tsx). The app reads it from the page's
// pixels (src/main/features/tabs/top_colour.rs), for one follower of each tab, its slot
// (features/tab-view/tab-slot.tsx). What it says is kept here, by tab, for all
// that is drawn on that bar. With Match Page Colour off, no page is followed and
// no bar has a colour of its page's.

import { useEffect, useSyncExternalStore } from "react";
import { browser, hasApp } from "@/ipc";
import { logFailure } from "@/utils/log";
import { useMatchPageColour } from "./address-bar";
import { useTab } from "@/stores/browser";

const colours = new Map<number, string>();
const readers = new Set<() => void>();

function keep(tab: number, colour: string) {
  colours.set(tab, colour);
  for (const read of readers) read();
}

function subscribe(read: () => void) {
  readers.add(read);
  return () => {
    readers.delete(read);
  };
}

/**
 * Follows the colour along the top of the tab's page while its bar is `shown`.
 * What a hidden tab's was stays until its slot goes, so its bar comes back in it.
 */
export function useFollowTopColour(tab: number, shown: boolean) {
  const matches = useMatchPageColour();
  const follows = matches && shown;
  useEffect(() => {
    if (!hasApp || !follows) return;
    const stop = browser.onTopColour((top) => {
      if (top.tab === tab) keep(tab, top.colour);
    });
    void browser.followTopColour(tab, true).catch(logFailure);
    return () => {
      stop();
      void browser.followTopColour(tab, false).catch(logFailure);
    };
  }, [tab, follows]);
  useEffect(
    () => () => {
      colours.delete(tab);
    },
    [tab]
  );
}

/**
 * The colour of the address bar atop the tab's page, as "#rrggbb": null, for the
 * space's own look, until the app says, with Match Page Colour off, and for a
 * crashed tab, which shows Wren's own page and not the one the colour was read from.
 */
export function useBarColour(id: number | null): string | null {
  const matches = useMatchPageColour();
  const tab = useTab(id);
  const colour = useSyncExternalStore(subscribe, () => (id === null ? undefined : colours.get(id)));
  return matches && tab && !tab.crashed ? (colour ?? null) : null;
}
