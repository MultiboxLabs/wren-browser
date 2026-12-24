// The scrollbar of the canvas's row, while the row is longer than its room: a
// thin thumb in the gap under the pages, as wide as they are, or over their
// bottom edge with no gap there (Window Margins off). The thumb is dragged, a
// press beside it brings it there, and a wheel over it scrolls. It isn't
// Chromium's own, as nothing here is a scroller: the pages are moved by their
// boxes (layout.ts).

import { motion, useTransform } from "motion/react";
import { type PointerEvent, useRef } from "react";
import type { Canvas, ScrolledRow } from "./canvas";
import { lengthOf } from "./layout";

export function CanvasScrollbar({ row, scrollTo }: { row: ScrolledRow; scrollTo: Canvas["scrollTo"] }) {
  const track = useRef<HTMLDivElement>(null);
  // How far into the thumb it is held, as a share of the track.
  const held = useRef<number | null>(null);
  const { scroll } = row;
  const length = lengthOf(row);
  const left = useTransform(() => `${(scroll.get() / length) * 100}%`);
  if (length <= 1) return null;

  const thumb = 1 / length;
  const along = (event: PointerEvent) => {
    const { left, width } = track.current!.getBoundingClientRect();
    return (event.clientX - left) / width;
  };
  const release = () => (held.current = null);
  return (
    <div
      ref={track}
      aria-hidden
      className="no-drag group absolute inset-x-0 -bottom-(--page-inset) z-1 h-2.5"
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        const into = along(event) - scroll.get() / length;
        // Beside the thumb, its middle comes to the pointer.
        held.current = into >= 0 && into <= thumb ? into : thumb / 2;
        scrollTo((along(event) - held.current) * length);
      }}
      onPointerMove={(event) => {
        if (held.current !== null) scrollTo((along(event) - held.current) * length);
      }}
      onPointerUp={release}
      onPointerCancel={release}
      onLostPointerCapture={release}
      onWheel={(event) => {
        const by = Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY;
        scrollTo(scroll.get() + by / event.currentTarget.clientWidth);
      }}
    >
      <motion.div style={{ left, width: `${thumb * 100}%` }} className="absolute inset-y-0 grid items-end pb-px">
        <div className="h-0.75 rounded-full bg-fg-3 opacity-50 transition-opacity duration-150 group-hover:opacity-100 group-active:opacity-100" />
      </motion.div>
    </div>
  );
}
