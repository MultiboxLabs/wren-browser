import { MotionConfig } from "motion/react";
import { AppleSignIn } from "@/components/apple-sign-in/apple-sign-in";
import { useSavedSidebar } from "@/components/sidebar/state";
import { TabInputLockContext } from "@/components/ui/tab-input-lock";
import { TooltipProvider } from "@/components/ui/tooltip";
import { Perf } from "@/perf/mount";
import { AddressBarContext, useAddressBarSetting } from "@/state/address-bar";
import { BrowserProvider } from "@/state/browser";
import { useLayoutModeSetting } from "@/state/layout-mode";
import { useWindowMarginsSetting, WindowMarginsContext } from "@/state/margins";
import { PinsProvider } from "@/state/pins";
import { SpaceProvider } from "@/state/space";
import { lockTabInput } from "@/state/tab-input-lock";
import { TopBarContext, useTopBarSetting } from "@/state/top-bar";
import { useWindowMiniWren } from "@/state/window";
import { useWindowCorner, useWindowRadiusOffsetSetting } from "@/state/window-corner";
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
  const topBar = useTopBarSetting(layoutMode);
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
                      topBar !== undefined && (
                        <WindowMarginsContext value={margins}>
                          <AddressBarContext value={addressBar}>
                            <TopBarContext value={topBar}>
                              <BrowserWindow layout={layoutMode} saved={saved} />
                            </TopBarContext>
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
