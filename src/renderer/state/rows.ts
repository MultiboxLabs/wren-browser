// The rows of a Browser's tabs, as a window laid out as a stack shows them
// (layout-mode.ts): the strip draws each as a pill (components/strip/strip.tsx),
// and the canvas as a row of pages (components/canvas/canvas.ts). Which row a tab
// is in is the app's to say (src/main/tabs/rows.rs), and the order is the
// Browser's.

import type { BrowserTab } from "@/ipc";

/** Tabs side by side, by the name of their row. */
export type TabRow = { id: string; tabs: number[] };

/**
 * A Browser's tabs by their rows, each row where its first tab is. A peek has no
 * place in one, as it is drawn in front of the tab behind it.
 */
export function rowsOf(tabs: readonly BrowserTab[]): TabRow[] {
  const rows = new Map<string, number[]>();
  for (const { id, row, role } of tabs) {
    if (role !== "listed" && role !== "pin") continue;
    const together = rows.get(row);
    if (together) together.push(id);
    else rows.set(row, [id]);
  }
  return [...rows].map(([id, tabs]) => ({ id, tabs }));
}

/** `next`, or `kept` if it says the same. */
export const settleRows = (kept: TabRow[] | undefined, next: TabRow[]) =>
  kept?.length === next.length &&
  kept.every(({ id, tabs }, at) => id === next[at].id && String(tabs) === String(next[at].tabs))
    ? kept
    : next;
