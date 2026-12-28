// Which of the window's tabs show, where each goes, and behind what, for the
// slots tab-view.tsx draws (tab-slot.tsx). A slot is drawn again only as what
// is said of it changes, so its placement is always the object it was given
// by its source: a split's (split.tsx), a peek's, or the layout's own.

import { PEEK_FRAME } from "@/features/peek/places";
import type { SplitSide, TabSplit } from "@/ipc";
import { type Arranged, joinOf, type Placement, WHOLE } from "./placement";
import { HALVES, OPPOSITE } from "./split";

/** A peek's card, in front of the tab behind it. */
const PEEK: Placement = { style: PEEK_FRAME };

/** How a visible slot frames its page. */
export type Surface = "card" | "fullScreen" | "bare";

/** What of the window says where its tabs go. */
export type SlotContext = {
  /** The active tab, or the one in full screen; null while the space has none. */
  active: number | null;
  /** The tab laid out as the window's: the active one, or the one behind its peek. */
  laidOut: number | null;
  /** The split that shows; none in full screen, nor where a layout arranges the pages itself. */
  split?: TabSplit;
  /** The peek that shows, or the one that has just closed. */
  peek?: number;
  /** Every tab that is a peek, and which peek each tab behind one is behind, hidden ones too (`peekPlaces`). */
  peekTabs: ReadonlySet<number>;
  peekBehind: ReadonlyMap<number, number>;
  /** The halves of every split. */
  splitPlaces: ReadonlyMap<number, Placement>;
  arranged: Arranged | null;
  /** The split a dragged tab would make with a tab (split-drop.tsx). */
  preview: { tab: number; side: SplitSide } | null;
  fullScreen: boolean;
  /** Edge to edge, with no card: a Mini Wren's. */
  bare: boolean;
  margins: boolean;
  /** The side panel is at the page's right. */
  besidePanel: boolean;
  /** The window's buttons are over the end of its page's address bar. */
  underButtons: boolean;
  /** The address bar is atop each page. */
  barAtop: boolean;
};

export type Slot = {
  visible: boolean;
  /** A peek's, in front of the tab behind it. */
  inFront: boolean;
  /** Where it goes, hidden or not, so that a hidden page keeps its size. */
  place: Placement;
  /** Its place is the layout's own (`Arranged.places`). */
  arranged: boolean;
  /** The tab of the peek it is behind. */
  behindPeek?: number;
  /** The half it takes in the split a dragged tab would make with it. */
  half?: SplitSide;
  surface: Surface;
  /** The address bar is atop the page. */
  bar: boolean;
  /** The window's buttons are over the bar's end. */
  underButtons: boolean;
  /** The card's edges that are square, where they meet another card. */
  join?: string;
  /** It is drawn ahead, still out of sight. */
  ahead: boolean;
};

/** The layout whose own pages show, if one's do: a split's two are among them as any others. */
export const laidBy = (arranged: Arranged | null, fullScreen: boolean) =>
  !fullScreen && arranged?.shows ? arranged : null;

/** The slot of tab `id`. */
export function slotOf(id: number, context: SlotContext): Slot {
  const { active, laidOut, split, peek, arranged, preview, fullScreen, bare, margins, besidePanel } = context;
  const laid = laidBy(arranged, fullScreen);
  const inFront = id === peek;
  const isShown = () => {
    if (fullScreen) return id === active;
    if (inFront) return true;
    if (laid) return laid.drawn.has(id);
    return split ? id === split.first || id === split.second : id === laidOut;
  };
  const visible = isShown();
  const inFullScreen = fullScreen && visible;
  // A peek's card, hidden too, but not a peek in full screen, which has the window.
  const asPeek = !inFullScreen && context.peekTabs.has(id);
  const ownPlace = inFullScreen ? WHOLE : asPeek ? PEEK : undefined;
  const arrangedPlace = ownPlace ? undefined : arranged?.places.get(id);
  const placed = ownPlace ?? arrangedPlace ?? context.splitPlaces.get(id);
  // The page a dragged tab would split with takes the half the tab doesn't.
  const half = preview?.tab === id && visible && !placed ? OPPOSITE[preview.side] : undefined;
  const place = placed ?? (half ? HALVES[half] : WHOLE);
  const surface: Surface = inFullScreen ? "fullScreen" : bare ? "bare" : "card";
  // A peek covers every page the layout draws.
  const behindPeek = laid && arrangedPlace && visible ? peek : context.peekBehind.get(id);
  return {
    visible,
    inFront,
    place,
    arranged: arrangedPlace !== undefined,
    behindPeek: inFullScreen ? undefined : behindPeek,
    half,
    surface,
    bar: surface === "card" && context.barAtop,
    underButtons: context.underButtons && !asPeek,
    join: visible && surface === "card" && !margins ? joinOf(place, besidePanel) : undefined,
    ahead: laid?.ahead.has(id) ?? false
  };
}
