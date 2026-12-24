import { motion, MotionConfig, type MotionStyle, useMotionTemplate, useTransform } from "motion/react";
import { useEffect, useRef } from "react";
import { AppleSignIn } from "@/components/apple-sign-in/apple-sign-in";
import { Library, MakesWay } from "@/components/library/library";
import { Omnibox } from "@/components/omnibox/omnibox";
import { useOpenWithoutActiveTab, useShownOmnibox } from "@/components/omnibox/shown";
import { SIDEBAR_WIDTH, useSidebarPresentation } from "@/components/sidebar/presentation";
import { Sidebar } from "@/components/sidebar/sidebar";
import { useSavedSidebar } from "@/components/sidebar/state";
import { SpaceBackground } from "@/components/space/space-background";
import { TabSwitcher } from "@/components/tab-switcher/tab-switcher";
import { SidePanel } from "@/components/tab-view/side-panel";
import { TabView } from "@/components/tab-view/tab-view";
import { HoldContext } from "@/components/ui/hold";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { TabInputLockContext } from "@/components/ui/tab-input-lock";
import { TooltipProvider } from "@/components/ui/tooltip";
import { CAPTION_HEIGHT, useAutoHideCaption } from "@/components/window/auto-hide-caption";
import { ProfileMoveDialog } from "@/components/window/profile-move-dialog";
import { QuitDialog } from "@/components/window/quit-dialog";
import { BrowserToast } from "@/components/window/toast";
import { Updated } from "@/components/window/updated";
import { AutoHideCaptionBar, WindowsCaptionBar } from "@/components/window/window-caption";
import { hasApp, type SidebarState } from "@/ipc";
import { Perf } from "@/perf/mount";
import { AddressBarContext, useAddressBar, useAddressBarSetting } from "@/state/address-bar";
import { BrowserProvider, useSidePanel, useTabShape } from "@/state/browser";
import { DownloadsProvider } from "@/state/downloads";
import { pageInset, useWindowMargins, useWindowMarginsSetting, WindowMarginsContext } from "@/state/margins";
import { PinsProvider } from "@/state/pins";
import { SpaceProvider, useSpace } from "@/state/space";
import { useSpaceBlend } from "@/state/space-blend";
import { lockTabInput } from "@/state/tab-input-lock";
import { TopBarContext, useTopBar, useTopBarSetting } from "@/state/top-bar";
import { useShowWindow, useWindowBlocked, useWindowMiniWren, useWindowTheme } from "@/state/window";
import { useWindowCorner, useWindowRadiusOffsetSetting } from "@/state/window-corner";
import { cn } from "@/utils/cn";
import { MiniWrenWindow } from "./mini-wren";

