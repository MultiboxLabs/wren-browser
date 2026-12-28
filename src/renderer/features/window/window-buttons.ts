// Where a browser window's buttons go: the window's own (minimise, maximise,
// close) and Wren's (the Wren menu, the sidebar's toggle), and so whether it has
// a top bar. It is put together in pages/ui/browser-window.tsx.
//
// The platform, the layout and the settings make the mode, here alone. What
// differs by it asks for the one thing it goes by (`ButtonPlaces`), and never
// which mode it is, so a new mode is a new row of the table. Which buttons are
// drawn is not the mode's to say: in a top bar the window's are the platform's
// own at its left or Wren's at its right (`hasNativeWindowButtons`), and a
// window with no sidebar has none of Wren's (features/window/layout-mode.ts).

import { createContext, useContext } from "react";
import type { AddressBar, LayoutMode } from "@/ipc";
import { hasNativeWindowButtons } from "@/utils/platform";
import { addressBarFor } from "@/features/address/address-bar";
import { partsOf } from "./layout-mode";
import { marginsFor } from "./margins";
import { type BrowserShape, splitOf } from "@/stores/tabs";
import { useWindowSetting } from "@/stores/window-setting";

/**
 * `sidebar`: all are in the sidebar's top row. `fixed`: all are in a bar above
 * the sidebar and the page. `autoHide`: the window's are in a bar that comes out
 * as the window's top edge is pointed at, and pushes the page down. `page`: the
 * window's are over the end of the address bar atop the page.
 */
export type ButtonsMode = "sidebar" | "fixed" | "autoHide" | "page";

export type ButtonPlaces = {
  /** The bar Wren draws across the window's top (features/window/window-caption.tsx); null for none. */
  topBar: "fixed" | "autoHide" | null;
  /** The window's own. `page` is the view area's top right corner (features/window/page-controls.tsx). */
  windows: "sidebar" | "topBar" | "page";
  /** Wren's, in a window that has a sidebar. */
  wrens: "sidebar" | "topBar";
};

const PLACES: Record<ButtonsMode, ButtonPlaces> = {
  sidebar: { topBar: null, windows: "sidebar", wrens: "sidebar" },
  fixed: { topBar: "fixed", windows: "topBar", wrens: "topBar" },
  autoHide: { topBar: "autoHide", windows: "topBar", wrens: "sidebar" },
  page: { topBar: null, windows: "page", wrens: "sidebar" }
};

/** Where the buttons go in this mode. */
export const placesOf = (mode: ButtonsMode) => PLACES[mode];

/**
 * Whether a window laid out as `layout` can have a top bar, which Auto-Hide
 * Window Top Bar is for: all but one whose sidebar has the platform's buttons.
 */
export const canHaveTopBar = (layout: LayoutMode, nativeButtons = hasNativeWindowButtons()) =>
  !nativeButtons || !partsOf(layout).sidebar;

/** The settings that make the mode, as the user chose them. */
type Choices = { layout: LayoutMode; autoHide: boolean; addressBar: AddressBar; margins: boolean };

/** The mode of a window with these settings, while it shows one page. */
export function buttonsModeFor(
  { layout, autoHide, addressBar, margins }: Choices,
  nativeButtons = hasNativeWindowButtons()
): ButtonsMode {
  if (!canHaveTopBar(layout, nativeButtons)) return "sidebar";
  if (autoHide) return "autoHide";
  // With margins the page's bar stands in from the window's corner, where Close belongs.
  const barInCorner = addressBarFor(layout, addressBar) === "top" && !marginsFor(layout, margins);
  return barInCorner ? "page" : "fixed";
}

/** The mode while the window shows `shape`: a split has two address bars, and neither is the window's. */
export function buttonsModeShowing(
  mode: ButtonsMode,
  { splits, selected }: Pick<BrowserShape, "splits" | "selected">
): ButtonsMode {
  return mode === "page" && splitOf(splits, selected) ? "fixed" : mode;
}

/** The mode as the settings say, read and followed: undefined until the app says. */
export function useButtonsModeSetting(
  layout: LayoutMode | undefined,
  addressBar: AddressBar | undefined,
  margins: boolean | undefined
): ButtonsMode | undefined {
  const autoHide = useWindowSetting("autoHideTopBar", false);
  if (layout === undefined || autoHide === undefined || addressBar === undefined || margins === undefined)
    return undefined;
  return buttonsModeFor({ layout, autoHide, addressBar, margins });
}

/** Where the window's go, to everything in it. */
export const ButtonPlacesContext = createContext<ButtonPlaces>(PLACES.sidebar);

/** Where the window's buttons and Wren's go. */
export const useButtonPlaces = () => useContext(ButtonPlacesContext);
