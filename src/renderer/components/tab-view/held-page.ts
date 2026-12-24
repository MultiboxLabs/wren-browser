// A page that keeps one size of its own as its card takes a new one (`Held`,
// placement.ts), so that Chromium lays it out once and not for each frame. The
// card moves once the page has drawn at that size.

import { type RefObject, useEffect, useEffectEvent } from "react";
import type { Held } from "./placement";

/** The longest a card waits for its page to draw, in milliseconds: a slow one shows its colour where it widens. */
const DRAWN_WAIT = 60;

/** Says, by `onDrawn`, that the page in `slot` has drawn at the size it is held at. */
export function useHeldPage(slot: RefObject<HTMLElement | null>, held: Held | undefined, onDrawn: () => void) {
  const drawn = useEffectEvent(onDrawn);
  const by = held?.by;
  useEffect(() => {
    const view = by && slot.current?.querySelector("wren-view");
    if (!view) return;
    let over = false;
    const once = () => {
      if (!over) drawn();
      over = true;
    };
    const timer = setTimeout(once, DRAWN_WAIT);
    // Laid out now, so the size it waits for is the new one.
    view.getBoundingClientRect();
    view.whenDrawn().then(once, once);
    return () => {
      over = true;
      clearTimeout(timer);
    };
  }, [slot, by]);
}
