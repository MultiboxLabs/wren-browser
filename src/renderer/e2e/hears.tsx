// Tells a run what the page has of each space it uses (`hear`), for the
// end-to-end suite (runner.tsx) and the website's screenshots (shots/run.tsx).

import { useLayoutEffect, useEffect, useState } from "react";
import { type Pins, pins } from "@/ipc";
import { BrowserOfSpace, useBrowser } from "@/stores/browser";
import { type Item, useItems } from "@/features/sidebar/items";
import { onSpaceAdded } from "./drag-steps";
import { hear } from "./dragging";

/** Hears every space the run adds (`addSpace`). Inside the BrowserProvider, and drawn before the run adds one. */
export function HearsSpaces() {
  const [used, setUsed] = useState<number[]>([]);
  useLayoutEffect(() => onSpaceAdded(setUsed), []);
  return used.map((space) => (
    <BrowserOfSpace key={space} space={space}>
      <Hears space={space} />
    </BrowserOfSpace>
  ));
}

const NO_PINS: Pins = { favorites: [], pinned: [] };

/**
 * Tells the run what the page has of a space's tabs, and which pins its
 * sidebar draws open, each time it draws them. The run is outside the
 * sidebar's PinsProvider, so it reads the space's pins itself.
 */
function Hears({ space }: { space: number }) {
  const { tabs, active, groups, splits, links, peeks } = useBrowser();
  const kept = useSpacePins(space);
  const items = useItems(kept.favorites, kept.pinned);
  const open = [...items.favorites, ...items.pinned].flatMap(openPins);
  useLayoutEffect(() => hear(space, { tabs, active, groups, splits, links, peeks, open }));
  return null;
}

/** A space's favourites and pins, read again as any change. */
function useSpacePins(space: number) {
  const [kept, setKept] = useState<Pins>(NO_PINS);
  useEffect(() => {
    let live = true;
    const read = () =>
      void pins.list(space).then(
        (read) => live && setKept(read),
        () => {}
      );
    read();
    const stop = pins.onChanged(read);
    return () => {
      live = false;
      stop();
    };
  }, [space]);
  return kept;
}

/** The pins of an item, and of what is in it, that are drawn open: with a Chromium tab on a side. */
const openPins = (item: Item): number[] =>
  item.kind === "folder"
    ? item.items.flatMap(openPins)
    : item.kind === "tab" && item.pin !== null && item.sides.some((side) => side.tab !== null)
      ? [item.pin]
      : [];
