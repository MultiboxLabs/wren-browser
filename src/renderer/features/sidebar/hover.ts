// Whether the pointer is over the floating sidebar, or at the window's left
// edge, which brings it out (features/window/edge-hover.ts).

import { useMemo } from "react";
import { type HoverRegion, sidebar } from "@/ipc";
import {
  BEYOND,
  hoverBox,
  NO_REGIONS,
  useEdgeHover,
  useRevealEdge,
  useWindowExtent
} from "@/features/window/edge-hover";
import { WINDOW_BUTTONS } from "@/features/window/native-buttons";
import { floatingRight } from "./motion";
import { hasNativeWindowButtons } from "@/utils/platform";

const calls = { setRegions: sidebar.setHoverRegions, onHovered: sidebar.onHovered };

/**
 * `out`: whether the sidebar is out for something other than the pointer
 * (docked, or held out by what it opened). `width`: its width as it floats,
 * its padding not in it. `enabled`: false while nothing may bring it out (a
 * page full screen).
 */
export function useSidebarHover({ out, width, enabled }: { out: boolean; width: number; enabled: boolean }) {
  const height = useWindowExtent("innerHeight");
  const edge = useRevealEdge();
  const regions = useMemo(
    () =>
      enabled
        ? {
            reveal: revealRegions(edge, height),
            // The sidebar as it floats, and the edge beside it.
            keep: [hoverBox(-BEYOND, floatingRight(width), 0, height)],
            // For a tab dragged to it.
            revealWhilePressed: true,
            out
          }
        : { ...NO_REGIONS, out },
    [out, width, enabled, height, edge]
  );
  return useEdgeHover(calls, regions);
}

/**
 * Regions that bring out the floating sidebar when the pointer enters them:
 * the window's left edge (and beyond it, for one that slips off it), plus the top-left strip above the
 * page on platforms with movable native window buttons there.
 */
export function revealRegions(
  edge: number,
  height: number,
  nativeWindowButtons = hasNativeWindowButtons()
): HoverRegion[] {
  const regions = [
    // The window's left edge, up to the page.
    hoverBox(-BEYOND, edge, 0, height)
  ];
  if (nativeWindowButtons) {
    // Above the page, where the window's buttons are while it is out.
    regions.push(hoverBox(0, WINDOW_BUTTONS.inset + WINDOW_BUTTONS.width, 0, edge));
  }
  return regions;
}
