// The sidebar, a zone of the browser's window (browser-window.tsx), left of the
// view area: the sidebar or the Library in its place, on the panel it floats
// on, the strip that resizes it, and the window's edge that brings it out.
// How it is shown is sidebar/presentation.ts's. All a window has of the sidebar
// is here, so a window without one runs none of it.

import { motion, type MotionValue } from "motion/react";
import { type ComponentProps, type RefObject, useLayoutEffect, useRef } from "react";
import { Library, MakesWay } from "@/components/library/library";
import type { OmniboxState } from "@/components/omnibox/shown";
import { SIDEBAR_WIDTH, useSidebarPresentation } from "@/components/sidebar/presentation";
import { Sidebar } from "@/components/sidebar/sidebar";
import type { SavedSidebar } from "@/components/sidebar/state";
import { SpaceBackground } from "@/components/space/space-background";
import { HoldContext } from "@/components/ui/hold";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { hasApp } from "@/ipc";
import { cn } from "@/utils/cn";

/** What the sidebar takes of the window, for the other zones to make way for (components/sidebar/motion.ts). */
export type SidebarRoom = {
  slot: MotionValue<number>;
  pushed: MotionValue<number>;
  docked: MotionValue<number>;
  /** Where what is beside it starts, from the window's left. */
  right: number;
  /** Docked beside the page. */
  open: boolean;
  toggle: () => void;
};

export function SidebarZone({
  saved,
  space,
  toward,
  fullScreen,
  omnibox,
  address,
  onRoom
}: Pick<ComponentProps<typeof SpaceBackground>, "space" | "toward"> & {
  saved: SavedSidebar;
  /** A page has the window, and the sidebar is kept out of sight. */
  fullScreen: boolean;
  omnibox: OmniboxState;
  /** The address field's box, which the omnibox opens over. */
  address: RefObject<HTMLDivElement | null>;
  /** Says the room it takes, as it changes, and null once it is gone. The same function always. */
  onRoom: (room: SidebarRoom | null) => void;
}) {
  const sidebar = useSidebarPresentation(saved, omnibox.shown !== null && omnibox.shown.place !== "center", fullScreen);
  const { motion: moving, right, open, toggle } = sidebar;
  // What a swipe between the spaces and the Library is heard on: the box of
  // both, so it goes on as one takes the other's place under the fingers.
  const swipeArea = useRef<HTMLDivElement>(null);
  // Before the page is painted, so the other zones are never seen without it.
  // The values that move are handed over as they are, so the page moves in the
  // same frame as the sidebar.
  useLayoutEffect(() => {
    const { slot, pushed, docked } = moving;
    onRoom({ slot, pushed, docked, right, open, toggle });
  }, [right, open]);
  useLayoutEffect(() => () => onRoom(null), []);
  return (
    <>
      {/* Where the pointer brings the hidden sidebar out, with no app to watch it (components/sidebar/hover.ts). */}
      {!hasApp && !sidebar.open && !fullScreen && (
        <div className="no-drag absolute inset-y-0 left-0 w-2.5" onPointerEnter={sidebar.enter} />
      )}
      <motion.aside
        id="sidebar"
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
          <div ref={swipeArea} className="relative h-full">
            <MakesWay open={sidebar.library.open} width={sidebar.contentWidth} motion={sidebar.library.motion}>
              <Sidebar
                open={sidebar.open}
                onToggle={sidebar.toggle}
                omnibox={omnibox}
                address={address}
                onOpenLibrary={() => sidebar.library.setOpen(true)}
                onManageSpaces={() => sidebar.library.openAt({ section: "spaces" })}
                onCloseLibrary={() => sidebar.library.setOpen(false)}
                libraryOpen={sidebar.library.open}
                librarySwipe={sidebar.library.motion.swipe}
                swipeArea={swipeArea}
                visible={sidebar.presentation !== "hidden" && !sidebar.library.open}
              />
            </MakesWay>
            <Library
              open={sidebar.library.open}
              onClose={() => sidebar.library.setOpen(false)}
              width={sidebar.contentWidth}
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
    </>
  );
}
