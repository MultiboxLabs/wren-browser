// The spaces a run uses, the window's first, and what the page has heard of
// each (hears.tsx). The app is not asked for their tabs: its answer to
// `tabs.onList` is what it takes the page to have (src/main/ipc/tabs.rs), so
// it would not send the page a change the run had asked about first.

import { appWindow, type BrowserTab, type Peek, type PinLink, type TabGroup, type TabSplit } from "@/ipc";
import { until } from "./wait";

/** The spaces of the run, the window's first: `picture` shows each. */
export const spaces: number[] = [];

/**
 * A space's tabs, as the page has them (`useBrowser`, stores/browser.tsx),
 * and the pins its sidebar draws open (`useItems`, features/sidebar/items.ts).
 */
export type Heard = {
  tabs: BrowserTab[];
  active: number | null;
  groups: TabGroup[];
  splits: TabSplit[];
  links: PinLink[];
  peeks: Peek[];
  open: number[];
};

const heard = new Map<number, Heard>();

/** The page has drawn a space's tabs as these: the run tells it of each of its spaces'. */
export const hear = (space: number, tabs: Heard) => void heard.set(space, tabs);

/** What the page last heard of a space's tabs, or undefined if not tracked yet. */
export const heardOf = (space: number) => heard.get(space);

/** Whether the page has said what it has of a space's tabs. */
export const hasHeard = (space: number) => heard.has(space);

/** What the page has of every space it has heard of, by its ID, as it is now. */
export const heardSpaces = (): ReadonlyMap<number, Heard> => new Map(heard);

// What hears of a space added, and then of its tabs (hears.tsx).
let spaceAdded = (_spaces: number[]) => {};

/** Has `listener` hear the run's spaces each time they change. */
export const onSpacesChanged = (listener: (spaces: number[]) => void) => void (spaceAdded = listener);

/** Adds a space to the run's. */
export function addSpace(space: number) {
  if (!spaces.includes(space)) spaces.push(space);
  spaceAdded([...spaces]);
}

/** Leaves the run with its first space alone, the others deleted. */
export function onlySpace(primary: number) {
  spaces.length = 0;
  spaces.push(primary);
  for (const id of [...heard.keys()]) if (id !== primary) heard.delete(id);
  spaceAdded([...spaces]);
}

/** Has the window show `space`, and waits until it does. */
export async function shownOn(space: number) {
  await appWindow.showSpace(space);
  await until(
    async () => {
      const shown = await appWindow.space();
      return shown?.kind === "space" && shown.id === space;
    },
    () => `The window did not show space ${space}.`
  );
}
