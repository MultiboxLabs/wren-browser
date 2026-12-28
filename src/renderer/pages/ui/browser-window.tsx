// The browser's window, in four zones:
//
//   top bar              The top bar is across the window while it is fixed,
//   ────────┬──────────  and over the view area alone while it hides by
//   sidebar │ view area  itself. There is none where the page's address bar has
//                        the window's buttons (features/window/window-buttons.ts). The overlay
//                        is over all three, and takes no room of its own.
//
// A stack (Layout Mode in Settings, features/window/layout-mode.ts) has no
// sidebar: it is not in the page at all, and a narrow strip of the tabs is in
// its place (features/strip/strip.tsx). There the top bar is across the
// window even as it hides by itself, and pushes the strip down with the view
// area. The canvas of its pages (features/canvas/canvas.ts) is all the rest
// of the window.
//
// The window and its other zones are the same ones in either layout, so its
// pages stay as they are when it changes. What differs may be a component for
// each layout, but never one with the pages in it: a change of layout would
// make every page's view anew.
//
// It holds what more than one zone goes by, and gives each its place. What a
// zone shows is the zone's own: sidebar-zone.tsx, top-bar.tsx, view-area.tsx
// and overlay.tsx. Each has an ID, to find it by in the inspector: `sidebar`,
// `strip`, `top-bar`, `view-area` and `overlay`.

import { motion, useTransform } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { useCanvas } from "@/features/canvas/canvas";
import { useOpenWithoutActiveTab, useShownOmnibox } from "@/features/omnibox/shown";
import type { SavedSidebar } from "@/features/sidebar/state";
import { SpaceBackground } from "@/features/space/space-background";
import { Strip } from "@/features/strip/strip";
import { CAPTION_HEIGHT, useAutoHideCaption } from "@/features/window/auto-hide-caption";
import { useNativeButtonsInTopBar } from "@/features/window/native-buttons";
import { BarButtons } from "@/features/window/window-caption";
import type { LayoutMode } from "@/ipc";
import { useTabShape } from "@/stores/browser";
import { useFollowDownloadHistory } from "@/stores/downloads";
import { partsOf } from "@/features/window/layout-mode";
import { pageInset, useWindowMargins } from "@/features/window/margins";
import { useShownSpace } from "@/features/space/space-provider";
import { useSpaceBlend } from "@/features/space/space-blend";
import { useButtonPlaces } from "@/features/window/window-buttons";
import { useFullScreen, useWindowBlocked } from "@/stores/window";
import { useShowWindow } from "@/hooks/use-show-window";
import { useWindowTheme } from "@/features/window/theme";
import { cn } from "@/utils/cn";
import { hasNativeWindowButtons } from "@/utils/platform";
import { Overlay } from "./overlay";
import { type SidebarRoom, SidebarZone } from "./sidebar-zone";
import { TopBar } from "./top-bar";
import { ViewArea } from "./view-area";

