// What a canvas draws over its pages: a line at its left side where a page is cut
// off, beside the strip; a handle at the right of each page, which resizes it by
// the same steps as the keys do (steps.ts); and the scrollbar of the row that shows.

import { motion } from "motion/react";
import { useRef } from "react";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { canvas as canvasOfApp } from "@/ipc";
import { useExtent } from "@/hooks/use-extent";
import { logFailure } from "@/utils/log";
import type { Canvas } from "./canvas";
import { GAP, snapWidth, WIDTH_STEP } from "./layout";
import { CanvasScrollbar } from "./scrollbar";

export function CanvasOver({ canvas: { row, arranged, cut, scrollTo } }: { canvas: Canvas }) {
  const box = useRef<HTMLDivElement>(null);
  const room = useExtent(box, false) + GAP;
  if (!row) return null;
  return (
    <>
      <div ref={box} className="pointer-events-none absolute inset-0" />
      <motion.div
        aria-hidden
        style={{ opacity: cut }}
        className="pointer-events-none absolute inset-y-0 left-0 z-1 w-px bg-separator transition-opacity duration-quick"
      />
      {row.tabs.map(
        (tab, at) =>
          !arranged.ahead.has(tab) && (
            // The page's own box, so the handle goes where that does.
            <div key={tab} style={arranged.places.get(tab)?.style} className="pointer-events-none absolute z-1">
              <PageHandle tab={tab} width={row.widths[at]} room={room} />
            </div>
          )
      )}
      <CanvasScrollbar key={row.id} row={row} scrollTo={scrollTo} />
    </>
  );
}

// In the gap after a page. The page takes the step nearest the pointer as it
// passes, so it is laid out once for each and not all along the way.
function PageHandle({ tab, width, room }: { tab: number; width: number; room: number }) {
  // The width asked for last in this drag: the app's answer comes a little after.
  const asked = useRef<number | null>(null);
  const points = (share: number) => Math.round(share * room - GAP);
  return (
    <ResizeHandle
      width={points(width)}
      range={{ min: points(WIDTH_STEP), max: points(1) }}
      edge="right"
      grip
      className="pointer-events-auto absolute inset-y-0"
      style={{ left: "100%", width: GAP }}
      onResize={(to) => {
        const next = snapWidth((to + GAP) / room);
        if (next === (asked.current ?? width)) return;
        asked.current = next;
        canvasOfApp.setWidth(tab, next).catch(logFailure);
      }}
      onEnd={() => (asked.current = null)}
    />
  );
}
