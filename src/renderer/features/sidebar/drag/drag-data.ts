// What a drag of the sidebar's items carries, as its data says it and as this
// window's page keeps it.
//
// What a drag's data says is open to whatever it is dropped on, and a drag a
// website starts may say anything. So a drop on the window's own sidebar
// moves what this page picked up (`Carried`), and one on another window's
// moves only what the drag's tokens name (`BrowserTab.carry`), which no
// website can know: tabs and groups of the list. Those of another profile
// are made again there, but never to or from an off-the-record side. Pins
// and favourites stay in their window. The app renews the tokens once the
// drag ends, wherever it was dropped.

import { useSyncExternalStore } from "react";
import type { ItemType } from "@/features/sidebar/items";
import { hasApp, type ItemRef, items as itemCalls, type MovingRef } from "@/ipc";
import { whenDragEnds } from "@/utils/drag-hold";
import { logFailure } from "@/utils/log";
import { carriesAddress } from "./dropped-address";
import type { ItemKind } from "./item";

/** What a lone tab shows of itself as it is dragged, as its row does. */
export type TabFace = { title: string; url: string; favicon: string | null };

/** What this window's page is dragging. */
export type Carried = {
  /** The item, or for "tabs" each marked row, in the list's order. */
  items: ItemRef[];
  kind: ItemKind;
  type: ItemType;
  /** The tokens of the tabs and groups of the list it carries, which its drag's data says. */
  tokens: string[];
  /** The key (`itemKey`) of the item held, by which its element is marked, unless it is a holdout. */
  key: string;
  /** The keys of all it carries: the item held alone, or each marked row. */
  keys: string[];
  /** The space whose sidebar it is dragged from. */
  space: number;
  /** How far into its row the pointer took it. */
  grab: number;
  /** Its element, as it was picked up. */
  element: HTMLElement;
  /** Its element is a holdout, a row drawn out of its folded section or folder (sidebar/rows/folding.tsx), not where it is. */
  holdout: boolean;
  /** A lone tab's face, as it was picked up, for what draws it away from its row (split-drop.tsx); null for anything else. */
  face: TabFace | null;
};

/**
 * What is dragged over the sidebar, as far as a drag says before it is
 * dropped: an item's kind and type, or an address from outside, like a
 * link, and the item itself if this window's page is dragging it.
 */
export type Dragged = { kind: ItemKind | "address"; type: ItemType | null; mine: Carried | null };

/** What a drag of an item carries: `{ tokens }`, the tokens of the tabs and groups of the list it carries (`Carried.tokens`), as JSON. */
const ITEM_TYPE = "application/x-wren-item";

// Carried as well, with nothing: what a drag shows of the item before it is
// dropped, as it is over what may take it; and for tabs and groups of the
// list, which may go to another window, the profile they are of
// (`dragProfile`). A drag says its types in lower case, so the profile
// is said in hexadecimal.
const kindType = (kind: ItemKind) => `${ITEM_TYPE}-kind-${kind}`;
const typeType = (type: ItemType) => `${ITEM_TYPE}-type-${type}`;
const profileType = (profile: string) => `${ITEM_TYPE}-profile-${hex(profile)}`;

// How a drag's profile starts: one kept on disk, or the off-the-record side
// of one.
const KEPT = "p:";
const OFF_THE_RECORD = "o:";

/** A profile as a drag names it, or its off-the-record side. */
export const dragProfile = (id: string, offTheRecord: boolean) => `${offTheRecord ? OFF_THE_RECORD : KEPT}${id}`;

const hex = (text: string) =>
  Array.from(new TextEncoder().encode(text), (byte) => byte.toString(16).padStart(2, "0")).join("");

const KINDS: ItemKind[] = ["tab", "split", "tabs", "group", "folder"];
const TYPES: ItemType[] = ["normal", "pinned", "favorite"];

// The item this window's page is dragging, until the drag ends: a drag says
// only what it carries once it is dropped, and where it would land depends
// on it. What reads it with `useCarried` hears as it changes.
let carried: Carried | null = null;
const carriedListeners = new Set<() => void>();

function setCarried(next: Carried | null) {
  carried = next;
  for (const listener of carriedListeners) listener();
}

// Keeps `mine` as what is carried until its drag ends (utils/drag-hold.ts),
// then has the app renew its tokens.
export function carry(mine: Carried) {
  setCarried(mine);
  whenDragEnds(() => {
    if (carried === mine) setCarried(null);
    if (hasApp && mine.tokens.length) itemCalls.dragEnded(mine.tokens).catch(logFailure);
  });
}

function subscribeCarried(listener: () => void) {
  carriedListeners.add(listener);
  return () => void carriedListeners.delete(listener);
}

/** What this window's page is dragging now, drawn again as a drag starts and ends. */
export function useCarried() {
  return useSyncExternalStore(subscribeCarried, () => carried);
}

/** Has a drag's data say it carries `mine`; `profile` is the one its tabs are of, for a drag that may go to another window. */
export function writeDrag(data: DataTransfer, { tokens, kind, type }: Carried, profile: string | null) {
  data.setData(ITEM_TYPE, JSON.stringify({ tokens }));
  data.setData(kindType(kind), "");
  data.setData(typeType(type), "");
  if (profile !== null) data.setData(profileType(profile), "");
}

/**
 * What is dragged, if it is something the sidebar of `profile` (`dragProfile`)
 * may take; null for any other drag. Another window's may bring only tabs
 * and groups of the list, of the same profile or, when neither is an
 * off-the-record side, of another.
 */
export function draggedIn(data: DataTransfer, profile: string | null): Dragged | null {
  if (!data.types.includes(ITEM_TYPE)) return carriesAddress(data) ? { kind: "address", type: null, mine: null } : null;
  const kind = KINDS.find((kind) => data.types.includes(kindType(kind)));
  const type = TYPES.find((type) => data.types.includes(typeType(type)));
  if (!kind || !type) return null;
  const mine = carriedIn(data);
  if (mine) return { kind, type, mine };
  if (type !== "normal" || profile === null) return null;
  // Kept profiles take one another's, to be made again; an off-the-record
  // side only its own.
  const ownProfile = data.types.includes(profileType(profile));
  const bothKept = profile.startsWith(KEPT) && data.types.some((each) => each.startsWith(profileType(KEPT)));
  return ownProfile || bothKept ? { kind, type, mine: null } : null;
}

/** The item this page is dragging, if `data` is its drag's; not one from another window. */
export function carriedIn(data: DataTransfer) {
  if (!carried || !data.types.includes(ITEM_TYPE)) return null;
  // One of another window's page says the same of itself, but is not this
  // page's.
  const { kind, type } = carried;
  return data.types.includes(kindType(kind)) && data.types.includes(typeType(type)) ? carried : null;
}

/**
 * What a drop of `dragged` moves: what this page picked up, or what the
 * tokens of another window's drag name, once it is dropped.
 */
export function droppedItems(data: DataTransfer, dragged: Dragged): MovingRef[] {
  if (dragged.mine) return dragged.mine.items;
  try {
    const said: unknown = JSON.parse(data.getData(ITEM_TYPE));
    const tokens = (said as { tokens?: unknown }).tokens;
    if (!Array.isArray(tokens)) return [];
    return tokens.filter((token): token is string => typeof token === "string").map((carried) => ({ carried }));
  } catch {
    return [];
  }
}
