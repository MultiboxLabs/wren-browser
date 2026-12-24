// Where a tab dragged in the strip would land: in a pill, between its tabs, or
// between two pills, in a row of its own there. Worked out from boxes alone, so
// that it can be tested with no page (canvas/places.ts).

import type { DropMark } from "@/components/sidebar/drag/item-landing";
import { isAlone, placeAlone, placeIn, type Unit } from "@/components/canvas/places";
import type { TabMove } from "@/ipc";

/** A row's pill, which has one at least. */
export type PillBox = { top: number; bottom: number; left: number; width: number; units: Unit[] };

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
  const above = pills[next - 1];
  if (!above || y > above.bottom - EDGE) return between(above, pills[next], dragged);

  const place = placeIn(above.units, y, dragged);
  if (!place) return null;
  const { to, before, after } = place;
  const top = !before ? after!.start - 1 : !after ? before.end + 1 : (before.end + after.start) / 2;
  const joins = above.units.some(({ tabs }) => tabs.includes(dragged)) ? null : next - 1;
  return { to, mark: line(top, above), joins };
}

const line = (top: number, { left, width }: PillBox): DropMark => ({ kind: "line", top, left, width, height: 0 });

// In a row of its own between two pills, or past the first or the last.
function between(above: PillBox | undefined, below: PillBox | undefined, dragged: number): StripLanding | null {
  const by = below ?? above;
  if (!by || [above, below].some((pill) => pill && isAlone(pill.units, dragged))) return null;
  const to = placeAlone(by.units, !below, dragged);
  return to && { to, mark: line(below ? below.top - HALF_GAP : by.bottom + HALF_GAP, by), joins: null };
}
