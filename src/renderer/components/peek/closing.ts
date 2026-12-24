// How a peek closes, however it closes: its <wren-view> gives a picture of
// its last frame (`useClosePicture`), which peek.tsx takes back into where
// it came from. The app tells the page the tab has gone as soon as it has,
// and the picture comes a little after, so tab-view.tsx keeps the closed
// peek on the page meanwhile (`useClosingPeek`): the element holds the
// frame and the tabs behind stay darkened, so nothing shows between the
// two. A peek whose tab behind has closed too has nowhere to go back into,
// and goes at once. So does one not shown as it closed, such as in another
// space.

import { type RefObject, useEffect, useEffectEvent, useLayoutEffect, useState } from "react";
import { PICTURE } from "./motion";
import type { Peek } from "@/ipc";

// The longest a closed peek is kept for its picture, should it never come.
// Wren Runtime gives one within a second, or none.
const PICTURE_WAIT = 1000;

// A closed peek, kept where it was in the window's tabs.
type Closing = { peek: Peek; at: number };

// What closes the picture a <wren-view> gives once nothing takes it, as for
// a closed peek let go before its picture came: nothing draws it then. What
// takes the element again takes this away, so it never closes a picture
// that is drawn.
const closingUntaken = new WeakMap<HTMLWrenViewElement, (event: WrenViewCloseEvent) => void>();

/**
 * Calls `closed` with the picture of its last frame that the <wren-view> in
 * `card` gives as its tab closes, however it closes; it takes the picture,
 * and closes it once drawn. A picture that comes after this is no longer
 * used is closed as it comes. Not `enabled`, it asks for none: a picture costs
 * a copy of the page as its tab closes.
 */
export function useClosePicture(
  card: RefObject<HTMLElement | null>,
  closed: (picture: ImageBitmap | null) => void,
  enabled = true
) {
  const take = useEffectEvent((event: WrenViewCloseEvent) => closed(event.picture));
  useLayoutEffect(() => {
    const element = enabled && card.current?.querySelector("wren-view");
    if (!element) return;
    const untaken = closingUntaken.get(element);
    if (untaken) element.removeEventListener("wrenviewclose", untaken);
    const taking = (event: WrenViewCloseEvent) => take(event);
    element.closePicture = PICTURE;
    element.addEventListener("wrenviewclose", taking);
    return () => {
      element.removeEventListener("wrenviewclose", taking);
      element.closePicture = null;
      const closeUntaken = (event: WrenViewCloseEvent) => event.picture?.close();
      closingUntaken.set(element, closeUntaken);
      element.addEventListener("wrenviewclose", closeUntaken, { once: true });
    };
  }, [card, enabled]);
}

/**
 * The peek to show, `peek` or one that has just closed, and the window's
 * `tabIds` and `peeks` with the closed one's still among them. `pictured`
 * says the peek of a tab has its picture, after which it is no longer
 * kept, as it goes by the picture. One pictured before the app said it had
 * gone is not kept at all.
 */
export function useClosingPeek(peek: Peek | undefined, tabIds: readonly number[], peeks: readonly Peek[]) {
  // The peek and the tabs as they were, to see what changed.
  const [seen, setSeen] = useState({ peek, tabIds });
  const [closing, setClosing] = useState<Closing | null>(null);
  // The peek whose picture came while it was still the app's.
  const [pictured, setPictured] = useState<number | null>(null);

  if (seen.peek !== peek || seen.tabIds !== tabIds) {
    setSeen({ peek, tabIds });
    const before = seen.peek;
    const closed =
      before !== undefined &&
      before.tab !== peek?.tab &&
      !tabIds.includes(before.tab) &&
      tabIds.includes(before.behind) &&
      before.tab !== pictured;
    if (closed) setClosing({ peek: before, at: seen.tabIds.indexOf(before.tab) });
    else if (closing && (peek || !tabIds.includes(closing.peek.behind))) setClosing(null);
  }

  useEffect(() => {
    if (!closing) return;
    const timer = setTimeout(() => setClosing(null), PICTURE_WAIT);
    return () => clearTimeout(timer);
  }, [closing]);

  const kept = !peek && closing && !tabIds.includes(closing.peek.tab) ? closing : null;
  return {
    peek: peek ?? kept?.peek,
    /** Whether the peek shown has closed, and is only kept for its picture. */
    closed: kept !== null,
    tabIds: kept ? [...tabIds.slice(0, kept.at), kept.peek.tab, ...tabIds.slice(kept.at)] : tabIds,
    peeks: kept ? [...peeks, kept.peek] : peeks,
    pictured: (tab: number) => {
      if (closing?.peek.tab === tab) setClosing(null);
      else setPictured(tab);
    }
  };
}
