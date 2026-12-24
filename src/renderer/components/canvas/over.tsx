// What a canvas draws over its pages: a line at its left side where a page is cut
// off, beside the strip, and the scrollbar of the row that shows.

import { motion } from "motion/react";
import type { Canvas } from "./canvas";
import { CanvasScrollbar } from "./scrollbar";

export function CanvasOver({ canvas: { row, cut, scrollTo } }: { canvas: Canvas }) {
  if (!row) return null;
  return (
    <>
      <motion.div
        aria-hidden
        style={{ opacity: cut }}
        className="pointer-events-none absolute inset-y-0 left-0 z-1 w-px bg-separator transition-opacity duration-100"
      />
      <CanvasScrollbar key={row.id} row={row} scrollTo={scrollTo} />
    </>
  );
}
