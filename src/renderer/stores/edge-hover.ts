// Whether the pointer is over something that floats out from the window's
// edge, or at the edge that brings it out. The app works it out from each
// move it sees (windows/window/hover.rs): beyond the window's edge too, and
// never missing a quick move across it, as the page's own events would. The
// page gives it the regions. With no app (the dev server), the page's own
// events over the edge and what floats out do it.

import { useEffect, useState } from "react";
import { hasApp, type HoverRegion, type HoverRegions } from "@/ipc";
import { logFailure } from "@/utils/log";
import { pageInset, useWindowMargins } from "./margins";

/**
 * How far beyond the window's edge the pointer counts for what is out, while
 * the window is in use: one that slips off the edge does not send it away.
 */
export const BEYOND = 100;

// How far in from the window's edge the pointer brings something out, at
// least: with no gap round the page, a strip over it.
const EDGE = 4;

/** The regions of what nothing may bring out. */
export const NO_REGIONS: HoverRegions = { reveal: [], keep: [], revealWhilePressed: false, out: false };

/** The calls that give the app the regions of one thing that floats out, and say as the pointer comes over it or leaves. */
export type HoverCalls = {
  setRegions: (regions: HoverRegions) => Promise<boolean>;
  onHovered: (listener: (over: boolean) => void) => () => void;
};

/** `calls` never change. `regions` are sent as they change, so are the same object until they do. */
export function useEdgeHover(calls: HoverCalls, regions: HoverRegions) {
  const [over, setOver] = useState(false);

  useEffect(() => (hasApp ? calls.onHovered(setOver) : undefined), []);
  useEffect(() => {
    if (!hasApp) return;
    let current = true;
    calls
      .setRegions(regions)
      .then((now) => current && setOver(now))
      .catch(logFailure);
    // An answer to regions since replaced is old.
    return () => {
      current = false;
    };
  }, [regions]);

  // Gone, nothing is left for the pointer to bring out.
  useEffect(
    () => () => {
      if (hasApp) calls.setRegions(NO_REGIONS).catch(logFailure);
    },
    []
  );

  return {
    over,
    /** The pointer came over it or the edge, by the page's own events (no app only). */
    enter: () => !hasApp && setOver(true),
    /** It left them, by the page's own events (no app only). */
    leave: () => !hasApp && setOver(false)
  };
}

/** How far in from the window's edge the pointer brings something out: the gap round the page, or a strip over it if that is wider. */
export const useRevealEdge = () => Math.max(pageInset(useWindowMargins()), EDGE);

/** The region between these edges. */
export function hoverBox(left: number, right: number, top: number, bottom: number): HoverRegion {
  return { x: left, y: top, width: right - left, height: bottom - top };
}

/** The window's height or width, as it changes. */
export function useWindowExtent(side: "innerHeight" | "innerWidth") {
  const [extent, setExtent] = useState(window[side]);
  useEffect(() => {
    const resized = () => setExtent(window[side]);
    window.addEventListener("resize", resized);
    return () => window.removeEventListener("resize", resized);
  }, [side]);
  return extent;
}
