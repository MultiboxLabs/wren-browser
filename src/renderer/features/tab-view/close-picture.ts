// The picture of its last frame that a <wren-view> gives as its tab closes,
// however it closes, by which a peek goes back to where it came from
// (features/peek/) and a page leaves a stack's canvas (features/canvas/).

import { type RefObject, useEffectEvent, useLayoutEffect } from "react";

/** Full-size captures for closing and expanding stay inside Wren's UI, even on pages that forbid screenshots. */
export const PICTURE: WrenViewCaptureOptions = { ignorePolicy: true };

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
    return element ? takeFrom(element, (event) => take(event)) : undefined;
  }, [card, enabled]);
}

// Asks `element` for its picture and gives it to `taking`, until what it
// returns is called.
function takeFrom(element: HTMLWrenViewElement, taking: (event: WrenViewCloseEvent) => void) {
  const untaken = closingUntaken.get(element);
  if (untaken) element.removeEventListener("wrenviewclose", untaken);
  element.closePicture = PICTURE;
  element.addEventListener("wrenviewclose", taking);
  return () => {
    element.removeEventListener("wrenviewclose", taking);
    element.closePicture = null;
    const closeUntaken = (event: WrenViewCloseEvent) => event.picture?.close();
    closingUntaken.set(element, closeUntaken);
    element.addEventListener("wrenviewclose", closeUntaken, { once: true });
  };
}
