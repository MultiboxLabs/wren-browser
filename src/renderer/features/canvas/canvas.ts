// The canvas of a window laid out as a stack
// (features/window/layout-mode.ts): its tabs' rows as rows of pages, one
// above another (layout.ts). The row of the active tab shows, and the canvas
// slides to it from the row that did (slide.ts). A row is scrolled to show
// the active tab whole as it becomes active, and is otherwise where its
// scrollbar (scrollbar.tsx) puts it, or where it was left. A page whose tab
// closes is seen to leave it (closing.ts), one resized to take its new width
// (resizing.ts), and one moved to go along its row (moving.ts). One that is
// dragged is under the pointer (lift.ts).
//
// Here is only where the pages go (`Arranged`, tab-view/placement.ts). The elements
// they are in are tab-view.tsx's, the same ones in every layout, so none is made
// anew as the layout changes.

import {
  animate,
  type MotionStyle,
  type MotionValue,
  motionValue,
  useMotionValue,
  useMotionValueEvent,
  useTransform
} from "motion/react";
import { useLayoutEffect, useMemo, useRef, useState } from "react";
import type { Arranged } from "@/features/tab-view/placement";
import { useStableCallback } from "@/hooks/use-stable-callback";
import { useTabShape } from "@/stores/browser";
import type { TabRow } from "@/stores/rows";
import { prefersReducedMotion } from "@/utils/motion";
import { useClosing } from "./closing";
import {
  canvasClip,
  columnsOf,
  drawnIn,
  isCut,
  layOut,
  leftOf,
  leftRoom,
  PICKED_UP,
  placeOf,
  restFor,
  ROW,
  type Row,
  scrollOf,
  type Sight,
  sightAt,
  strayColumn,
  withinEnds
} from "./layout";
import { liftedRow, useLift } from "./lift";
import { useMoving } from "./moving";
import { RESIZE, useResizing } from "./resizing";
import { useRowSlide } from "./slide";
import { useSteps } from "./steps";

/** How a row glides to a tab. */
const GLIDE = { type: "spring", visualDuration: 0.25, bounce: 0 } as const;

/** How far each row is scrolled, by its ID, for as long as the window is open. */
class Scrolls {
  private kept = new Map<string, MotionValue<number>>();

  of(id: string) {
    const scroll = this.kept.get(id) ?? motionValue(0);
    this.kept.set(id, scroll);
    return scroll;
  }
}

/** A row, and how far it is scrolled: 1 is as far as the pages' room is wide. */
export type ScrolledRow = Row & { scroll: MotionValue<number> };

export type Canvas = {
  /** The row that shows, or that the canvas slides to; null while none does. */
  row: ScrolledRow | null;
  arranged: Arranged;
  /** 1 while a page is cut off at the canvas's left side, or else 0. */
  cut: MotionValue<number>;
  /** Scrolls the row to `offset` at once, or to its end before it. */
  scrollTo: (offset: number) => void;
  /** Glides to a tab of the row that shows. */
  reveal: (tab: number) => void;
};

// The rows of a window without a canvas, always the same.
const NO_ROWS: TabRow[] = [];

/**
 * The canvas, showing the row of `active`, the tab laid out as the window's, or
 * null for none. With `on` false, as in a window with a sidebar, it lays out no
 * rows, which would be one for every tab.
 */
