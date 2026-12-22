// The caption bar that hides by itself (window-caption.tsx): whether it is
// out, as the app sees the pointer at the window's top edge
// (state/edge-hover.ts), and how it comes and goes.
//
// It is no panel over the page. The cards make way for it, so they keep
// their own shadows and corners, and it is on the window itself, as the
// fixed bar is. The pages go down with them at the size they have,
// clipped at the bottom, so Chromium never lays them out again (card.css).

import { animate, type MotionValue, useMotionValue, useReducedMotion } from "motion/react";
import { useEffect, useLayoutEffect, useMemo, useState } from "react";
import { appWindow, type HoverRegions } from "@/ipc";
import { pageInset } from "@/components/sidebar/motion";
import { BEYOND, EDGE, hoverBox, NO_REGIONS, useEdgeHover, useWindowExtent } from "@/state/edge-hover";
import { useWindowMargins } from "@/state/margins";
import { EASE_SLIDE } from "@/utils/motion";

/** The caption bar's height, as `h-10`. */
export const CAPTION_HEIGHT = 40;

// As brisk as the sidebar (sidebar/motion.ts).
const transition = { duration: 0.15, ease: EASE_SLIDE } as const;

// How long the pointer has to be at the edge, or off the bar, before the bar
// follows, in milliseconds: the page moves with it, so one that only brushes
// the edge, or slips off the bar and back, moves nothing.
const WAIT = 50;

const calls = { setRegions: appWindow.setTopBarRegions, onHovered: appWindow.onTopBarHovered };

export type AutoHideCaption = {
  /** How far down from the window's top it reaches, from 0 to `CAPTION_HEIGHT`. */
  reach: MotionValue<number>;
  /** It is out, or still on its way back. */
  present: boolean;
  /** Where it starts: the right edge of the sidebar beside it. */
  left: number;
  /** How far in from the window's top edge the pointer brings it out. */
  edge: number;
  /** The pointer came to the edge or the bar, by the page's own events (no app only). */
  enter: () => void;
  /** It left them, by the page's own events (no app only). */
  leave: () => void;
};

/**
 * `left`: the right edge of the sidebar beside it, 0 with none. `enabled`:
 * false while nothing may bring it out: the setting is off, or a page is full
 * screen.
 */
export function useAutoHideCaption({ left, enabled }: { left: number; enabled: boolean }): AutoHideCaption {
  const width = useWindowExtent("innerWidth");
  // The gap above the page, if wider.
  const edge = Math.max(pageInset(useWindowMargins()), EDGE);
  const regions = useMemo(
    () => (enabled ? captionRegions(left, width, edge) : NO_REGIONS),
    [left, width, edge, enabled]
  );
  const { over, enter, leave } = useEdgeHover(calls, regions);

  const [settled, setSettled] = useState(false);
  useEffect(() => {
    if (over === settled) return;
    const wait = setTimeout(() => setSettled(over), WAIT);
    return () => clearTimeout(wait);
  }, [over, settled]);

  const out = settled && enabled;
  const reach = useMotionValue(0);
  const [present, setPresent] = useState(false);
  if (out && !present) setPresent(true);
  const still = useReducedMotion();
  useLayoutEffect(() => {
    const moved = animate(reach, out ? CAPTION_HEIGHT : 0, still ? { duration: 0 } : transition);
    if (out) return;
    // Once it is back, unless it came out again meanwhile.
    let cancelled = false;
    moved.then(() => cancelled || setPresent(false));
    return () => {
      cancelled = true;
    };
  }, [out]);

  return { reach, present, left, edge, enter, leave };
}

/**
 * Regions for the bar from `left` to the right of a window `width` wide. The
 * window's top edge brings it out, but not from beyond the window, where the
 * pointer is on its way to something else. Once out, it stays for a pointer
 * that slips off the window's top or right edge. A drag or a selection that
 * reaches the edge brings nothing out, as the page would move under it.
 */
export function captionRegions(left: number, width: number, edge: number): HoverRegions {
  return {
    reveal: [hoverBox(left, width, 0, edge)],
    keep: [hoverBox(left, width + BEYOND, -BEYOND, CAPTION_HEIGHT)],
    revealWhilePressed: false,
    out: false
  };
}
