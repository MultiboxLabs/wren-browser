// Where the page's address shows, as Address Bar in Settings says
// (db/settings.rs): atop the sidebar, or atop the page, in its card
// (features/tab-view/tab-slot.tsx), the active side's in a split. With no
// sidebar, as in a stack, it is always atop the page. Chromium's bubbles hang
// off it, and the omnibox for the active tab opens over it. Atop the page,
// Match Page Colour says whether it takes the page's colour.

import { createContext, useContext } from "react";
import type { AddressBar, LayoutMode } from "@/ipc";
import { partsOf } from "@/features/window/layout-mode";
import { useWindowSetting } from "@/stores/window-setting";

/** Where the address shows in a window laid out as `layout`, for the user's `choice`, which only one with a sidebar has. */
export const addressBarFor = (layout: LayoutMode, choice: AddressBar): AddressBar =>
  partsOf(layout).sidebar ? choice : "top";

/** The place as the settings say, read and followed: undefined until the app says. */
export function useAddressBarSetting(layout: LayoutMode | undefined): AddressBar | undefined {
  const choice = useWindowSetting("addressBar", "sidebar");
  return layout === undefined || choice === undefined ? undefined : addressBarFor(layout, choice);
}

/** The window's, to everything in it. */
export const AddressBarContext = createContext<AddressBar>("sidebar");

/** Where the page's address shows. */
export const useAddressBar = () => useContext(AddressBarContext);

/**
 * Whether the address bar atop a page takes the page's colour: the setting,
 * read and followed. Not until the app says, so no page is watched that needn't
 * be, and the window opens without waiting for it.
 */
export const useMatchPageColour = () => useWindowSetting("matchPageColour", true) ?? false;