export function useCanvas(active: number | null, on: boolean): Canvas {
  const shape = useTabShape();
  const everyRow = on ? shape.rows : NO_ROWS;
  const [scrolls] = useState(() => new Scrolls());
  // The columns in sight, not how far the row is scrolled, so that what draws
  // the canvas is drawn again only as a column comes or goes.
  const [sight, setSight] = useState<Sight>({ first: 0, last: 0 });
  const see = (row: Row, offset: number) => {
    const now = sightAt(row, offset);
    setSight((was) => (was.first === now.first && was.last === now.last ? was : now));
  };
  const closing = useClosing({ space: shape.space, rows: everyRow, tab: on ? active : null }, sight, (row) =>
    scrolls.of(row).get()
  );
  const { leaving } = closing;
  const { space, rows: tabRows, tab: shown } = closing.shown;
  const { lift, gripOf } = useLift(tabRows, (row) => scrolls.of(row));
  const held = lift?.tab;
  const order = lift?.order;
  const rows = useMemo(
    () => tabRows.map((row, at): ScrolledRow => ({ ...layOut(liftedRow(row, order), at), scroll: scrolls.of(row.id) })),
    [tabRows, order, scrolls]
  );
  const row = (shown !== null && rows.find(({ tabs }) => tabs.includes(shown))) || null;
  const at = row && shown !== null ? row.tabs.indexOf(shown) : -1;
  const { resizing, waiting, begin } = useResizing(row);
  const moving = useMoving(row, shown);
  const places = useMemo(() => {
    const strays = leaving.filter(({ row }) => row === null).map(strayColumn);
    const columns = [...rows.flatMap((row) => columnsOf(row, leaving, resizing, moving, held)), ...strays];
    return new Map(columns.map(([tab, column]) => [tab, placeOf(column)]));
  }, [rows, leaving, resizing, moving, held]);
  const { place, span } = useRowSlide(space, row, rows);

  const unscrolled = useMotionValue(0);
  useMotionValueEvent(row?.scroll ?? unscrolled, "change", (now) => {
    if (row) see(row, now);
  });

  const glide = ({ scroll, ...row }: ScrolledRow, at: number, motion: typeof GLIDE | typeof RESIZE = GLIDE) => {
    const rest = restFor(row, at, scroll.get());
    if (prefersReducedMotion()) scroll.jump(rest);
    else void animate(scroll, rest, motion);
  };
  // The tab each row last showed, which going to the row goes back to.
  const last = useRef(new Map<string, number>());
  const scrolled = useRef<string | null>(null);
  useLayoutEffect(() => {
    if (!row || shown === null) return;
    last.current.set(row.id, shown);
    if (scrolled.current === row.id) {
      // One held scrolls the row itself.
      if (lift && row.tabs.includes(lift.tab)) return see(row, row.scroll.get());
      see(row, row.scroll.get());
      // With the card of a page being resized, once that moves (`onHeld`).
      return waiting ? row.scroll.stop() : glide(row, at, moving.length > 0 ? RESIZE : GLIDE);
    }
    // Another row is scrolled to its tab before it slides in.
    scrolled.current = row.id;
    const rest = restFor(row, at, row.scroll.get());
    row.scroll.jump(rest);
    see(row, rest);
  }, [row?.id, row && String(row.widths), shown, at]);

  useSteps(rows, row, shown, last);

  // The rows it slides past are drawn as they were left, from the one it leaves.
  const passed = span ? rows.slice(span.first, span.last + 1).filter(({ id }) => id !== row?.id) : [];
  const clip = useTransform(() =>
    row
      ? canvasClip(
          span !== null,
          [row, ...passed].map((each) => leftRoom(each, each.scroll.get()))
        )
      : "none"
  );
  const cut = useTransform((): number => (row && isCut(row, row.scroll.get()) ? 1 : 0));
  const drawn = [
    ...passed.flatMap((each) => drawnIn(each, sightAt(each, each.scroll.get()))),
    // The active one too, before the row has scrolled to it.
    ...(row && shown !== null ? [...drawnIn(row, sight), shown] : []),
    ...leaving.map(({ tab }) => tab).filter((tab) => places.has(tab)),
    ...(held === undefined ? [] : [held])
  ];
  const inSight = [...(row?.tabs.slice(sight.first, sight.last + 1) ?? []), held];
  // Its card moves now, and the row with it. The same all along, so that no
  // page's slot is drawn again for it.
  const onHeld = useStableCallback((tab: number) => {
    if (begin(tab) && row) glide(row, at, RESIZE);
  });
  const arranged: Arranged = {
    shows: row !== null,
    style: {
      [ROW]: place,
      ...Object.fromEntries(rows.map(({ at, scroll }) => [scrollOf(at), scroll])),
      ...Object.fromEntries([...resizing, ...moving, ...leaving].map(({ tab, left }) => [leftOf(tab), left])),
      ...(lift && { [leftOf(lift.tab)]: lift.left, [PICKED_UP]: lift.pickedUp }),
      clipPath: clip
    } as MotionStyle,
    places,
    drawn: new Set(drawn),
    ahead: new Set(row?.tabs.filter((tab) => !inSight.includes(tab))),
    kept: closing.kept,
    onPictured: closing.pictured,
    gripOf,
    onHeld
  };
  return {
    row,
    arranged,
    cut,
    scrollTo: (to) => row?.scroll.jump(withinEnds(row, to)),
    reveal: (tab) => {
      const at = row ? row.tabs.indexOf(tab) : -1;
      if (row && at >= 0) glide(row, at);
    }
  };
}
