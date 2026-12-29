// Dragging a tab in the strip: along its pill, to another, or between two, where
// it gets a row of its own (landing.ts). It is the platform's own drag, as the
// sidebar's is (sidebar/drag/item-drag.ts), but of a tab of this strip and taken
// by it alone. A page dragged here from the canvas is taken too, by the same places
// (canvas/lift.ts). The app moves the tab (src/main/features/tabs/rows.rs), and the pills
// then slide to their new places (slide.ts).

import { type DragEvent, type RefObject, useEffect, useEffectEvent, useRef, useState } from "react";
import { offerDropZone } from "@/features/canvas/drop-zone";
import { unitsOf } from "@/features/canvas/places";
import { holdForDrag, holdThroughDrag, whenDragEnds } from "@/utils/drag-hold";
import { useEdgeScroll } from "@/hooks/use-edge-scroll";
import { canvas } from "@/ipc";
import { useReadTabs, useTabShape } from "@/stores/browser";
import { logFailure } from "@/utils/log";
import { landingAt, type PillBox, type StripLanding } from "./landing";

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
      const tiles = [...pill.querySelectorAll(`[${TILE_MARK}]`)].map((tile) => {
        const { top: start, bottom: end } = tile.getBoundingClientRect();
        return { tab: Number(tile.getAttribute(TILE_MARK)), start, end };
      });
      const { top, bottom, left, width } = pill.getBoundingClientRect();
      return { top, bottom, left, width, units: unitsOf(tiles, splits, isPinned) };
    });

  // Where `tab` would land at `y`, which the strip then shows.
  const follow = (tab: number | null, y: number) => {
    const next = tab === null ? null : landingAt(readPills(), y, tab);
    setLanding((shown) => (JSON.stringify(shown) === JSON.stringify(next) ? shown : next));
    return next;
  };
  const leave = () => {
    edges.stop();
    setLanding(null);
  };
  // A page of the canvas's, held over the strip.
  const followPage = useEffectEvent((tab: number, x: number, y: number) => {
    const box = scroller.current?.closest("nav")?.getBoundingClientRect();
    const over = box !== undefined && x < box.right;
    if (over) follow(tab, y);
    else setLanding(null);
    return over;
  });
  const dropPage = useEffectEvent((tab: number, y: number) => {
    const landed = follow(tab, y);
    return landed && canvas.move(tab, landed.to);
  });
  useEffect(
    () =>
      offerDropZone({
        follow: (tab, x, y) => followPage(tab, x, y),
        leave: () => setLanding(null),
        drop: (tab, y) => dropPage(tab, y)
      }),
    []
  );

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
        follow(held.current, event.clientY);
        if (scroller.current)
          edges.follow(scroller.current, event.clientX, event.clientY, (_, y) => follow(held.current, y));
      },
      onDragLeave: (event: DragEvent) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) leave();
      },
      onDrop: (event: DragEvent) => {
        if (!isOurs(event)) return;
        event.preventDefault();
        const landed = follow(held.current, event.clientY);
        if (landed && held.current !== null) canvas.move(held.current, landed.to).catch(logFailure);
      }
    }
  };
}
