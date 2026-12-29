// Where each card of the media player is, in points: piled up, the front one
// whole with the edges of the next two above it, or fanned out, each whole
// (player.tsx).

/** A card's height, closed and open. */
export const CARD = { closed: 35, open: 97 } as const;

// How far above the front card each card behind it reaches, the last of them
// with less of it seen; those further back are hidden under it.
const REACHES = [0, 4, 7] as const;
// How much further in from each side a card is than the one in front of it. In
// points, so that its corners stay the front card's at any width of the sidebar.
const INSET = 5;
// Between cards fanned out.
const GAP = 8;

/** How many cards back one is drawn in the pile: those past the last edge seen are where it is. */
export const stepInPile = (depth: number) => (depth === 0 ? 0 : depth === 1 ? 1 : 2);

/** The height of the pile of `count` cards, or of its fan. */
export function pileHeight(count: number, open: boolean) {
  if (count === 0) return 0;
  return open ? count * (CARD.open + GAP) - GAP : CARD.closed + REACHES[stepInPile(count - 1)];
}

/** Where the card `depth` cards behind the front one is, up from the pile's bottom, and how it is drawn. */
export function placeInPile(depth: number, open: boolean) {
  if (open) return { y: -depth * (CARD.open + GAP) || 0, left: 0, right: 0, scale: 1, opacity: 1, height: CARD.open };
  const step = stepInPile(depth);
  return {
    y: -REACHES[step] || 0,
    left: step * INSET,
    right: step * INSET,
    scale: 1,
    opacity: depth > step ? 0 : 1,
    height: CARD.closed
  };
}

/**
 * `tabs` in the order `held` had them, so that none moves under the pointer
 * while the pile is open; those that came since go first, away from it.
 */
export function heldOrder(held: readonly number[] | null, tabs: readonly number[]) {
  if (!held) return [...tabs];
  return [...tabs.filter((tab) => !held.includes(tab)), ...held.filter((tab) => tabs.includes(tab))];
}
