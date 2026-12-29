// The rows of a Browser's tabs, as a window laid out as a stack shows them
// (features/window/layout-mode.ts): the strip draws each as a pill
// (features/strip/strip.tsx), and the canvas as a row of pages
// (features/canvas/canvas.ts). Which row a tab is in is the app's to say
// (src/main/features/tabs/rows.rs), and the order is the Browser's.

import type { BrowserTab } from "@/ipc";
import { sameItems } from "@/utils/settle";

/** Tabs side by side, by the name of their row, and how wide the user made each one's page; null for one never resized. */
export type TabRow = { id: string; tabs: number[]; widths: (number | null)[] };

/**
 * A Browser's tabs by their rows, each row where its first tab is. A peek has no
 * place in one, as it is drawn in front of the tab behind it.
 */
export function rowsOf(tabs: readonly BrowserTab[]): TabRow[] {
  const rows = new Map<string, TabRow>();
  for (const { id, row, width, role } of tabs) {
    if (role !== "listed" && role !== "pin") continue;
    const together = rows.get(row) ?? { id: row, tabs: [], widths: [] };
    rows.set(row, together);
    together.tabs.push(id);
    together.widths.push(width);
  }
  return [...rows.values()];
}

const sameRow = (a: TabRow, b: TabRow) => a.id === b.id && sameItems(a.tabs, b.tabs) && sameItems(a.widths, b.widths);

/** `next`, or `kept` if it says the same. */
export const settleRows = (kept: TabRow[] | undefined, next: TabRow[]) =>
  kept?.length === next.length && kept.every((row, at) => sameRow(row, next[at])) ? kept : next;
