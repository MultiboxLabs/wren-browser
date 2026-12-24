// Whether the window leaves a gap round the page, as Window Margins in
// Settings says (db/settings.rs). Off, the page fills the window
// (pages/ui/view-area.tsx).

import { createContext, useContext } from "react";
import { useWindowSetting } from "./window-setting";

/** The setting, read and followed: undefined until the app says, and on with no app. */
export const useWindowMarginsSetting = () => useWindowSetting("windowMargins", true);

/**
 * The gap round the page, between it and the window's edges, and left of it
 * while the sidebar is away; none with Window Margins off. The docked sidebar
 * keeps its own gap to the page.
 */
export const pageInset = (margins: boolean) => (margins ? 10 : 0);

/** The window's setting, to everything in it. */
export const WindowMarginsContext = createContext(true);

/** Whether the window leaves a gap round the page. */
export const useWindowMargins = () => useContext(WindowMarginsContext);
