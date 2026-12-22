// The bar Wren draws across a browser window's top, where the platform has no
// window buttons of its own to put in the sidebar (components/window-caption.tsx).

import { hasNativeWindowButtons } from "@/utils/platform";

/**
 * `none`: the platform's own buttons are in the sidebar's top row, with
 * Wren's. `fixed`: a bar above the sidebar and the page has them all, and the
 * sidebar has no such row.
 */
export type TopBar = "none" | "fixed";

/** The window's top bar. */
export const useTopBar = (): TopBar => (hasNativeWindowButtons() ? "none" : "fixed");