// Waits for the sidebar's saved state, so it opens as it was left, for
// whether the window is a Mini Wren, which has none (mini-wren.tsx), and for
// Window Margins, Window Radius Offset, Address Bar and Auto-Hide Window Top
// Bar, so the page opens where it stays, its corners as they stay.
export function App() {
  const saved = useSavedSidebar();
  const miniWren = useWindowMiniWren();
  const margins = useWindowMarginsSetting();
  const radiusOffset = useWindowRadiusOffsetSetting();
  const addressBar = useAddressBarSetting();
  const topBar = useTopBarSetting();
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
                      topBar !== undefined && (
                        <WindowMarginsContext value={margins}>
                          <AddressBarContext value={addressBar}>
                            <TopBarContext value={topBar}>
                              <BrowserWindow saved={saved} />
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

// The browser's window: the sidebar, the page, and the side panel.
function BrowserWindow({ saved }: { saved: SidebarState | null }) {
  const { space } = useSpace();
  const toward = useSpaceBlend();
  useWindowTheme(space, toward);
  useShowWindow();
  const margins = useWindowMargins();
  const inset = pageInset(margins);

  const { id: browser, ready, splits, peeks, active, fullScreen: fullScreenTab } = useTabShape();
  const sidePanel = useSidePanel();
  // A page in full screen has the whole window: the sidebar and the side
  // panel make way for it, and come back as they were.
  const fullScreen = fullScreenTab !== null;
  const panelShown = browser !== null && sidePanel !== null && !fullScreen;
  const shown = fullScreenTab ?? active;
  // While a peek is active, the tab behind it is laid out as if it were,
  // and the peek goes in front of it.
  const peek = fullScreen ? undefined : peeks.find((peek) => peek.tab === shown);
  const laidOut = peek?.behind ?? shown;
  const split =
    laidOut === null ? undefined : splits.find((split) => split.first === laidOut || split.second === laidOut);
  // The page at the window's top right has its address bar atop it, which
  // the toast keeps below.
  const addressBar = useAddressBar();
  const pageBar = shown !== null && !fullScreen && addressBar === "top";
  const address = useRef<HTMLDivElement>(null);
  const omnibox = useShownOmnibox(address, browser !== null);
  useOpenWithoutActiveTab(omnibox, ready);
  // The omnibox is the space's: it closes as the window switches.
  const lastSpace = useRef(space.id);
  useEffect(() => {
    if (space.id !== lastSpace.current) omnibox.done();
    lastSpace.current = space.id;
  }, [space.id]);
  // A dialog over the window blocks the page, and closes the omnibox, as it
  // would leave Chrome's.
  const blocked = useWindowBlocked();
  useEffect(() => {
    if (blocked) omnibox.done();
  }, [blocked]);
  const sidebar = useSidebarPresentation(saved, omnibox.shown !== null && omnibox.shown.place !== "center", fullScreen);
  const topBar = useTopBar();
  const windowsCaption = topBar === "fixed" && !fullScreen;
  // The gap above the page: none under the caption bar, which is one.
  const insetTop = windowsCaption ? 0 : inset;
  // The bar that hides by itself: as it comes out, the cards' tops go down to
  // its bottom, and it is drawn on the window's background there. In whole
  // points, so that what a card is lowered by and what its page makes up for
  // (card.css) are never a fraction apart, which would lay the page out again.
  const caption = useAutoHideCaption({ left: sidebar.right, enabled: topBar === "autoHide" && !fullScreen });
  const lowered = useTransform(() => (fullScreen ? 0 : Math.max(0, Math.round(caption.reach.get()) - insetTop)));
  const pageLowered = useMotionTemplate`${lowered}px`;
  // Whether the page has the whole window but for the docked sidebar.
  const covered = !margins && !windowsCaption && shown !== null;
  const background = useTransform(() =>
    covered ? Math.max(sidebar.motion.docked.get(), caption.reach.get() / CAPTION_HEIGHT) : 1
  );
  // As far in from the page's top as from its right, whatever is above it.
  const toastTop = useTransform(() => insetTop + lowered.get() - inset);

  return (
    // The downloads the window lists, and the Library button's indicator.
    <DownloadsProvider>
      {/* Before the window's content, which is positioned so that it is over it.
          With no margins and no caption bar, the page covers it but for the
          gaps between cards while the sidebar is away, which show the window's
          blur bare. It fades as the docked sidebar goes, which is drawn on it.
          A caption bar is drawn on it too, so under one it stays, and it
          comes with one that hides by itself. */}
      <motion.div style={{ opacity: background }} className="fixed inset-0">
        <SpaceBackground space={space} toward={toward} className="absolute inset-0" />
      </motion.div>
      <div inert={blocked} className="drag relative flex h-full flex-col">
        {windowsCaption && <WindowsCaptionBar open={sidebar.open} onToggle={sidebar.toggle} />}
        <div className="relative flex min-h-0 flex-1">
          {/* The room left of the page: the docked sidebar is over it. */}
          {!fullScreen && <motion.div style={{ width: sidebar.motion.slot }} className="shrink-0" />}

          {/* The gap round the page, on its left too while the sidebar is away
              (`slot`), which its cards' corners take off the window's (card.css). */}
          <motion.main
            className="flex min-w-0 flex-1"
            data-caption-out={caption.present && !fullScreen ? "" : undefined}
            data-window-margins={margins && !fullScreen ? "" : undefined}
            style={
              {
                "--page-lowered": pageLowered,
                ...(!fullScreen && {
                  paddingTop: insetTop,
                  paddingRight: inset,
                  paddingBottom: inset,
                  "--page-inset": `${inset}px`
                })
              } as MotionStyle
            }
          >
            <TabView
              active={shown}
              split={split}
              peek={peek}
              fullScreen={fullScreen}
              besidePanel={panelShown}
              omniboxOpen={omnibox.shown !== null}
              // In the middle of the window, as if there were no address bar.
              onOpenCommandBar={() => omnibox.toggle("current", true)}
            />
            {panelShown && <SidePanel browser={browser} panel={sidePanel} />}
          </motion.main>

          {/* Where the pointer brings the hidden sidebar out, with no app to watch it (components/sidebar/hover.ts). */}
          {!hasApp && !sidebar.open && !fullScreen && (
            <div className="no-drag absolute inset-y-0 left-0 w-2.5" onPointerEnter={sidebar.enter} />
          )}
          <motion.aside
            // Kept while hidden, so it slides away and back as it was.
            inert={sidebar.presentation === "hidden" || fullScreen}
            style={sidebar.motion.box}
            // Floating too, it moves the window by what of it is not a control,
            // as docked: the app, not the page's own events, sees the pointer
            // leave it (components/sidebar/hover.ts). A layer of its own, so
            // that as it slides (by `left`, sidebar/motion.ts) Chromium moves
            // what it drew rather than drawing it again each frame.
            className={cn("absolute pl-2 will-change-transform", fullScreen && "hidden")}
            onPointerEnter={sidebar.enter}
            onPointerLeave={sidebar.leave}
          >
            <motion.div
              style={sidebar.motion.panel}
              className="floating-panel pointer-events-none absolute inset-0 rounded-panel"
            >
              <SpaceBackground space={space} toward={toward} material className="absolute inset-0 rounded-[inherit]" />
            </motion.div>
            {/* What the sidebar opens holds it out while it floats. */}
            <HoldContext value={sidebar.hold}>
              <div className="relative h-full">
                <MakesWay open={sidebar.library.open} motion={sidebar.library.motion}>
                  <Sidebar
                    open={sidebar.open}
                    onToggle={sidebar.toggle}
                    omnibox={omnibox}
                    address={address}
                    onOpenLibrary={() => sidebar.library.setOpen(true)}
                    onManageSpaces={() => sidebar.library.openAt({ section: "spaces" })}
                    libraryOpen={sidebar.library.open}
                    visible={sidebar.presentation !== "hidden" && !sidebar.library.open}
                  />
                </MakesWay>
                <Library
                  open={sidebar.library.open}
                  onClose={() => sidebar.library.setOpen(false)}
                  width={sidebar.width}
                  motion={sidebar.library.motion}
                  overhang={sidebar.motion.overhang}
                  reveal={sidebar.library.reveal}
                />
              </div>
            </HoldContext>
          </motion.aside>
          {sidebar.open && !sidebar.library.open && !fullScreen && (
            // The gap to the page. After the sidebar, whose tabs scroll right up
            // to the page: the later of two overlapping boxes takes the clicks
            // and, for app-region, says whether a press moves the window.
            <ResizeHandle
              width={sidebar.width}
              range={SIDEBAR_WIDTH}
              edge="right"
              style={{ left: sidebar.width }}
              className="absolute inset-y-0 w-2"
              onResize={sidebar.setWidth}
              onEnd={sidebar.endResize}
            />
          )}
          <motion.div className="absolute inset-x-0" style={{ top: toastTop }}>
            <BrowserToast belowBar={pageBar} />
          </motion.div>
          {topBar === "autoHide" && !fullScreen && <AutoHideCaptionBar caption={caption} />}
          <QuitDialog />
          <ProfileMoveDialog />
          <TabSwitcher />
          {omnibox.shown && (
            <Omnibox
              key={omnibox.shown.key}
              target={omnibox.shown.target}
              place={omnibox.shown.place}
              onDone={omnibox.done}
            />
          )}
          {/* Over all else, the window's own. */}
          <Updated />
        </div>
      </div>
    </DownloadsProvider>
  );
}
