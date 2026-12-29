// The keys and menu items that go from tab to tab of the canvas, from row to row,
// and resize the active page (`CanvasStep`). The page takes them, as it has the
// rows and what shows of them. Those that move a tab are the app's
// (src/main/features/tabs/rows.rs).

import { type RefObject, useEffect, useEffectEvent } from "react";
import { browser, canvas, type CanvasStep, hasApp } from "@/ipc";
import { logFailure } from "@/utils/log";
import { type Row, stepWidth } from "./layout";

/** Takes the steps from `shown`, a tab of `row`. `last` has the tab each row last showed, by the row's ID. */
export function useSteps(
  rows: readonly Row[],
  row: Row | null,
  shown: number | null,
  last: RefObject<Map<string, number>>
) {
  // Row Above and Row Below stop at the ends, and the tabs of a row go round.
  const step = useEffectEvent(({ step, by }: CanvasStep) => {
    if (!row || shown === null) return;
    const at = row.tabs.indexOf(shown);
    if (step === "width") {
      const width = stepWidth(row.widths[at], by);
      if (width !== row.widths[at]) canvas.setWidth(shown, width).catch(logFailure);
      return;
    }
    let goes: number | undefined;
    if (step === "tab") goes = row.tabs.at((at + by) % row.tabs.length);
    else {
      const next = rows[row.at + by];
      const left = next && last.current.get(next.id);
      goes = left !== undefined && next.tabs.includes(left) ? left : next?.tabs[0];
    }
    if (goes !== undefined && goes !== shown) browser.activate(goes).catch(logFailure);
  });
  useEffect(() => (hasApp ? canvas.onStep(step) : undefined), []);
}
