// Where a tab's page goes in the box the pages are in (tab-view.tsx), and how its
// slot (tab-slot.tsx) looks there. Whatever lays pages out says so in this one
// shape, for each of its tabs: a split its two halves (split.tsx), a canvas its
// columns (canvas/layout.ts). A slot goes by its placement alone, and never asks
// how the window is laid out, so a new layout is a new source of these.
//
// A slot is drawn again only as its placement is another object, so each source
// keeps the ones it gave until something about them changes.

import type { MotionStyle } from "motion/react";
import type { CSSProperties, PointerEvent } from "react";

/** An edge of a card that meets another card, whose corners are square without margins (card.css). */
export type Edge = "left" | "right" | "top" | "bottom";

export type Placement = {
  /** Its box; with none, it fills the room. */
  style?: CSSProperties;
  /** The edges that meet another page's card. */
  meets?: readonly Edge[];
  /** It is one of pages side by side, the active one of which glows with margins (card.css). */
  beside?: boolean;
  /** Its address bar has a button that closes it, as there is another page to go on with. */
  closable?: boolean;
  /** A press in its page makes its tab the active one. Chromium does so itself for a split's two alone. */
  activates?: boolean;
  /** Its page has a size of its own for now (held-page.ts). */
  held?: Held;
};

/** A page that keeps one size as its card takes a new one: its style, and what it is held for, another each time. */
export type Held = { page: CSSProperties; by: object };

/** What makes an element a grip, by which its page is dragged. */
export type Grip = { onPointerDown: (event: PointerEvent<HTMLElement>) => void };

/** A page with all of the room. */
export const WHOLE: Placement = {};

/**
 * The pages of a layout that puts them somewhere itself, rather than showing the
 * active one or its split.
 */
export type Arranged = {
  /** Its pages show; not while the window has no tab to show, or one it has no place for. */
  shows: boolean;
  /** For the box the pages are in. */
  style: MotionStyle;
  /** Each tab's placement, hidden or not, so that a hidden page keeps its size. */
  places: ReadonlyMap<number, Placement>;
  /** The tabs drawn. */
  drawn: ReadonlySet<number>;
  /** Those of them drawn ahead, still out of sight past an edge: any shadow or glow would show beside it (card.css). */
  ahead: ReadonlySet<number>;
  /** The tabs that have closed and whose slots stay until their pages have left. */
  kept: readonly number[];
  /** A closed tab's slot shows its page's last frame, or has none to show. */
  onPictured: (tab: number) => void;
  /** A tab's page has drawn at the size it is held at. */
  onHeld: (tab: number) => void;
  /** For the grip on each page's bar, by which its tab is dragged. */
  gripOf: (tab: number) => Grip;
};

/** `data-join` for a card that meets others at `meets`, and the side panel at its right if it is `besidePanel`. */
export function joinOf({ meets = [] }: Placement, besidePanel: boolean): string | undefined {
  return [...new Set<Edge>([...meets, ...(besidePanel ? (["right"] as const) : [])])].join(" ") || undefined;
}
