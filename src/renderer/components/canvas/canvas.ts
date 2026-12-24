// The canvas of a window laid out as a stack (state/layout-mode.ts): its tabs'
// rows as rows of pages, one above another (layout.ts). The row of the active tab
// shows, and the canvas slides to it from the row that did (slide.ts). A row is
// scrolled to show the active tab whole as it becomes active, and is otherwise
// where its scrollbar (scrollbar.tsx) puts it, or where it was left. A page whose
// tab closes is seen to leave it (closing.ts), and one resized to take its new
// width (resizing.ts).
//
// Here is only where the pages go. The elements they are in are tab-view.tsx's,
// the same ones in every layout, so none is made anew as the layout changes.

import {
  animate,
  type MotionStyle,
  type MotionValue,
  motionValue,
  useMotionValue,
  useMotionValueEvent,
  useTransform
} from "motion/react";
import { useEffect, useEffectEvent, useLayoutEffect, useMemo, useRef, useState } from "react";
import { browser, canvas, type CanvasStep, hasApp } from "@/ipc";
import { useTabShape } from "@/state/browser";
import { logFailure } from "@/utils/log";
import { prefersReducedMotion } from "@/utils/motion";
import { useClosing } from "./closing";
import {
  canvasClip,
  type Column,
  columnsOf,
  drawnIn,
  isCut,
  layOut,
  leftOf,
  leftRoom,
  restFor,
  ROW,
  type Row,
  scrollOf,
  type Sight,
  sightAt,
  stepWidth,
  strayColumn,
  withinEnds
} from "./layout";
import { RESIZE, useResizing } from "./resizing";
import { useRowSlide } from "./slide";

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
  /** For the box the pages are in: what places them, and cuts them off. */
  style: MotionStyle;
  /** Each tab's column, in every row, so that a hidden page keeps its size. */
  columns: ReadonlyMap<number, Column>;
  /** The tabs drawn: those in sight, or about to be. */
  drawn: ReadonlySet<number>;
  /** Those of the row that shows that are in sight: any other's shadow and glow would show in the gap at the canvas's sides. */
  inSight: ReadonlySet<number>;
  /** The tabs that have closed and whose slots stay until their pages have left. */
  kept: number[];
  /** A closed tab's slot has its picture, or none came. */
  pictured: (tab: number) => void;
  /** A tab's page has drawn at the width its resize holds it at. */
  resized: (tab: number) => void;
  /** 1 while a page is cut off at the canvas's left side, or else 0. */
  cut: MotionValue<number>;
  /** Scrolls the row to `offset` at once, or to its end before it. */
  scrollTo: (offset: number) => void;
  /** Glides to a tab of the row that shows. */
  reveal: (tab: number) => void;
};

/** The canvas, showing the row of `active`, the tab laid out as the window's; null for none, as in a window with a sidebar. */
export function useCanvas(active: number | null): Canvas {
  const shape = useTabShape();
  const [scrolls] = useState(() => new Scrolls());
  // The columns in sight, not how far the row is scrolled, so that what draws
  // the canvas is drawn again only as a column comes or goes.
  const [sight, setSight] = useState<Sight>({ first: 0, last: 0 });
  const see = (row: Row, offset: number) => {
    const now = sightAt(row, offset);
    setSight((was) => (was.first === now.first && was.last === now.last ? was : now));
  };
  const closing = useClosing({ space: shape.space, rows: shape.rows, tab: active }, sight, (row) =>
    scrolls.of(row).get()
  );
  const { leaving } = closing;
  const { space, rows: tabRows, tab: shown } = closing.shown;
  const rows = useMemo(
    () => tabRows.map((row, at): ScrolledRow => ({ ...layOut(row, at), scroll: scrolls.of(row.id) })),
    [tabRows]
  );
  const row = (shown !== null && rows.find(({ tabs }) => tabs.includes(shown))) || null;
  const at = row && shown !== null ? row.tabs.indexOf(shown) : -1;
  const { resizing, waiting, begin } = useResizing(row);
  const columns = useMemo(
    () =>
      new Map([
        ...rows.flatMap((row) => columnsOf(row, leaving, resizing)),
        ...leaving.filter(({ row }) => row === null).map(strayColumn)
      ]),
    [rows, leaving, resizing]
  );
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
      see(row, row.scroll.get());
      // With the card of a page being resized, once that moves (`resized`).
      return waiting ? row.scroll.stop() : glide(row, at);
    }
    // Another row is scrolled to its tab before it slides in.
    scrolled.current = row.id;
    const rest = restFor(row, at, row.scroll.get());
    row.scroll.jump(rest);
    see(row, rest);
  }, [row?.id, row && String(row.widths), shown, at]);

  // Row Above and Row Below stop at the ends, and the tabs of a row go round.
  const step = useEffectEvent(({ step, by }: CanvasStep) => {
    if (!row || shown === null) return;
    if (step === "width") {
      const width = stepWidth(row.widths[at], by);
      if (width !== row.widths[at]) canvas.setWidth(shown, width).catch(logFailure);
      return;
    }
    let goes: number | undefined;
    if (step === "tab") goes = row.tabs.at((at + by) % row.tabs.length);
    else {
      const next = rows[row.at + by];
      const left = next && last.current.get(next.id);
      goes = left !== undefined && next.tabs.includes(left) ? left : next?.tabs[0];
    }
    if (goes !== undefined && goes !== shown) browser.activate(goes).catch(logFailure);
  });
  useEffect(() => (hasApp ? canvas.onStep(step) : undefined), []);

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
    ...leaving.map(({ tab }) => tab).filter((tab) => columns.has(tab))
  ];
  return {
    row,
    style: {
      [ROW]: place,
      ...Object.fromEntries(rows.map(({ at, scroll }) => [scrollOf(at), scroll])),
      ...Object.fromEntries([...resizing, ...leaving].map(({ tab, left }) => [leftOf(tab), left])),
      clipPath: clip
    } as MotionStyle,
    columns,
    drawn: new Set(drawn),
    inSight: new Set(row?.tabs.slice(sight.first, sight.last + 1)),
    kept: closing.kept,
    pictured: closing.pictured,
    resized: (tab) => {
      if (begin(tab) && row) glide(row, at, RESIZE);
    },
    cut,
    scrollTo: (to) => row?.scroll.jump(withinEnds(row, to)),
    reveal: (tab) => {
      const at = row ? row.tabs.indexOf(tab) : -1;
      if (row && at >= 0) glide(row, at);
    }
  };
}
