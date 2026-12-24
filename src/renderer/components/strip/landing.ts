// Where a tab dragged in the strip would land: in a pill, between its tabs, or
// between two pills, in a row of its own there. Worked out from boxes alone, so
// that it can be tested with no page. The app decides what the move does
// (src/main/tabs/rows.rs); what it would refuse or change nothing with has no
// landing here.

import type { DropMark } from "@/components/sidebar/drag/item-landing";
import type { TabMove } from "@/ipc";

/** Tabs that move as one, a split's two or one alone, and their box. */
export type UnitBox = {
  tabs: number[];
  top: number;
  bottom: number;
  /** A pin's, which no tab goes before. */
  pinned: boolean;
};

/** A row's pill, which has one at least. */
export type PillBox = { top: number; bottom: number; left: number; width: number; units: UnitBox[] };

export type StripLanding = {
  to: TabMove;
  mark: DropMark;
  /** The pill it joins, by its place, which lights up. */
  joins: number | null;
};

/** How far into a pill the room between it and the next reaches, as the gap alone is small to aim at. */
const EDGE = 7;

/** Half the gap between two pills. */
const HALF_GAP = 4;

export function landingAt(pills: readonly PillBox[], y: number, dragged: number): StripLanding | null {
  const below = pills.findIndex(({ top }) => y < top + EDGE);
  const next = below < 0 ? pills.length : below;
  const line = (top: number, { left, width }: PillBox): DropMark => ({ kind: "line", top, left, width, height: 0 });
  const above = pills[next - 1];
  if (!above || y > above.bottom - EDGE) return between(above, pills[next]);

  const { units } = above;
  const passed = units.findIndex(({ top, bottom }) => y < (top + bottom) / 2);
  const place = passed < 0 ? units.length : passed;
  const own = units.findIndex(({ tabs }) => tabs.includes(dragged));
  if (own >= 0 && (place === own || place === own + 1)) return null;
  const [before, after] = [units[place - 1], units[place]];
  if (after?.pinned) return null;
  const top = !before ? after.top - 1 : !after ? before.bottom + 1 : (before.bottom + after.top) / 2;
  return {
    to: { beside: (after ?? before).tabs[0], after: !after, alone: false },
    mark: line(top, above),
    joins: own < 0 ? next - 1 : null
  };

  function between(above: PillBox | undefined, below: PillBox | undefined): StripLanding | null {
    const isAlone = (pill?: PillBox) => pill?.units.length === 1 && pill.units[0].tabs.includes(dragged);
    if (isAlone(above) || isAlone(below) || below?.units[0].pinned) return null;
    const by = below ?? above;
    const other = by?.units.find(({ tabs }) => !tabs.includes(dragged));
    if (!by || !other) return null;
    const top = below ? below.top - HALF_GAP : by.bottom + HALF_GAP;
    return { to: { beside: other.tabs[0], after: !below, alone: true }, mark: line(top, by), joins: null };
  }
}