export function BrowserWindow({ layout, saved }: { layout: LayoutMode; saved: SavedSidebar }) {
  const space = useShownSpace();
  const toward = useSpaceBlend();
  useWindowTheme(space, toward);
  useShowWindow();
  useFollowDownloadHistory();
  const margins = useWindowMargins();
  const inset = pageInset(margins);

  const { id: browser, ready, active, selected, fullScreen: fullScreenTab } = useTabShape();
  // A page in full screen has the whole window: the sidebar, the top bar and
  // the side panel make way for it, and come back as they were.
  const fullScreen = fullScreenTab !== null;
  const shown = fullScreenTab ?? active;

  // With no sidebar there is no address field, and the omnibox opens in the middle.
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

  // A stack's: the strip in the sidebar's place, and the canvas of its pages.
  const parts = partsOf(layout);
  const strip = parts.strip && !fullScreen;

  // What the sidebar takes of the window, which it says itself while there is one.
  const [sidebar, setSidebar] = useState<SidebarRoom | null>(null);
  // The room the sidebar has beside the view area while it is docked: it is
  // drawn over it, so that it can float and slide away. The strip is laid out
  // beside the view area, and the gap between them is its own.
  const beside = useTransform(() => (fullScreen || strip ? 0 : (sidebar?.slot.get() ?? inset)));
  const past = useTransform(() => (fullScreen ? 0 : (sidebar?.pushed.get() ?? 0)));

  const canvas = useCanvas(parts.canvas ? selected : null);

  const { topBar } = useButtonPlaces();
  const fixedBar = topBar === "fixed" && !fullScreen;
  // Across the window, rather than over the view area alone.
  const barAcross = fixedBar || strip;
  // Full screen, macOS has the window's buttons in a title bar of its own, and
  // the bar that hides would come out empty.
  const systemTitleBar = useFullScreen() && hasNativeWindowButtons();
  const caption = useAutoHideCaption({
    left: sidebar?.right ?? 0,
    enabled: topBar === "autoHide" && !fullScreen && !systemTitleBar
  });
  useNativeButtonsInTopBar(caption);
  // How far down the window the top bar reaches.
  const barBottom = useTransform(() => (fixedBar ? CAPTION_HEIGHT : caption.reach.get()));
  // The gap above the page: none under the fixed top bar, which is one, nor in
  // full screen, where only the toast keeps to `pageTop`.
  const insetTop = fixedBar || fullScreen ? 0 : inset;
  // How much of that gap the bar that hides takes up, before it pushes the page.
  const taken = useTransform(() => Math.min(insetTop, caption.reach.get()));
  // How far down the window the page starts: below the top bar, and what is
  // left of the gap.
  const pageTop = useTransform(() => (fullScreen ? inset : barBottom.get() + insetTop - taken.get()));

  // Whether the page has the whole window but for the docked sidebar.
  const covered = !margins && !fixedBar && shown !== null;
  const background = useTransform(() =>
    covered ? Math.max(sidebar?.docked.get() ?? 0, caption.reach.get() / CAPTION_HEIGHT) : 1
  );

  const topBarZone = !fullScreen && (
    <TopBar caption={caption} buttons={sidebar && <BarButtons open={sidebar.open} onToggle={sidebar.toggle} />} />
  );

  return (
    <>
      {/* Before the window's content, which is positioned so that it is over it.
          With no margins and no top bar, the page covers it but for the
          gaps between cards while the sidebar is away, which show the window's
          blur bare. It fades as the docked sidebar goes, which is drawn on it.
          A top bar is drawn on it too, so under one it stays, and it
          comes with one that hides by itself. So is the strip. */}
      <motion.div id="window-background" style={{ opacity: background }} className="fixed inset-0">
        <SpaceBackground space={space} toward={toward} className="absolute inset-0" />
      </motion.div>
      {/* The zones are in the order they are drawn: the later of two that
          overlap takes the clicks and, for app-region, says whether a press
          moves the window. So the top bar is under the floating sidebar,
          which reaches up over it. What goes past the window's edges is cut
          off there, and nothing scrolls it back in. */}
      <div id="window" inert={blocked} className="drag relative flex h-full flex-col overflow-clip">
        {barAcross && topBarZone}
        {/* The room a fixed bar leaves. One that hides pushes it down whole
            instead, past the window's bottom, so the pages keep their size. */}
        <div id="window-body" className={cn("relative flex", fixedBar ? "min-h-0 flex-1" : "h-full shrink-0")}>
          <motion.div style={{ paddingLeft: beside }} className="flex min-w-0 flex-1 flex-col">
            {!barAcross && topBarZone}
            <ViewArea
              insetTop={insetTop}
              taken={taken}
              past={past}
              canvas={parts.canvas ? canvas : null}
              omnibox={omnibox}
            />
          </motion.div>
          {strip && <Strip onReveal={canvas.reveal} barBottom={barBottom} omnibox={omnibox} />}
          {parts.sidebar && (
            <SidebarZone
              saved={saved}
              space={space}
              toward={toward}
              fullScreen={fullScreen}
              omnibox={omnibox}
              address={address}
              onRoom={setSidebar}
            />
          )}
        </div>
        <Overlay pageTop={pageTop} omnibox={omnibox} />
      </div>
    </>
  );
}
