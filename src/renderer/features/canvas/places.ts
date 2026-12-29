// A row's tabs by where each is along it, in the strip's pill (strip/landing.ts) or
// the canvas's row of pages (lift.ts), and the places one that is carried has among
// them. A place the app would refuse, or that would change nothing, is none.

import type { TabMove, TabSplit } from "@/ipc";

/** Tabs that move as one, a split's two or one alone, and where they are along their row. */
export type Unit = {
  tabs: number[];
  start: number;
  end: number;
  /** A pin's, which no tab goes before (src/main/features/tabs/rows.rs). */
  pinned: boolean;
};

/** A row's units, from where each of its tabs is. */
export function unitsOf(
  tabs: readonly { tab: number; start: number; end: number }[],
  splits: readonly TabSplit[],
  isPinned: (tab: number) => boolean
): Unit[] {
  const units: Unit[] = [];
  for (const { tab, start, end } of tabs) {
    const last = units.at(-1);
    if (last && splits.some(({ first, second }) => last.tabs[0] === first && tab === second)) {
      last.tabs.push(tab);
      last.end = end;
    } else units.push({ tabs: [tab], start, end, pinned: isPinned(tab) });
  }
  return units;
}

/** Whether `tab` is all there is of `units`. */
export const isAlone = (units: readonly Unit[], tab: number) => units.length === 1 && units[0].tabs.includes(tab);

/** Where `tab` goes in the row of `units`, let go of `at` along it, and the units it goes between. */
export function placeIn(
  units: readonly Unit[],
  at: number,
  tab: number
): { to: TabMove; before?: Unit; after?: Unit } | null {
  const passed = units.findIndex(({ start, end }) => at < (start + end) / 2);
  const place = passed < 0 ? units.length : passed;
  const own = units.findIndex(({ tabs }) => tabs.includes(tab));
  if (own >= 0 && (place === own || place === own + 1)) return null;
  const [before, after] = [units[place - 1], units[place]];
  const by = after ?? before;
  if (!by || after?.pinned) return null;
  return { to: { beside: by.tabs[0], after: !after, alone: false }, before, after };
}

/** `tab` in a row of its own above that of `units`, or `below` it. */
export function placeAlone(units: readonly Unit[], below: boolean, tab: number): TabMove | null {
  const other = units.find(({ tabs }) => !tabs.includes(tab));
  if (!other || (!below && units[0].pinned)) return null;
  return { beside: other.tabs[0], after: below, alone: true };
}

/**
 * The order of a row's tabs with `tab`'s page held so that it starts at `left`: past
 * each other it has gone over half of. A split's two go together, and nothing goes
 * before a pin's.
 */
export function orderAt(units: readonly Unit[], tab: number, left: number): number[] {
  const own = units.find(({ tabs }) => tabs.includes(tab));
  const others = units.filter((unit) => unit !== own);
  if (!own) return others.flatMap(({ tabs }) => tabs);
  let [start, place] = [0, 0];
  // As they are with it away: put after one, it starts by as much further on.
  for (const { start: from, end, pinned } of others) {
    if (!pinned && left <= start + (end - from) / 2) break;
    start += end - from;
    place++;
  }
  return [...others.slice(0, place), own, ...others.slice(place)].flatMap(({ tabs }) => tabs);
}

/** The move that takes the row of `units` to `order`, in which `tab` has another place; null if it has the same. */
export function moveIn(units: readonly Unit[], order: readonly number[], tab: number): TabMove | null {
  if (String(order) === String(units.flatMap(({ tabs }) => tabs))) return null;
  const own = units.find(({ tabs }) => tabs.includes(tab))?.tabs ?? [tab];
  const at = order.indexOf(own[0]);
  return at > 0
    ? { beside: order[at - 1], after: true, alone: false }
    : { beside: order[own.length], after: false, alone: false };
}
