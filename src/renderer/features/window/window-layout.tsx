// How the settings lay a browser window out: its Layout Mode, its margins,
// its corners, and where its address and its buttons go.

import type { ReactNode } from "react";
import { AddressBarContext, useAddressBarSetting } from "@/features/address/address-bar";
import type { AddressBar, LayoutMode } from "@/ipc";
import { useTabShape } from "@/stores/browser";
import { useLayoutModeSetting } from "./layout-mode";
import { useWindowMarginsSetting, WindowMarginsContext } from "./margins";
import {
  ButtonPlacesContext,
  type ButtonsMode,
  buttonsModeShowing,
  placesOf,
  useButtonsModeSetting
} from "./window-buttons";
import { useWindowCorner, useWindowRadiusOffsetSetting } from "./window-corner";

export type WindowLayout = {
  layoutMode: LayoutMode;
  margins: boolean;
  addressBar: AddressBar;
  buttonsMode: ButtonsMode;
};

/**
 * The layout as the settings say, read and followed: undefined until the app
 * has said them all, so the page opens where it stays, its corners as they
 * stay. The corners are a Mini Wren's too.
 */
export function useWindowLayoutSettings(): WindowLayout | undefined {
  const radiusOffset = useWindowRadiusOffsetSetting();
  const layoutMode = useLayoutModeSetting();
  const margins = useWindowMarginsSetting(layoutMode);
  const addressBar = useAddressBarSetting(layoutMode);
  const buttonsMode = useButtonsModeSetting(layoutMode, addressBar, margins);
  useWindowCorner(radiusOffset);
  if (
    radiusOffset === undefined ||
    layoutMode === undefined ||
    margins === undefined ||
    addressBar === undefined ||
    buttonsMode === undefined
  )
    return undefined;
  return { layoutMode, margins, addressBar, buttonsMode };
}

/** The window's layout, to everything in it. Its buttons go where the settings say, as far as what it shows allows. */
export function WindowLayoutProvider({
  layout: { margins, addressBar, buttonsMode },
  children
}: {
  layout: WindowLayout;
  children: ReactNode;
}) {
  const places = placesOf(buttonsModeShowing(buttonsMode, useTabShape()));
  return (
    <WindowMarginsContext value={margins}>
      <AddressBarContext value={addressBar}>
        <ButtonPlacesContext value={places}>{children}</ButtonPlacesContext>
      </AddressBarContext>
    </WindowMarginsContext>
  );
}
