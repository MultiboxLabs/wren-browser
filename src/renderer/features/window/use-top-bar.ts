// Where the top bar of a browser window is, and where the page starts under
// it, whichever bar the window has (window-buttons.ts).

import { useTransform } from "motion/react";
import { useFullScreen } from "@/stores/window";
import { hasNativeWindowButtons } from "@/utils/platform";
import { CAPTION_HEIGHT, useAutoHideCaption } from "./auto-hide-caption";
import { pageInset, useWindowMargins } from "./margins";
import { useNativeButtonsInTopBar } from "./native-buttons";
import { useButtonPlaces } from "./window-buttons";

/**
 * `fullScreen`: a page has the whole window, and the bar makes way for it.
 * `strip`: a stack's strip is in the sidebar's place, which the bar goes over
 * too. `left`: where the bar that hides starts, past the sidebar.
 */
export function useTopBar({ fullScreen, strip, left }: { fullScreen: boolean; strip: boolean; left: number }) {
  const inset = pageInset(useWindowMargins());
  const { topBar } = useButtonPlaces();
  const fixedBar = topBar === "fixed" && !fullScreen;
  // Across the window, rather than over the view area alone.
  const barAcross = fixedBar || strip;
  // Full screen, macOS has the window's buttons in a title bar of its own, and
  // the bar that hides would come out empty.
  const systemTitleBar = useFullScreen() && hasNativeWindowButtons();
  const caption = useAutoHideCaption({
    left: left,
    enabled: topBar === "autoHide" && !fullScreen && !systemTitleBar
  });
  useNativeButtonsInTopBar(caption);
  // How far down the window the top bar reaches.
  const barBottom = useTransform(() => (fixedBar ? CAPTION_HEIGHT : caption.reach.get()));
  // The gap above the page: none under the fixed top bar, which is one, nor in
  // full screen, where only the toast keeps to `pageTop`.
  const insetTop = fixedBar || fullScreen ? 0 : inset;
  // How much of that gap the bar that hides takes up, before it pushes the page.
  const taken = useTransform(() => Math.min(insetTop, caption.reach.get()));
  // How far down the window the page starts: below the top bar, and what is
  // left of the gap.
  const pageTop = useTransform(() => (fullScreen ? inset : barBottom.get() + insetTop - taken.get()));

  return {
    /** The bar that hides by itself. */
    caption,
    /** The window has the bar that is always there. */
    fixed: fixedBar,
    /** The bar is across the window, rather than over the view area alone. */
    across: barAcross,
    barBottom,
    insetTop,
    taken,
    pageTop
  };
}
