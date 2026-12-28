// Where the pages of a canvas are: a row's tabs are side by side (stores/rows.ts),
// and the rows are one above another (canvas.ts, and tab-view.tsx, which draws
// them). All of it is in shares of the pages' room and one gap, so nothing here
// depends on the window's size: a column of 1/2 and the gap after it take half
// of that, and two fill the room exactly.

import type { CSSProperties } from "react";
import type { Placement } from "@/features/tab-view/placement";
import type { TabRow } from "@/stores/rows";

/** The gap between two columns and between two rows, in points, as the divider of a split is. */
export const GAP = 10;

/** The width of a column in a row of several, until the user resizes it. A tab alone in its row has all of the room. */
const SHARED_WIDTH = 1 / 2;

/** How much narrower or wider a step makes a page, which is also the narrowest one can be. */
export const WIDTH_STEP = 1 / 4;

/** A row, its place among the rows, and where each of its tabs' columns starts and how wide it is. */
export type Row = { id: string; at: number; tabs: number[]; starts: number[]; widths: number[] };

/**
 * Room a tab's column still takes and will not, as its page leaves (closing.ts) or
 * takes a new width (resizing.ts), or how far it has yet to go to its place
 * (moving.ts); below 0, room it will take and does not yet, or the other way.
 */
export type Slack = { tab: number; width: number };

/** A page on its way out (closing.ts). */
export type Exit = {
  tab: number;
  /** The row it leaves; null if that has gone with it, and it leaves from where it was on the canvas. */
  row: string | null;
  /** How many of the row's tabs that stay are before it. */
  before: number;
  /** Where it was: in its row, or with none, on the canvas. */
  start: number;
  width: number;
  /** Those after it in the row slide in as it goes. Otherwise it goes over them, as they are already where they will be. */
  closesUp: boolean;
  /** The side it is squeezed toward. */
  toward: "left" | "right" | "center";
};

/** A page on its way along its row (moving.ts): `by` is how far past its place it set off from, and the active one goes `over` those it passes. */
export type Move = { tab: number; by: number; over: boolean };

/** A page taking a new width (resizing.ts). */
export type Resize = {
  tab: number;
  /** How much wider its card was than it will be; below 0, narrower. */
  extra: number;
  /** The page's own width, until its card is there. */
  page: number;
};

/** A tab's place: its row's, its own along it, and whether others share the row. */
export type Column = {
  /** Null for a page that leaves with its row, which stays where it was on the canvas. */
  row: number | null;
  start: number;
  width: number;
  shared: boolean;
  /** That of the columns before it, and its own way to its place, by which it is moved. */
  slack: Slack[];
  /** Its page is taking a new width: this one. */
  resize?: Resize;
  /** It goes over those it passes, on its way along the row. */
  over?: boolean;
  /** Its page is held, in a card that is a little smaller (lift.ts). */
  held?: boolean;
  /** Its page leaves, squeezed toward this side. */
  leaves?: { tab: number; toward: Exit["toward"] };
};

export function layOut({ id, tabs, widths }: TabRow, at: number): Row {
  const laid = widths.map((width) => width ?? (tabs.length > 1 ? SHARED_WIDTH : 1));
  const starts = laid.map((_, index) => laid.slice(0, index).reduce((sum, width) => sum + width, 0));
  return { id, at, tabs, starts, widths: laid };
}

/** The columns of a row's tabs, and of those that leave it, by tab. That of `held` is wherever its page is dragged (lift.ts). */
export function columnsOf(
  row: Row,
  exits: readonly Exit[],
  resizes: readonly Resize[],
  moves: readonly Move[],
  held?: number
): [number, Column][] {
  const leaving = exits.filter((exit) => exit.row === row.id);
  const columns = row.tabs.map((tab, at): [number, Column] => [
    tab,
    tab === held
      ? {
          row: row.at,
          start: 0,
          width: row.widths[at],
          shared: row.tabs.length > 1,
          slack: [{ tab, width: 1 }],
          over: true,
          held: true
        }
      : {
          row: row.at,
          start: row.starts[at],
          width: row.widths[at],
          shared: row.tabs.length > 1,
          slack: [
            ...leaving.filter(({ closesUp, before }) => closesUp && before <= at),
            ...resizes
              .filter((resize) => row.tabs.slice(0, at).includes(resize.tab))
              .map(({ tab, extra }) => ({ tab, width: extra })),
            ...moves.filter((move) => move.tab === tab).map(({ by }) => ({ tab, width: by }))
          ],
          over: moves.some((move) => move.tab === tab && move.over),
          resize: resizes.find((resize) => resize.tab === tab)
        }
  ]);
  const closed = leaving.map((exit, index): [number, Column] => [
    exit.tab,
    {
      row: row.at,
      start: exit.closesUp ? (row.starts[exit.before] ?? lengthOf(row)) : exit.start,
      width: exit.width,
      shared: false,
      slack: exit.closesUp ? leaving.slice(0, index).filter(({ closesUp }) => closesUp) : [],
      leaves: exit
    }
  ]);
  return [...columns, ...closed];
}

/** The column of a page whose row has gone with it. */
export const strayColumn = (exit: Exit): [number, Column] => [
  exit.tab,
  { row: null, start: exit.start, width: exit.width, shared: false, slack: [], leaves: exit }
];

/** The step nearest `width` that a page may have, between one and all of the room. */
export const snapWidth = (width: number) =>
  Math.min(1, Math.max(WIDTH_STEP, Math.round(width / WIDTH_STEP) * WIDTH_STEP));

/** A page's width a step narrower (`by` -1) or wider (1), between a step and all of the room. */
export const stepWidth = (width: number, by: number) => snapWidth(snapWidth(width) + by * WIDTH_STEP);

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

