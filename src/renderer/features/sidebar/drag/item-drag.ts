// Dragging an item of the sidebar: a normal tab, a pinned tab or a favourite,
// a split of any of them, a group or a folder. This is the platform's own
// drag, so it can be carried along the sidebar, to another space's button
// (space-drop.ts) or out of the window. Each item's element is marked as its
// own (`data-item`), with the row it draws its first child; where a drag
// lands is found from the marks (item-landing.ts), and what takes the drop
// asks the app to move the item (item-drop.ts). What it carries is in
// drag-data.ts.
//
// A row that is one of several marked (sidebar/marking.ts) is dragged with the
// others: the drag carries them all, in the sidebar's order, and its image
// is the row held, with how many they are.

import type { CSSProperties, DragEvent, PointerEvent } from "react";
import { type Item, itemKey } from "@/features/sidebar/items";
import { useMarking } from "@/features/sidebar/marking";
import { useDrawnSpace } from "@/features/space/space-provider";
import { useReadTabs } from "@/stores/browser";
import { useSpaceList } from "@/stores/window-space";
import { holdForDrag, holdThroughDrag } from "@/utils/drag-hold";
import { type Carried, carry, dragProfile, type TabFace, writeDrag } from "./drag-data";
import { ITEM_MARK, kindOf, MARKS_MARK, refOf, rowOf, typeOf } from "./item";

/**
 * The profile the sidebar drawn around what calls it is of, as a drag
 * names it: its space's, or the window's, and whether it is that profile's
 * off-the-record side. Null for a space being made.
 */
export function useDrawnProfile(): string | null {
  const space = useDrawnSpace();
  const { spaces, profile } = useSpaceList();
  if (profile) return dragProfile(profile.id, profile.offTheRecord);
  const entry = spaces.find(({ id }) => id === space.id);
  return entry ? dragProfile(entry.profile, false) : null;
}

// Shows how many rows a drag carries, at the end of the row held, for the
// drag's image alone: Chromium draws the image from the row once the drag
// has begun, and the count goes with the next frame.
function showCount(row: Element, count: number) {
  const badge = document.createElement("span");
  badge.textContent = String(count);
  badge.className =
    "ml-auto grid h-5 min-w-5 shrink-0 place-items-center rounded-full bg-accent px-1.5 text-caption font-semibold text-white";
  row.append(badge);
  requestAnimationFrame(() => badge.remove());
}

/**
 * Gives what lets an item be dragged, in the sidebar of the space drawn
 * around what calls it: the props that mark an element as the item's
 * (`data-item`) and let it be picked up. Not a `holdout`'s, a row drawn out of
 * its folded section or folder (sidebar/rows/folding.tsx), which is not where
 * the item is, though it is dragged as it; nor while it is `renaming`, which a
 * drag would take.
 */
export function useItemDrag() {
  const space = useDrawnSpace().id;
  const profile = useDrawnProfile();
  const readTabs = useReadTabs();
  const marking = useMarking();
  // The tokens of `items`, as the app said them last: a normal tab's, its
  // split's by its first tab, or a group's. Null unless each has one: a drag
  // goes to another window whole, or not at all.
  const tokensOf = (items: Item[]) => {
    const { tabs, groups } = readTabs();
    const tokens = items.map((item) => {
      if (item.kind === "group") return groups.find(({ id }) => id === item.group.id)?.carry;
      if (item.kind === "tab" && item.type === "normal") return tabs.find(({ id }) => id === item.sides[0]?.tab)?.carry;
      return null;
    });
    return tokens.every((token) => !!token) ? (tokens as string[]) : null;
  };
  // A lone tab's title and icon, as its row draws them: its Chromium tab's,
  // or else its kept page's.
  const faceOf = (item: Item): TabFace | null => {
    if (item.kind !== "tab" || item.sides.length !== 1) return null;
    const [{ tab: id, page }] = item.sides;
    const tab = id === null ? undefined : readTabs().tabs.find((each) => each.id === id);
    return {
      title: item.name || tab?.title || page?.title || "",
      url: tab?.url ?? page?.url ?? "",
      favicon: tab?.favicon ?? page?.favicon ?? null
    };
  };
  return (item: Item, { renaming = false, holdout = false } = {}) => {
    const kind = kindOf(item);
    const type = typeOf(item);
    const key = itemKey(item);
    return {
      draggable: !renaming || undefined,
      [ITEM_MARK]: holdout ? undefined : key,
      [MARKS_MARK]: !holdout && item.kind === "tab" && type !== "favorite" ? "" : undefined,
      // Chromium draws the drag's image from the nearest stacking context,
      // over the box of the dragged element and all within it, however
      // clipped (as a selected favourite's glow is): as its own, it shows
      // nothing but itself, not what is above or below it.
      style: (type === "normal" ? undefined : { isolation: "isolate" }) as CSSProperties | undefined,
      onPointerDown: (event: PointerEvent<HTMLElement>) => {
        if (event.button === 0) holdForDrag();
      },
      onDragStart: (event: DragEvent<HTMLElement>) => {
        // A tab of a group is picked up by its own element, inside the group's.
        const element = event.currentTarget;
        if ((event.target as Element).closest("[draggable=true]") !== element) return;
        // A drag now, which outlasts the window losing focus.
        holdThroughDrag();
        const row = rowOf(element, kind);
        const box = row.getBoundingClientRect();
        // The rows marked with it, if it is one of several, go with it.
        const together = marking.with(item);
        const moving = together.length ? together : [item];
        // Only tabs and groups of the list go to another window.
        const tokens = profile !== null ? tokensOf(moving) : null;
        const mine: Carried = {
          items: moving.map(refOf),
          kind: together.length ? "tabs" : kind,
          type,
          tokens: tokens ?? [],
          key,
          keys: moving.map(itemKey),
          space,
          grab: event.clientX - box.left,
          element,
          holdout,
          face: together.length ? null : faceOf(item)
        };
        const data = event.dataTransfer;
        data.effectAllowed = "move";
        writeDrag(data, mine, tokens && profile);
        // A row of the list as it is, held where the pointer took it: a
        // group by its heading, without its tabs; and one of several marked
        // rows with how many they are.
        if (together.length) showCount(row, together.length);
        if (type === "normal") data.setDragImage(row, event.clientX - box.left, event.clientY - box.top);
        carry(mine);
      }
    };
  };
}
