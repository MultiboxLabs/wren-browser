// The platform's own window buttons, where it has ones that Wren places
// (macOS): in the sidebar's top row (sidebar/motion.ts), in the top bar, where
// the window has one (features/window/window-buttons.ts), or in a Mini Wren's
// toolbar. One of them places them at a time.

import { cancelFrame, frame, type MotionValue } from "motion/react";
import { useEffect } from "react";
import { appWindow, hasApp } from "@/ipc";
import { useButtonPlaces } from "./window-buttons";
import { hasNativeWindowButtons } from "@/utils/platform";
import { type AutoHideCaption, CAPTION_HEIGHT } from "./auto-hide-caption";

/** How far in from the top left of the row they are in, and how wide they are. */
export const WINDOW_BUTTONS = { inset: 13, width: 72 };

/** Where the close button's top left is in the window, or null while they are hidden. */
type Place = [x: number, y: number] | null;

/**
 * Puts the buttons at `place`, now and as any of `values` changes. Gives what
 * stops it, and leaves them where they are.
 *
 * They are the window's, drawn by the app, while the page is drawn by
 * Chromium a frame later than it is made. So each frame's place is worked
 * out once the frame is (not as each value it comes from changes, which
 * would send places half updated), and sent as the next frame starts, to
 * show with the page's frame it belongs to. Frames the page is slow to
 * show hold the next one back too, and the buttons with them.
 */
export function placeNativeButtons(place: () => Place, values: MotionValue<number>[]) {
  if (!hasApp || !hasNativeWindowButtons()) return;
  // Nothing sent yet: the window starts with its buttons shown, so buttons
  // that start hidden have to be said to be.
  let sent: string | undefined;
  const send = (at: Place) => {
    if (String(at) === sent) return;
    appWindow.setButtons(at);
    sent = String(at);
  };
  send(place());
  const pending = new Set<number>();
  const framed = () => {
    const at = place();
    const request = requestAnimationFrame(() => {
      pending.delete(request);
      send(at);
    });
    pending.add(request);
  };
  const changed = () => frame.postRender(framed);
  const stops = values.map((value) => value.on("change", changed));
  return () => {
    stops.forEach((stop) => stop());
    cancelFrame(framed);
    pending.forEach(cancelAnimationFrame);
  };
}

/** The buttons in the top bar, at its left: always there in the fixed one, and coming down with the one that hides. */
export function useNativeButtonsInTopBar({ reach }: AutoHideCaption) {
  const { topBar } = useButtonPlaces();
  useEffect(() => {
    const { inset } = WINDOW_BUTTONS;
    if (topBar === null) return;
    if (topBar === "fixed") return placeNativeButtons(() => [inset, inset], []);
    return placeNativeButtons(() => (reach.get() > 0 ? [inset, inset + reach.get() - CAPTION_HEIGHT] : null), [reach]);
  }, [topBar]);
}

/**
 * Puts the window's buttons at the toolbar's left, as far in from the
 * window's top and left as the sidebar has them, which is the middle of the
 * toolbar's height (features/mini-wren/toolbar.tsx). On the New Tab page it has none: its omnibox has a
 * button that closes it.
 */
export function useNativeButtonsInMiniWren(onNewTabPage: boolean | undefined) {
  useEffect(() => {
    if (!hasApp || !hasNativeWindowButtons() || onNewTabPage === undefined) return;
    appWindow.setButtons(onNewTabPage ? null : [WINDOW_BUTTONS.inset, WINDOW_BUTTONS.inset]);
  }, [onNewTabPage]);
}
