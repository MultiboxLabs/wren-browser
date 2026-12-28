// Whether the window leaves a gap round the page, as Window Margins in
// Settings says (db/settings.rs), in a layout that may go without. Off, the page
// fills the window (pages/ui/view-area.tsx).

import { createContext, useContext } from "react";
import type { LayoutMode } from "@/ipc";
import { partsOf } from "./layout-mode";
import { useWindowSetting } from "@/stores/window-setting";

/** Whether a window laid out as `layout` has margins, for the user's `choice`, which not every layout has. */
export const marginsFor = (layout: LayoutMode, choice: boolean) => choice || !partsOf(layout).marginsOptional;

/** Whether the window has them as the settings say, read and followed: undefined until the app says, and on with no app. */
export function useWindowMarginsSetting(layout: LayoutMode | undefined): boolean | undefined {
  const choice = useWindowSetting("windowMargins", true);
  return layout === undefined || choice === undefined ? undefined : marginsFor(layout, choice);
}

/**
 * The gap round the page, between it and the window's edges, and left of it
 * while the sidebar is away; none with Window Margins off. The docked sidebar
 * keeps its own gap to the page.
 */
export const pageInset = (margins: boolean) => (margins ? 10 : 0);

/** The window's, to everything in it. */
export const WindowMarginsContext = createContext(true);

/** Whether the window leaves a gap round the page. */
export const useWindowMargins = () => useContext(WindowMarginsContext);
