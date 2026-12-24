// The sidebar, a zone of the browser's window (browser-window.tsx), left of the
// view area: the sidebar or the Library in its place, on the panel it floats
// on, the strip that resizes it, and the window's edge that brings it out.
// How it is shown is sidebar/presentation.ts's.

import { motion } from "motion/react";
import type { ComponentProps, RefObject } from "react";
import { Library, MakesWay } from "@/components/library/library";
import type { OmniboxState } from "@/components/omnibox/shown";
import { SIDEBAR_WIDTH, type useSidebarPresentation } from "@/components/sidebar/presentation";
import { Sidebar } from "@/components/sidebar/sidebar";
import { SpaceBackground } from "@/components/space/space-background";
import { HoldContext } from "@/components/ui/hold";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { hasApp } from "@/ipc";
import { cn } from "@/utils/cn";

export function SidebarZone({
  sidebar,
  space,
  toward,
  fullScreen,
  omnibox,
  address
}: Pick<ComponentProps<typeof SpaceBackground>, "space" | "toward"> & {
  sidebar: ReturnType<typeof useSidebarPresentation>;
  /** A page has the window, and the sidebar is kept out of sight. */
  fullScreen: boolean;
  omnibox: OmniboxState;
  /** The address field's box, which the omnibox opens over. */
  address: RefObject<HTMLDivElement | null>;
}) {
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
    </>
  );
}
