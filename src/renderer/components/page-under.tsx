// The colour under a tab's page until it draws (`.page-under`, card.css),
// kept until the page's first frame is on screen. Wren Runtime 0.8.1 sets
// <wren-view>'s `:state(drawn)` once the page has sent a frame, a few frames
// before it shows, and the window showed through the card in between. The
// element's `whenDrawn()` answers once a frame is on screen, so the fill is
// `data-held` until it does.
//
// TODO(Wren Runtime): once it sets `:state(drawn)` as the frame shows,
// delete this file, put back `<div className={cn("page-under", peek &&
// "peek-under")} />` in tab-view.tsx, and drop `:not([data-held])` from
// card.css.

import { useEffect, useRef, useState } from "react";
import { hasApp } from "@/ipc";
import { cn } from "@/utils/cn";

// How long to wait before asking again when `whenDrawn()` answers false at
// once: before the tab is in its element, or while its page is crashed or
// discarded.
const RETRY_MS = 100;

/** Before the tab's <wren-view>, in the same box. `peek` gives it a peek's colour (peek/peek.css). */
export function PageUnder({ hidden, peek }: { hidden: boolean; peek: boolean }) {
  const under = useRef<HTMLDivElement>(null);
  const [onScreen, setOnScreen] = useState(false);

  useEffect(() => {
    const view = under.current?.parentElement?.querySelector("wren-view");
    // A hidden page doesn't draw, and `whenDrawn()` answers false for it.
    if (!hasApp || !view || onScreen || hidden) return;
    let stopped = false;
    let retry: ReturnType<typeof setTimeout> | undefined;
    const ask = () => {
      // False with no frame within a second too, as a page loads.
      void view.whenDrawn().then((drawn) => {
        if (stopped) return;
        if (drawn) setOnScreen(true);
        else retry = setTimeout(ask, RETRY_MS);
      });
    };
    ask();
    return () => {
      stopped = true;
      clearTimeout(retry);
    };
  }, [onScreen, hidden]);

  return <div ref={under} data-held={onScreen ? undefined : ""} className={cn("page-under", peek && "peek-under")} />;
}
