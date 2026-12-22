// Whether the pointer is over the caption bar that hides by itself, or at the
// window's top edge, which brings it out (state/edge-hover.ts).

import { useMemo } from "react";
import { appWindow, type HoverRegions } from "@/ipc";
import { pageInset } from "@/components/sidebar/motion";
import { BEYOND, EDGE, hoverBox, NO_REGIONS, useEdgeHover, useWindowExtent } from "@/state/edge-hover";
import { useWindowMargins } from "@/state/margins";

/** The caption bar's height, as `h-10`. */
export const CAPTION_HEIGHT = 40;

const calls = { setRegions: appWindow.setTopBarRegions, onHovered: appWindow.onTopBarHovered };

/** `left`: where the bar starts, right of the sidebar. `enabled`: false while nothing may bring it out. */
export function useCaptionHover({ left, enabled }: { left: number; enabled: boolean }) {
  const width = useWindowExtent("innerWidth");
  // The gap above the page, if wider.
  const edge = Math.max(pageInset(useWindowMargins()), EDGE);
  const regions = useMemo(
    () => (enabled ? captionRegions(left, width, edge) : NO_REGIONS),
    [left, width, edge, enabled]
  );
  return { ...useEdgeHover(calls, regions), edge };
}

/**
 * Regions for the bar from `left` to the right of a window `width` wide. The
 * window's top edge brings it out, but not from beyond the window, where the
 * pointer is on its way to something else. Once out, it stays for a pointer
 * that slips off the window's top or right edge.
 */
export function captionRegions(left: number, width: number, edge: number): HoverRegions {
  return {
    reveal: [hoverBox(left, width, 0, edge)],
    keep: [hoverBox(left, width + BEYOND, -BEYOND, CAPTION_HEIGHT)],
    out: false
  };
}
