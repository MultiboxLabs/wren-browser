// The bar Wren draws across a browser window's top, where the platform has no
// window buttons of its own to put in the sidebar, and whether it hides, as
// Auto-Hide Window Top Bar in Settings says (db/settings.rs,
// components/window/window-caption.tsx).

import { createContext, useContext } from "react";
import { hasNativeWindowButtons } from "@/utils/platform";
import { useWindowSetting } from "./window-setting";

/**
 * `none`: the platform's own buttons are in the sidebar's top row, with
 * Wren's. `fixed`: a bar above the sidebar and the page has them all, and the
 * sidebar has no such row. `autoHide`: Wren's are in the sidebar's top row,
 * and the window's are in a bar that comes out as the window's top edge is
 * pointed at, which the page makes way for.
 */
export type TopBar = "none" | "fixed" | "autoHide";

/** The bar as the setting says, read and followed: undefined until the app says. */
export function useTopBarSetting(): TopBar | undefined {
  const autoHide = useWindowSetting("windowsAutoHideTopbar", false);
  if (hasNativeWindowButtons()) return "none";
  return autoHide === undefined ? undefined : autoHide ? "autoHide" : "fixed";
}

/** The window's top bar, to everything in it. */
export const TopBarContext = createContext<TopBar>("none");

/** The window's top bar. */
export const useTopBar = () => useContext(TopBarContext);
