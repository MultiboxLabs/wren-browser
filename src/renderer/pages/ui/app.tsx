import { MotionConfig } from "motion/react";
import type { ReactNode } from "react";
import { AppleSignIn } from "@/features/apple-sign-in/apple-sign-in";
import { useSavedSidebar } from "@/features/sidebar/state";
import { TabInputLockContext } from "@/components/ui/dialog/tab-input-lock";
import { TooltipProvider } from "@/components/ui/tooltip/tooltip";
import { Perf } from "@/perf/mount";
import { AddressBarContext, useAddressBarSetting } from "@/features/address/address-bar";
import { BrowserProvider, useTabShape } from "@/stores/browser";
import { useLayoutModeSetting } from "@/features/window/layout-mode";
import { useWindowMarginsSetting, WindowMarginsContext } from "@/features/window/margins";
import { PinsProvider } from "@/stores/pins";
import { SpaceProvider } from "@/stores/space";
import { lockTabInput } from "@/ipc/tab-input-lock";
import { useWindowMiniWren } from "@/stores/window";
import {
  ButtonPlacesContext,
  type ButtonsMode,
  buttonsModeShowing,
  placesOf,
  useButtonsModeSetting
} from "@/features/window/window-buttons";
import { useWindowCorner, useWindowRadiusOffsetSetting } from "@/features/window/window-corner";
import { BrowserWindow } from "./browser-window";
import { MiniWrenWindow } from "./mini-wren";

// Waits for the sidebar's saved state, so it opens as it was left, for
// whether the window is a Mini Wren, which has none (mini-wren.tsx), and for
// Layout Mode, Window Margins, Window Radius Offset, Address Bar and
// Auto-Hide Window Top Bar, so the page opens where it stays, its corners as
// they stay.
export function App() {
  const saved = useSavedSidebar();
  const miniWren = useWindowMiniWren();
  const radiusOffset = useWindowRadiusOffsetSetting();
  const layoutMode = useLayoutModeSetting();
  const margins = useWindowMarginsSetting(layoutMode);
  const addressBar = useAddressBarSetting(layoutMode);
  const buttonsMode = useButtonsModeSetting(layoutMode, addressBar, margins);
  useWindowCorner(radiusOffset);
  return (
    // With Reduced Motion, Motion keeps what fades, and leaves out what moves
    // or scales. What it does not know of (a height, a width, a value of
    // ours, a CSS animation) asks for itself.
    <MotionConfig reducedMotion="user">
      <BrowserProvider>
        <Perf />
        <SpaceProvider miniWren={miniWren}>
          <TabInputLockContext value={lockTabInput}>
            <TooltipProvider>
              {miniWren ? (
                <MiniWrenWindow miniWren={miniWren} />
              ) : (
                miniWren === null && (
                  // Its spaces' pins are read while the sidebar's state is.
                  <PinsProvider>
                    {saved !== undefined &&
                      margins !== undefined &&
                      radiusOffset !== undefined &&
                      addressBar !== undefined &&
                      layoutMode !== undefined &&
                      buttonsMode !== undefined && (
                        <WindowMarginsContext value={margins}>
                          <AddressBarContext value={addressBar}>
                            <ButtonsOfWindow setting={buttonsMode}>
                              <BrowserWindow layout={layoutMode} saved={saved} />
                            </ButtonsOfWindow>
                          </AddressBarContext>
                        </WindowMarginsContext>
                      )}
                  </PinsProvider>
                )
              )}
            </TooltipProvider>
          </TabInputLockContext>
        </SpaceProvider>
        <AppleSignIn />
      </BrowserProvider>
    </MotionConfig>
  );
}

/** Tells the window where its buttons go: as the settings say, as far as what it shows allows. */
function ButtonsOfWindow({ setting, children }: { setting: ButtonsMode; children: ReactNode }) {
  const mode = buttonsModeShowing(setting, useTabShape());
  return <ButtonPlacesContext value={placesOf(mode)}>{children}</ButtonPlacesContext>;
}
