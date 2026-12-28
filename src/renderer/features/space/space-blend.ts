// As the sidebar's content moves between spaces, the window's colour goes
// with it: its space's colours are mixed with those of the space the content
// moves toward, by how far it has got (`--blend`, 0 to 1). So the window is
// that space's colour as its content arrives. Light or dark, and the blur's
// tint that goes with it, stay the window's space's until the window switches.
// While the content moves the colours don't tween (`data-space-sliding`), as
// the blend draws them at once. The switch itself changes nothing that shows:
// the space the window was on becomes the one mixed in, as far off as the new
// one was.
//
// Only what shows the space's colour as the content moves is mixed: the
// window's background (space-background.tsx) and what is around the content
// in the sidebar (blended-colours.tsx). Each has `--blend` on itself. On
// <html> it would be every element's, and each frame would work out the style
// of the whole page again, the hidden tabs' among it. The rest of the page
// takes the new space's colour as the window switches.

import { type MotionValue, useMotionValue } from "motion/react";
import { useLayoutEffect, useMemo, useState } from "react";
import type { Space } from "@/stores/space-look";
import { useSlide } from "./space-provider";

/** The space whose colours are mixed in, or null, and how much of them. */
export type SpaceBlend = { toward: Space | null; amount: MotionValue<number> };

/**
 * Follows the content as it moves, and keeps `data-space-sliding` on <html>
 * while it does. The same object until the space it moves toward changes.
 */
export function useSpaceBlend(): SpaceBlend {
  const { slide, beside } = useSlide();
  const amount = useMotionValue(0);
  // The slot the strip moves toward: the nearest one drawn beside, past
  // where it has got, the way it has moved, or the furthest drawn short of
  // it; 0 while it is in place.
  const [slot, setSlot] = useState(0);
  useLayoutEffect(() => {
    document.documentElement.toggleAttribute("data-space-sliding", slide.beside);
    if (!slide.beside) {
      amount.set(0);
      setSlot(0);
      return;
    }
    const follow = () => {
      const width = slide.pitch.get();
      const at = width > 0 ? -slide.x.get() / width : 0;
      amount.set(Math.min(Math.abs(at), 1));
      // Past the last space drawn that way, as the content gives past the
      // end of a swipe, it is still that space.
      const way = Math.sign(at);
      let slot = Math.abs(at) < 0.01 ? 0 : way * Math.max(1, Math.ceil(Math.abs(at)));
      while (Math.abs(slot) > 1 && slide.drawnAt(slot) === undefined) slot -= way;
      setSlot(slot);
    };
    follow();
    const stops = [slide.x.on("change", follow), slide.pitch.on("change", follow)];
    return () => stops.forEach((stop) => stop());
  }, [slide.beside]);
  const toward = beside.find((each) => each.slot === slot)?.space ?? null;
  return useMemo(() => ({ toward, amount }), [toward, amount]);
}
