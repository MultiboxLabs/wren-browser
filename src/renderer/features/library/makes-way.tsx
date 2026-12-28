import { motion, useTransform } from "motion/react";
import type { ReactNode } from "react";
import { type LibraryMotion, sidebarShift } from "./motion";

/**
 * The sidebar's content, which makes way for the Library while it is open:
 * kept as it was, and hidden rather than transparent once it has gone. It
 * keeps its `width` as the rail widens the sidebar, so it doesn't stretch.
 */
export function MakesWay({
  open,
  width,
  motion: steps,
  children
}: {
  open: boolean;
  width: number;
  motion: LibraryMotion;
  children: ReactNode;
}) {
  const x = useTransform(() => sidebarShift(steps));
  const visibility = useTransform(() => (steps.sidebar.get() === 0 ? "hidden" : "visible"));
  return (
    <motion.div inert={open} style={{ width, opacity: steps.sidebar, x, visibility }} className="h-full">
      {children}
    </motion.div>
  );
}
