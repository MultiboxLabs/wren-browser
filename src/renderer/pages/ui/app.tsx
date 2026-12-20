import { motion, MotionConfig } from "motion/react";
import { type CSSProperties, type MouseEvent, useEffect, useRef } from "react";
import { hasApp, menu, type SidebarState } from "@/ipc";
import { AppleSignIn } from "@/components/apple-sign-in/apple-sign-in";
import { Navigation } from "@/components/address/navigation";
import { SidebarIcon, WrenMark } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { HoldContext } from "@/components/ui/hold";
import { TabInputLockContext } from "@/components/ui/tab-input-lock";
import { TooltipProvider } from "@/components/ui/tooltip";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { onTitleBarContextMenu, WindowControls } from "@/components/window-controls";
import { BrowserProvider, useSidePanel, useTab, useTabShape } from "@/state/browser";
import { DownloadsProvider } from "@/state/downloads";
import { PinsProvider } from "@/state/pins";
import { useShortcut } from "@/state/shortcuts";
import { lockTabInput } from "@/state/tab-input-lock";
import { SpaceProvider, useSpace } from "@/state/space";
import {
  hasNativeWindowButtons,
  useShowWindow,
  useWindowBlocked,
  useWindowMiniWren,
  useWindowTheme
} from "@/state/window";
import { useSpaceBlend } from "@/state/space-blend";
import { useWindowMargins, useWindowMarginsSetting, WindowMarginsContext } from "@/state/margins";
import { AddressBarContext, useAddressBar, useAddressBarSetting } from "@/state/address-bar";
import { Omnibox } from "@/components/omnibox/omnibox";
import { useOpenWithoutActiveTab, useShownOmnibox } from "@/components/omnibox/shown";
import { SidePanel } from "@/components/side-panel";
import { SpaceBackground } from "@/components/space-background";
import { Sidebar } from "@/components/sidebar/sidebar";
import { Library, MakesWay } from "@/components/library/library";
import { pageInset } from "@/components/sidebar/motion";
import { SIDEBAR_WIDTH, useSidebarPresentation } from "@/components/sidebar/presentation";
import { useSavedSidebar } from "@/components/sidebar/state";
import { TabView } from "@/components/tab-view";
import { Perf } from "@/perf/mount";
import { BrowserToast } from "@/components/toast";
import { ProfileMoveDialog } from "@/components/profile-move-dialog";
import { QuitDialog } from "@/components/quit-dialog";
import { TabSwitcher } from "@/components/tab-switcher/tab-switcher";
import { Updated } from "@/components/updated";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { withKeys } from "@/utils/shortcut";
import { MiniWrenWindow } from "./mini-wren";

// Waits for the sidebar's saved state, so it opens as it was left, for
// whether the window is a Mini Wren, which has none (mini-wren.tsx), and for
// Window Margins and Address Bar, so the page opens where it stays.
export function App() {
  const saved = useSavedSidebar();
  const miniWren = useWindowMiniWren();
  const margins = useWindowMarginsSetting();
  const addressBar = useAddressBarSetting();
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
                    {saved !== undefined && margins !== undefined && addressBar !== undefined && (
                      <WindowMarginsContext value={margins}>
                        <AddressBarContext value={addressBar}>
                          <BrowserWindow saved={saved} />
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
  const windowsCaption = !hasNativeWindowButtons() && !fullScreen;

  return (
    // The downloads the window lists, and the Library button's indicator.
    <DownloadsProvider>
      {/* Before the window's content, which is positioned so that it is over it.
          With no margins, the page covers it but for the gaps between cards
          while the sidebar is away, which show the window's blur bare. It
          fades as the docked sidebar goes, which is drawn on it. */}
      <motion.div style={{ opacity: !margins && shown !== null ? sidebar.motion.docked : 1 }} className="fixed inset-0">
        <SpaceBackground space={space} toward={toward} className="absolute inset-0" />
      </motion.div>
      <div inert={blocked} className="drag relative flex h-full flex-col">
        {windowsCaption && <WindowsCaptionBar open={sidebar.open} onToggle={sidebar.toggle} />}
        <div className="relative flex min-h-0 flex-1">
          {/* The room left of the page: the docked sidebar is over it. */}
          {!fullScreen && <motion.div style={{ width: sidebar.motion.slot }} className="shrink-0" />}

          {/* The gap round the page, on its left too while the sidebar is away
              (`slot`), which its cards' corners take off the window's (card.css). */}
          <main
            className="flex min-w-0 flex-1"
            data-window-margins={margins && !fullScreen ? "" : undefined}
            style={
              fullScreen
                ? undefined
                : ({
                    paddingTop: windowsCaption ? 0 : inset,
                    paddingRight: inset,
                    paddingBottom: inset,
                    "--page-inset": `${inset}px`
                  } as CSSProperties)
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
          </main>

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
                    visible={sidebar.presentation !== "hidden" && !sidebar.library.open}
                  />
                </MakesWay>
                <Library
                  open={sidebar.library.open}
                  onClose={() => sidebar.library.setOpen(false)}
                  width={sidebar.width}
                  motion={sidebar.library.motion}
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
          <BrowserToast belowBar={pageBar} />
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

// WinUI 3 caption strip (40px, matching Wren's original header row): 28px
// buttons with equal 6px top, left, and bottom margins, placing the Wren Menu
// button, which shows the main menu, before the sidebar toggle and navigation controls, with
// full-height (40px) Windows caption controls on the right.
function WindowsCaptionBar({ open, onToggle }: { open: boolean; onToggle: () => void }) {
  const addressBar = useAddressBar();
  const active = useTab(useTabShape().active);
  const toggleKeys = useShortcut("toggle-sidebar")?.keys;
  const openMenu = (event: MouseEvent<HTMLButtonElement>) => {
    if (!hasApp) return;
    const rect = event.currentTarget.getBoundingClientRect();
    void menu.showMainMenu(rect.left, rect.bottom + 4).catch(() => {});
  };
  return (
    <header onContextMenu={onTitleBarContextMenu} className="drag flex h-10 shrink-0 items-center gap-1 pl-1.5">
      <Button icon={WrenMark} label={strings.menus.app.menu} iconSize={16} onClick={openMenu} />
      <Button
        icon={SidebarIcon}
        label={withKeys(open ? strings.sidebar.buttons.hide : strings.sidebar.buttons.keep, toggleKeys)}
        iconSize={17}
        onClick={onToggle}
      />
      {addressBar === "sidebar" && <Navigation tab={active} className="ml-0.5 gap-0.5" />}
      <div className="flex-1" />
      <WindowControls className="h-full" />
    </header>
  );
}
