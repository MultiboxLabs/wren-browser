// The order the window's tabs were last used in, for the tab switcher: for
// each space, its tabs by the last time each was the active one. Kept for
// as long as the page is; a tab not shown since comes after those that
// were, in the sidebar's order.

import { useLayoutEffect, useRef } from "react";
import { useStableCallback } from "@/hooks/use-stable-callback";
import type { BrowserTab, Peek } from "@/ipc";
import { useReadTabs, useTabShape } from "@/stores/browser";

/** How many of them the switcher shows. */
const MOST_RECENT = 5;

/**
 * The switcher's entries among `tabs`, those in `used` first, last used
 * first, and at most five. A split's two tabs are one entry, named by the one
 * of them used last, and a peek and the tab behind it are one, named by the
 * tab behind, as the switcher shows each as one: that tab shows its peek as it
 * is chosen (src/main/features/peeks/).
 */
export function recentEntries(
  used: readonly number[],
  tabs: readonly Pick<BrowserTab, "id" | "split">[],
  peeks: readonly Pick<Peek, "tab" | "behind">[]
): number[] {
  const seen = new Set(used);
  const order = [...used, ...tabs.map(({ id }) => id).filter((id) => !seen.has(id))];
  const behind = new Map(peeks.map((peek) => [peek.tab, peek.behind]));
  const split = new Map(tabs.map((tab) => [tab.id, tab.split]));
  // Each entry once: a split by its ID, and any other tab by its own.
  const entries = new Set<number | string>();
  return order
    .map((id) => behind.get(id) ?? id)
    .filter((id) => {
      const entry = split.get(id) ?? id;
      if (entries.has(entry)) return false;
      entries.add(entry);
      return true;
    })
    .slice(0, MOST_RECENT);
}

/**
 * How far from the first entry the switcher starts, opened by a step of `by`:
 * on the tab used before the active one or, with no tab active, as in an
 * empty space beside open tabs, on the one used last.
 */
export const firstStep = (by: number, active: number | null) => (active === null && by > 0 ? by - 1 : by);

/** What reads the entries of the space the window is on (`recentEntries`), the active tab's first if one is, and which is active; the same each time. */
export function useRecentTabs() {
  const { space, active } = useTabShape();
  // Each space's tabs, last used first; closed ones too, until the next read.
  const used = useRef(new Map<number, number[]>());
  // The tabs as they are when read, which a change to them doesn't draw again.
  const readTabs = useReadTabs();
  useLayoutEffect(() => {
    if (space === null || active === null) return;
    const list = used.current.get(space) ?? [];
    used.current.set(space, [active, ...list.filter((id) => id !== active)]);
  }, [space, active]);

  return useStableCallback(() => {
    const { space, tabs, active, peeks } = readTabs();
    if (space === null) return { entries: [], active };
    const open = new Set(tabs.map(({ id }) => id));
    const kept = (used.current.get(space) ?? []).filter((id) => open.has(id));
    used.current.set(space, kept);
    return { entries: recentEntries(kept, tabs, peeks), active };
  });
}
