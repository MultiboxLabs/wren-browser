// The pills and their tabs slide to their new places as a tab is moved, by a drag
// or a key. Tabs that come or go do not: then the rest are simply there.

import { type RefObject, useLayoutEffect, useRef } from "react";
import type { TabRow } from "@/stores/rows";
import { cssEase, EASE_OUT, prefersReducedMotion } from "@/utils/motion";
import { PILL_MARK, TILE_MARK } from "./drag";

/** As long as a page takes to its new place on the canvas (canvas/resizing.ts). */
const TIMING: KeyframeAnimationOptions = { duration: 140, easing: cssEase(EASE_OUT) };

const tabsIn = (rows: readonly TabRow[]) => String(rows.flatMap(({ tabs }) => tabs).toSorted((a, b) => a - b));

/** Slides what `scroller` holds as `rows` has the same tabs in other places. It is what their places are measured in, so it is positioned, and nothing in it is. */
export function useStripSlide(scroller: RefObject<HTMLElement | null>, rows: readonly TabRow[]) {
  const was = useRef<{ tabs: string; tops: Map<string, number> } | null>(null);
  useLayoutEffect(() => {
    // Their places as laid out, which a slide under way does not change.
    const read = (mark: string) =>
      [...(scroller.current?.querySelectorAll<HTMLElement>(`[${mark}]`) ?? [])].map((element) => ({
        element,
        key: `${mark}=${element.getAttribute(mark)}`,
        top: element.offsetTop
      }));
    const [pills, tiles] = [read(PILL_MARK), read(TILE_MARK)];
    const before = was.current;
    const now = { tabs: tabsIn(rows), tops: new Map([...pills, ...tiles].map(({ key, top }) => [key, top])) };
    was.current = now;
    if (!before || before.tabs !== now.tabs || prefersReducedMotion()) return;
    const moved = ({ key, top }: { key: string; top: number }) => (before.tops.get(key) ?? top) - top;
    const slide = (element: HTMLElement, by: number) => {
      if (by !== 0) element.animate([{ transform: `translateY(${by}px)` }, { transform: "none" }], TIMING);
    };
    for (const pill of pills) {
      const by = moved(pill);
      slide(pill.element, by);
      // A tile slides within its pill, by what that does not take it.
      for (const tile of tiles) if (pill.element.contains(tile.element)) slide(tile.element, moved(tile) - by);
    }
  }, [rows]);
}
