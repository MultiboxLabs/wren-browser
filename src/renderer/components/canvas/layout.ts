// Where the pages of a canvas are: a row's tabs are side by side (state/rows.ts),
// and the rows are one above another (canvas.ts, and tab-view.tsx, which draws
// them). All of it is in shares of the pages' room and one gap, so nothing here
// depends on the window's size: a column of 1/2 and the gap after it take half
// of that, and two fill the room exactly.

import type { CSSProperties } from "react";
import type { TabRow } from "@/state/rows";
import type { Resize } from "./resizing";

/** The gap between two columns and between two rows, in points, as the divider of a split is. */
const GAP = 10;

/** The width of a column in a row of several, until the user resizes it. A tab alone in its row has all of the room. */
const SHARED_WIDTH = 1 / 2;

/** How much narrower or wider a step makes a page, which is also the narrowest one can be. */
const WIDTH_STEP = 1 / 4;

/** A row, its place among the rows, and where each of its tabs' columns starts and how wide it is. */
export type Row = { id: string; at: number; tabs: number[]; starts: number[]; widths: number[] };

/**
 * Room a tab's column still takes and will not, as its page takes a new width
 * (resizing.ts); below 0, room it will take and does not yet.
 */
export type Slack = { tab: number; width: number };

/** A tab's place: its row's, its own along it, and whether another column is on each side of it. */
export type Column = {
  row: number;
  start: number;
  width: number;
  before: boolean;
  after: boolean;
  /** That of the columns before it, by which it is moved. */
  slack: Slack[];
  /** Its page is taking a new width: this one. */
  resize?: Resize;
};

export function layOut({ id, tabs, widths }: TabRow, at: number): Row {
  const laid = widths.map((width) => width ?? (tabs.length > 1 ? SHARED_WIDTH : 1));
  const starts = laid.map((_, index) => laid.slice(0, index).reduce((sum, width) => sum + width, 0));
  return { id, at, tabs, starts, widths: laid };
}

/** The columns of a row's tabs, by tab. */
export function columnsOf(row: Row, resizes: readonly Resize[]): [number, Column][] {
  return row.tabs.map((tab, at): [number, Column] => [
    tab,
    {
      row: row.at,
      start: row.starts[at],
      width: row.widths[at],
      before: at > 0,
      after: at < row.tabs.length - 1,
      slack: resizes
        .filter((resize) => row.tabs.slice(0, at).includes(resize.tab))
        .map(({ tab, extra }) => ({ tab, width: extra })),
      resize: resizes.find((resize) => resize.tab === tab)
    }
  ]);
}

/** A page's width a step narrower (`by` -1) or wider (1), between a step and all of the room. */
export const stepWidth = (width: number, by: number) =>
  Math.min(1, Math.max(WIDTH_STEP, (Math.round(width / WIDTH_STEP) + by) * WIDTH_STEP));

/** How long a row is: 1 is as long as the pages' room. */
export const lengthOf = ({ widths }: Row) => widths.reduce((sum, width) => sum + width, 0);

/** `offset`, or the nearest to it that leaves no room past the row's ends. */
export const withinEnds = (row: Row, offset: number) => Math.max(0, Math.min(offset, lengthOf(row) - 1));

/** Where a row scrolled to `from` rests to show the whole of its column `at`: as little away as shows it. */
export function restFor(row: Row, at: number, from: number) {
  const [start, width] = [row.starts[at], row.widths[at]];
  return withinEnds(row, Math.min(Math.max(from, start + width - 1), start));
}

/** The columns in sight, from the first to the last, by their places in their row. */
export type Sight = { first: number; last: number };

/** The columns any of which is in sight in a row scrolled to `offset`; within a thousandth, one is not. */
export function sightAt({ starts, widths }: Row, offset: number): Sight {
  const first = starts.findIndex((start, at) => start + widths[at] > offset + 0.001);
  return { first: Math.max(0, first), last: starts.findLastIndex((start) => start < offset + 1 - 0.001) };
}

/** The tabs drawn: those in sight, and one more on each side, so that a page is drawn before it scrolls into sight. */
export const drawnIn = ({ tabs }: Row, { first, last }: Sight) => tabs.slice(Math.max(0, first - 1), last + 2);

// The CSS variables the pages are placed by, set on the box they are in, so that
// they move with no page drawn again.

/** Which row the canvas is at: between two whole numbers as it slides from one to another. */
export const ROW = "--canvas-row";

/** How far the row at `at` is scrolled. Each has its own, as two show while the canvas slides. */
export const scrollOf = (at: number) => `--canvas-scroll-${at}`;

/** How much of a tab's slack is left, from 1 to 0. */
export const leftOf = (tab: number) => `--canvas-left-${tab}`;

const share = (of: string | number) => `(100% + ${GAP}px) * ${of}`;
const whole = (length: string, to: "nearest" | "down") => `round(${to}, calc(${length}), 1px)`;

/**
 * What of the canvas shows, as a clip of the box its pages are in. The canvas is
 * all of the window but the strip and the top bar: the gap round the pages is in
 * it, so pages go out of sight at its own edges, not short of them.
 *
 * At rest, what stands above the pages shows over the top bar: their shadows,
 * the active one's glow and the loading bar. While the canvas slides between
 * rows (`sliding`), that closes by as much as the rows move, and a page passing
 * is cut off at the bar.
 */
export function canvasClip(sliding: boolean) {
  const at = `var(${ROW}, 0)`;
  const off = `${at} - round(nearest, ${at}, 1)`;
  const moved = share(`max(${off}, -1 * (${off}))`);
  const top = sliding ? `min(-1 * var(--page-inset-top, 0px), ${moved} - ${GAP}px)` : "-64px";
  return `inset(${top} calc(-1 * var(--page-inset, 0px)) calc(-1 * var(--page-inset, 0px)))`;
}

/**
 * A column's box. Its size is worked out apart from its place, both in whole
 * points, so a page keeps its size to the pixel as the canvas moves, and is
 * never laid out again; the width is rounded down, so the last never reaches
 * past the room. It is placed by `left` and `top`, not a transform, as a tab's
 * page follows its element's box.
 */
export function columnStyle({ row, start, width, slack, resize }: Column): CSSProperties {
  const room = slack.map(({ tab, width }) => ` + ${width} * var(${leftOf(tab)}, 0)`).join("");
  const own = resize ? `(${width} + ${resize.extra} * var(${leftOf(resize.tab)}, 0))` : width;
  return {
    top: whole(share(`(${row} - var(${ROW}, 0))`), "nearest"),
    height: "100%",
    left: whole(share(`(${start}${room} - var(${scrollOf(row)}, 0))`), "nearest"),
    width: whole(`${share(own)} - ${GAP}px`, "down")
  };
}

/** The size of a page as its card takes a new width: its own, in the room of the box the pages are in, a size container. */
export const heldPage = ({ page }: Resize): CSSProperties => ({
  width: whole(`(100cqw + ${GAP}px) * ${page} - ${GAP}px`, "down")
});
