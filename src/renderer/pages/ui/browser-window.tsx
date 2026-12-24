// The browser's window, in four zones:
//
//   top bar              The top bar is across the window while it is fixed,
//   ────────┬──────────  and over the view area alone while it hides by
//   sidebar │ view area  itself. The overlay is over all three, and takes no
//                        room of its own.
//
// It holds what more than one zone goes by, and gives each its place. What a
// zone shows is the zone's own: sidebar-zone.tsx, top-bar.tsx, view-area.tsx
// and overlay.tsx. Each has an ID, to find it by in the inspector: `sidebar`,
// `top-bar`, `view-area` and `overlay`.

import { motion, useTransform } from "motion/react";
import { useEffect, useRef } from "react";
import { useOpenWithoutActiveTab, useShownOmnibox } from "@/components/omnibox/shown";
import { useSidebarPresentation } from "@/components/sidebar/presentation";
import { SpaceBackground } from "@/components/space/space-background";
import { CAPTION_HEIGHT, useAutoHideCaption } from "@/components/window/auto-hide-caption";
import type { SidebarState } from "@/ipc";
import { useTabShape } from "@/state/browser";
import { DownloadsProvider } from "@/state/downloads";
import { pageInset, useWindowMargins } from "@/state/margins";
import { useSpace } from "@/state/space";
import { useSpaceBlend } from "@/state/space-blend";
import { useTopBar } from "@/state/top-bar";
import { useShowWindow, useWindowBlocked, useWindowTheme } from "@/state/window";
import { Overlay } from "./overlay";
import { SidebarZone } from "./sidebar-zone";
import { TopBar } from "./top-bar";
import { ViewArea } from "./view-area";

export function BrowserWindow({ saved }: { saved: SidebarState | null }) {
  const { space } = useSpace();
  const toward = useSpaceBlend();
  useWindowTheme(space, toward);
  useShowWindow();
  const margins = useWindowMargins();
  const inset = pageInset(margins);

  const { id: browser, ready, active, fullScreen: fullScreenTab } = useTabShape();
  // A page in full screen has the whole window: the sidebar, the top bar and
  // the side panel make way for it, and come back as they were.
  const fullScreen = fullScreenTab !== null;
  const shown = fullScreenTab ?? active;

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
  // The room the sidebar has beside the view area while it is docked: it is
  // drawn over it, so that it can float and slide away.
  const { slot, pushed } = sidebar.motion;
  const beside = useTransform(() => (fullScreen ? 0 : slot.get()));
  const past = useTransform(() => (fullScreen ? 0 : pushed.get()));

  const topBar = useTopBar();
  const fixedBar = topBar === "fixed" && !fullScreen;
  const caption = useAutoHideCaption({ left: sidebar.right, enabled: topBar === "autoHide" && !fullScreen });
  // How far down the window the page starts: below the top bar, or as far in
  // as the gap round it, which the bar that hides takes up as it comes out.
  const pageTop = useTransform(() =>
    fixedBar ? CAPTION_HEIGHT : Math.max(inset, fullScreen ? 0 : caption.reach.get())
  );
  // The gap above the page: none under the fixed top bar, which is one, nor in
  // full screen, where only the toast keeps to `pageTop`.
  const insetTop = fixedBar || fullScreen ? 0 : inset;
  // How much of that gap the bar that hides takes up, before it pushes the page.
  const taken = useTransform(() => Math.min(insetTop, caption.reach.get()));

  // Whether the page has the whole window but for the docked sidebar.
  const covered = !margins && !fixedBar && shown !== null;
  const background = useTransform(() =>
    covered ? Math.max(sidebar.motion.docked.get(), caption.reach.get() / CAPTION_HEIGHT) : 1
  );

  const topBarZone = !fullScreen && (
    <TopBar sidebarOpen={sidebar.open} onToggleSidebar={sidebar.toggle} caption={caption} />
  );

  return (
    // The downloads the window lists, and the Library button's indicator.
    <DownloadsProvider>
      {/* Before the window's content, which is positioned so that it is over it.
          With no margins and no top bar, the page covers it but for the
          gaps between cards while the sidebar is away, which show the window's
          blur bare. It fades as the docked sidebar goes, which is drawn on it.
          A top bar is drawn on it too, so under one it stays, and it
          comes with one that hides by itself. */}
      <motion.div id="window-background" style={{ opacity: background }} className="fixed inset-0">
        <SpaceBackground space={space} toward={toward} className="absolute inset-0" />
      </motion.div>
      {/* The zones are in the order they are drawn: the later of two that
          overlap takes the clicks and, for app-region, says whether a press
          moves the window. So the top bar is under the floating sidebar,
          which reaches up over it. What goes past the window's edges is cut
          off there, and nothing scrolls it back in. */}
      <div id="window" inert={blocked} className="drag relative flex h-full flex-col overflow-clip">
        {fixedBar && topBarZone}
        <div id="window-body" className="relative flex min-h-0 flex-1">
          <motion.div style={{ paddingLeft: beside }} className="flex min-w-0 flex-1 flex-col">
            {!fixedBar && topBarZone}
            <ViewArea insetTop={insetTop} taken={taken} past={past} omnibox={omnibox} />
          </motion.div>
          <SidebarZone
            sidebar={sidebar}
            space={space}
            toward={toward}
            fullScreen={fullScreen}
            omnibox={omnibox}
            address={address}
          />
        </div>
        <Overlay pageTop={pageTop} omnibox={omnibox} />
      </div>
    </DownloadsProvider>
  );
}
