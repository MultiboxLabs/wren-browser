// Where each card of the media player is, in points: piled up, the front one
// whole with the edges of the next two above it, or fanned out, each whole
// (player.tsx).

/** A card's height, closed and open. */
export const CARD = { closed: 35, open: 97 } as const;

// How much of a card behind shows above the one in front of it, how many do,
// how much narrower each is, and how much fainter.
const EDGE = 4;
const EDGES = 2;
const NARROWER = 0.05;
const FAINTER = 0.3;
// Between cards fanned out.
const GAP = 8;

/** The height of the pile of `count` cards, or of its fan. */
export function pileHeight(count: number, open: boolean) {
  if (count === 0) return 0;
  return open ? count * (CARD.open + GAP) - GAP : CARD.closed + Math.min(count - 1, EDGES) * EDGE;
}

/** Where the card `depth` cards behind the front one is, up from the pile's bottom, and how it is drawn. */
export function placeInPile(depth: number, open: boolean) {
  if (open) return { y: -depth * (CARD.open + GAP) || 0, scale: 1, opacity: 1, height: CARD.open };
  const behind = Math.min(depth, EDGES);
  return {
    y: -behind * EDGE || 0,
    scale: 1 - behind * NARROWER,
    opacity: depth > EDGES ? 0 : 1 - behind * FAINTER,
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
