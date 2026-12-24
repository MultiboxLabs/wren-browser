// Dragging a tab in the strip: along its pill, to another, or between two, where
// it gets a row of its own (landing.ts). It is the platform's own drag, as the
// sidebar's is (sidebar/drag/item-drag.ts), but of a tab of this strip and taken
// by it alone. The app moves the tab (src/main/tabs/rows.rs), and the pills then
// slide to their new places (slide.ts).

import { type DragEvent, type RefObject, useRef, useState } from "react";
import { holdForDrag, holdThroughDrag, whenDragEnds } from "@/components/sidebar/drag/drag-hold";
import { useEdgeScroll } from "@/components/sidebar/drag/edge-scroll";
import { canvas } from "@/ipc";
import { useReadTabs, useTabShape } from "@/state/browser";
import { logFailure } from "@/utils/log";
import { landingAt, type PillBox, type StripLanding, type UnitBox } from "./landing";

/** The attributes that mark a row's pill, and a tab's tile by its ID. */
export const PILL_MARK = "data-strip-row";
export const TILE_MARK = "data-strip-tab";

/** What says a drag is a tab of a strip's. */
const STRIP_TYPE = "application/x-wren-strip-tab";

export function useStripDrag(scroller: RefObject<HTMLElement | null>) {
  const { splits } = useTabShape();
  const readTabs = useReadTabs();
  const [dragged, setDragged] = useState<number | null>(null);
  const [landing, setLanding] = useState<StripLanding | null>(null);
  const edges = useEdgeScroll();
  // The tab held, from the start of its drag, before it is drawn so.
  const held = useRef<number | null>(null);

  const isPinned = (tab: number) => readTabs().tabs.find(({ id }) => id === tab)?.role === "pin";

  const readPills = (): PillBox[] =>
    [...(scroller.current?.querySelectorAll(`[${PILL_MARK}]`) ?? [])].map((pill) => {
      const units: UnitBox[] = [];
      for (const tile of pill.querySelectorAll(`[${TILE_MARK}]`)) {
        const tab = Number(tile.getAttribute(TILE_MARK));
        const { top, bottom } = tile.getBoundingClientRect();
        const last = units.at(-1);
        if (last && splits.some(({ first, second }) => last.tabs[0] === first && tab === second)) {
          last.tabs.push(tab);
          last.bottom = bottom;
        } else units.push({ tabs: [tab], top, bottom, pinned: isPinned(tab) });
      }
      const { top, bottom, left, width } = pill.getBoundingClientRect();
      return { top, bottom, left, width, units };
    });

  const follow = (y: number) => {
    const next = held.current === null ? null : landingAt(readPills(), y, held.current);
    setLanding((shown) => (JSON.stringify(shown) === JSON.stringify(next) ? shown : next));
    return next;
  };
  const leave = () => {
    edges.stop();
    setLanding(null);
  };
  const isOurs = (event: DragEvent) => held.current !== null && event.dataTransfer.types.includes(STRIP_TYPE);

  return {
    dragged,
    landing,
    /** For a tab's tile. A pin's tab stays in its row. */
    tile: (tab: number) => ({
      [TILE_MARK]: tab,
      draggable: true,
      onPointerDown: (event: { button: number }) => {
        if (event.button === 0) holdForDrag();
      },
      onDragStart: (event: DragEvent) => {
        if (isPinned(tab)) return event.preventDefault();
        holdThroughDrag();
        event.dataTransfer.effectAllowed = "move";
        event.dataTransfer.setData(STRIP_TYPE, "");
        held.current = tab;
        // Once Chromium has drawn the drag's image, which is of the tile as it was.
        const frame = requestAnimationFrame(() => setDragged(tab));
        whenDragEnds(() => {
          cancelAnimationFrame(frame);
          held.current = null;
          setDragged(null);
          leave();
        });
      }
    }),
    /** For the strip, all of which takes the drop. */
    zone: {
      onDragOver: (event: DragEvent) => {
        if (!isOurs(event)) return;
        event.preventDefault();
        event.dataTransfer.dropEffect = "move";
        follow(event.clientY);
        if (scroller.current) edges.follow(scroller.current, event.clientX, event.clientY, (_, y) => follow(y));
      },
      onDragLeave: (event: DragEvent) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) leave();
      },
      onDrop: (event: DragEvent) => {
        if (!isOurs(event)) return;
        event.preventDefault();
        const landed = follow(event.clientY);
        if (landed && held.current !== null) canvas.move(held.current, landed.to).catch(logFailure);
      }
    }
  };
}
