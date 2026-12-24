// The bar Wren draws across a browser window's top, and whether it hides, as
// Auto-Hide Window Top Bar in Settings says (db/settings.rs,
// components/window/window-caption.tsx).
//
// The window's buttons are always in one of two places. They are in the
// sidebar's top row only where the platform has buttons that can go there and
// the window has a sidebar. Everywhere else it has a top bar, and they are in
// it. `hasTopBar` alone decides, for the window and for Settings.

import { createContext, useContext } from "react";
import type { LayoutMode } from "@/ipc";
import { hasNativeWindowButtons } from "@/utils/platform";
import { partsOf } from "./layout-mode";
import { useWindowSetting } from "./window-setting";

/**
 * `none`: the platform's own buttons are in the sidebar's top row, with
 * Wren's. `fixed`: a bar above the sidebar and the page has them all, and the
 * sidebar has no such row. `autoHide`: Wren's are in the sidebar's top row,
 * and the window's are in a bar that comes out as the window's top edge is
 * pointed at, which pushes the page down. With no sidebar, either bar has the
 * window's alone.
 */
export type TopBar = "none" | "fixed" | "autoHide";

/** Whether the window has a top bar, which its buttons are in. */
export const hasTopBar = (layout: LayoutMode, nativeButtons = hasNativeWindowButtons()) =>
  !nativeButtons || !partsOf(layout).sidebar;

/** The bar of a window laid out as `layout`. */
export function topBarFor(layout: LayoutMode, autoHide: boolean, nativeButtons = hasNativeWindowButtons()): TopBar {
  if (!hasTopBar(layout, nativeButtons)) return "none";
  return autoHide ? "autoHide" : "fixed";
}

/** The bar as the settings say, read and followed: undefined until the app says. */
export function useTopBarSetting(layout: LayoutMode | undefined): TopBar | undefined {
  const autoHide = useWindowSetting("autoHideTopBar", false);
  return layout === undefined || autoHide === undefined ? undefined : topBarFor(layout, autoHide);
}

/** The window's top bar, to everything in it. */
export const TopBarContext = createContext<TopBar>("none");

/** The window's top bar. */
export const useTopBar = () => useContext(TopBarContext);