/** How far a held page is picked up, from 0 to 1, by which its card is smaller. */
export const PICKED_UP = "--canvas-picked-up";

/** How much smaller that makes it on each side, in points. */
const PICKED_UP_INSET = 4;

const share = (of: string | number) => `(100% + ${GAP}px) * ${of}`;
const pickedUp = (sides: number) => `${sides * PICKED_UP_INSET}px * var(${PICKED_UP}, 0)`;
const whole = (length: string, to: "nearest" | "down") => `round(${to}, calc(${length}), 1px)`;

/** How far what stands round a page at the canvas's left side, its glow, shows past it: as far as the strip's pills. */
const LEFT_ROOM = 8;

// How much of the column at the canvas's left side, with the gap after it, is past
// that side in a row scrolled to `offset`, and how much is left of it.
function acrossLeft({ starts, widths }: Row, offset: number) {
  const at = Math.max(
    0,
    starts.findIndex((start, at) => start + widths[at] > offset)
  );
  return { past: offset - starts[at], left: starts[at] + widths[at] - offset };
}

/**
 * How far past its left side the canvas shows with a row scrolled to `offset`.
 * That side is where pages rest and where they are cut off, so there is no room
 * past it while one is across it. The room opens as the page before goes on past
 * the gap between them, or, scrolled back, over the last 2 points.
 */
export function leftRoom(row: Row, offset: number) {
  const { past, left } = acrossLeft(row, offset);
  return `clamp(0px, max(${LEFT_ROOM}px - 4 * ${share(past)}, ${GAP}px - ${share(left)}), ${LEFT_ROOM}px)`;
}

/** Whether a page is cut off at the canvas's left side; within a few points, which is about a hundredth of it, none is. */
export function isCut(row: Row, offset: number) {
  const { past, left } = acrossLeft(row, offset);
  return past > 0.002 && left > 0.01;
}

/**
 * What of the canvas shows, as a clip of the box its pages are in. The canvas is
 * all of the window but the strip and the top bar: the gaps at the right of the
 * pages and under them are in it, so pages go out of sight at its own edges, not
 * short of them. At its left, the gap is the strip's, and `left` is how far into it
 * each row that shows lets the canvas show (`leftRoom`).
 *
 * At rest, what stands above the pages shows over the top bar: their shadows,
 * the active one's glow and the loading bar. While the canvas slides between
 * rows (`sliding`), that closes by as much as the rows move, and a page passing
 * is cut off at the bar.
 */
export function canvasClip(sliding: boolean, left: readonly string[]) {
  const at = `var(${ROW}, 0)`;
  const off = `${at} - round(nearest, ${at}, 1)`;
  const moved = share(`max(${off}, -1 * (${off}))`);
  const top = sliding ? `min(-1 * var(--page-inset-top, 0px), ${moved} - ${GAP}px)` : "-64px";
  const inset = "var(--page-inset, 0px)";
  return `inset(${top} calc(-1 * ${inset}) calc(-1 * ${inset}) calc(-1 * min(${left.join(", ")})))`;
}

/**
 * A column's box. Its size is worked out apart from its place, both in whole
 * points, so a page keeps its size to the pixel as the canvas moves, and is
 * never laid out again; the width is rounded down, so the last never reaches
 * past the room. It is placed by `left` and `top`, not a transform, as a tab's
 * page follows its element's box. A page that leaves has none in its box any
 * more, and is squeezed by a transform, fading only as it is nearly gone.
 */
export function columnStyle({ row, start, width, slack, resize, over, held, leaves }: Column): CSSProperties {
  const room = slack.map(({ tab, width }) => ` + ${width} * var(${leftOf(tab)}, 0)`).join("");
  const own = resize ? `(${width} + ${resize.extra} * var(${leftOf(resize.tab)}, 0))` : width;
  const scrolled = row === null ? "" : ` - var(${scrollOf(row)}, 0)`;
  const inset = held ? ` + ${pickedUp(1)}` : "";
  const smaller = held ? ` - ${pickedUp(2)}` : "";
  const box: CSSProperties = {
    top: row === null ? 0 : whole(`${share(`(${row} - var(${ROW}, 0))`)}${inset}`, "nearest"),
    height: held ? whole(`100%${smaller}`, "nearest") : "100%",
    left: whole(`${share(`(${start}${room}${scrolled})`)}${inset}`, "nearest"),
    width: whole(`${share(own)} - ${GAP}px${smaller}`, "down")
  };
  if (!leaves) return over ? { ...box, zIndex: 1 } : box;
  const left = `var(${leftOf(leaves.tab)}, 0)`;
  return {
    ...box,
    transform: `scaleX(${left})`,
    transformOrigin: leaves.toward,
    opacity: `calc(${left} * 5)`,
    zIndex: 1,
    pointerEvents: "none"
  };
}

// The width of a page whose card has another for now: its own, in the room of the
// box the pages are in, a size container.
const pageWidth = (width: number) => whole(`(100cqw + ${GAP}px) * ${width} - ${GAP}px`, "down");

// A held page keeps its size, and its place across, as its card closes in on it:
// it can be moved and cut off as it is, but is laid out again at any new size.
// Wren Runtime says nothing of a scale, so none is relied on.
const heldPage = (width: number): CSSProperties => ({
  width: pageWidth(width),
  height: "calc(100cqh - var(--spacing-page-bar))",
  left: `calc(-1 * ${pickedUp(1)})`
});

const HELD = {};

/** Where a column's page goes, and how it looks there. */
export const placeOf = (column: Column): Placement => ({
  style: columnStyle(column),
  beside: true,
  closable: column.shared,
  activates: true,
  held: column.held
    ? { page: heldPage(column.width), by: HELD }
    : column.resize && { page: { width: pageWidth(column.resize.page) }, by: column.resize }
});
