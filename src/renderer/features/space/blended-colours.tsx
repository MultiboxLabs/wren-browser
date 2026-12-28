// What is around the sidebar's content, in the window's space's colour mixed
// with that of the space the content moves toward (space-blend.ts), so it
// changes colour with the window's background behind it. The palettes are made
// again from it here (`data-content-scheme`, index.css), and not for the page.

import { motion, type MotionStyle } from "motion/react";
import type { ReactNode } from "react";
import type { Space } from "@/stores/space-look";
import { cssColor } from "@/utils/theme/color";
import type { SpaceBlend } from "./space-blend";

export function BlendedColours({ space, blend, children }: { space: Space; blend: SpaceBlend; children: ReactNode }) {
  const { toward, amount } = blend;
  return (
    // No box of its own: what is in it is laid out as if it weren't here.
    <motion.div
      data-content-scheme={space.scheme}
      data-space-blended=""
      style={
        {
          "--space-own": cssColor(space.color),
          "--space-to": cssColor((toward ?? space).color),
          "--blend": amount
        } as MotionStyle
      }
      className="contents"
    >
      {children}
    </motion.div>
  );
}
