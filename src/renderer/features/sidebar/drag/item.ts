// An item of the sidebar (sidebar/items.ts) as a drag and a drop have it: the
// kind it moves as, how the app finds it, and the marks on the page by which
// its element, and what takes it, are found.

import type { Item, ItemType } from "@/features/sidebar/items";
import type { ItemRef } from "@/ipc";

/**
 * The kinds of item that move as one: a tab alone, a split's two, a group
 * with its tabs, or a folder with all in it; and "tabs", several rows
 * marked together, of the list or of the pins.
 */
export type ItemKind = "tab" | "split" | "tabs" | "group" | "folder";

/** The kind an item moves as. */
export const kindOf = (item: Item): ItemKind =>
  item.kind === "tab" ? (item.sides.length > 1 ? "split" : "tab") : item.kind;

/** The item as the app finds it (`ItemRef`): a normal tab or split by one of its tabs, and a group by its ID. */
export function refOf(item: Item): ItemRef {
  if (item.kind === "group") return { group: item.group.id };
  if (item.kind === "folder") return { pin: item.pin };
  return item.pin !== null ? { pin: item.pin } : { tab: item.sides[0].tab ?? -1 };
}

/** What keeps it: a group is the list's, and a folder the pins'. */
export const typeOf = (item: Item): ItemType =>
  item.kind === "tab" ? item.type : item.kind === "folder" ? "pinned" : "normal";

/** The space a drop on the sidebar of space `id` names to the app: none for a space made up for a profile. */
export const dropSpace = (id: number) => (id > 0 ? id : null);

/** The attribute that marks an element as an item's, by the item's key. */
export const ITEM_MARK = "data-item";

/** The attribute of an item's element whose row can be marked: a press on it decides the marks itself (sidebar/item-actions.tsx). */
export const MARKS_MARK = "data-item-marks";

// The row an item's element draws: its first child, or, for a group, whose
// element holds its tabs too, its heading.
export const rowOf = (element: Element, kind: ItemKind) => {
  const first = element.firstElementChild ?? element;
  return kind === "group" ? (first.firstElementChild ?? first) : first;
};

/** The box of the row the element of an item of `kind` draws. */
export const rowBox = (element: Element, kind: ItemKind) => rowOf(element, kind).getBoundingClientRect();

/** The attribute that marks the element holding all that is drawn of a folder or a group, by its key. */
export const BODY_MARK = "data-item-body";

/** The attribute of what takes drops; "scroll" on one that scrolls, whose first child holds what it draws. */
export const ZONE_MARK = "data-item-drop";

/** The attribute that marks the element holding the rows of the Browser's tabs. */
export const TAB_ROWS_MARK = "data-tab-rows";

// What takes drops, by name, for the runs that drive the sidebar to find
// (e2e/dragging.ts, perf/run.tsx): the box that scrolls the list, the space's
// heading over it, and the favourites, or the box drawn while there are none.
export const TAB_LIST_MARK = "data-tab-list";
export const HEADING_MARK = "data-space-heading";
export const FAVORITES_MARK = "data-favorites";
