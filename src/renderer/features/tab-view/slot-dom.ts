// A tab's slot (tab-slot.tsx) on the page, for what moves one by its elements:
// a peek as it comes and goes (features/peek/motion.ts), and a page dragged on
// a stack's canvas (features/canvas/lift.ts). The names here are the
// stylesheets' and the tests' too.

/** The slot's own element. */
export const SLOT = "tab-slot";

/** The card in it: its frame, which draws its corners, its edge and its shadow (card.css). */
export const CARD = "card";

/** The attribute that marks a slot as behind a peek, by that one's tab (peek/peek.css). */
export const BEHIND_PEEK = "data-behind-peek";

/** The attribute that marks what holds a peek's page, which keeps its size as its frame grows round it. */
export const PEEK_PAGE = "data-peek-page";

/** What is under a peek's page, in its own colour, until that draws. */
export const PEEK_UNDER = "peek-under";

/** A peek's edge, over its page and its bar. */
export const PEEK_EDGE = "peek-edge";

/** The box of the slot `element` is in, which the pages are placed in. */
export const boxAround = (element: Element) => element.closest<HTMLElement>(`.${SLOT}`)?.offsetParent;

/** The slots behind peek `tab`, whose own slot is `slot`. */
export const slotsBehind = (slot: HTMLElement, tab: number) => [
  ...slot.parentElement!.querySelectorAll<HTMLElement>(`:scope > [${BEHIND_PEEK}="${tab}"]`)
];

/** The card in `slot`. */
export const faceOf = (slot: HTMLElement) => slot.querySelector<HTMLElement>(`:scope > .${CARD}`);

/** What holds the page of a peek whose card is `face`. */
export const pageOf = (face: HTMLElement) => face.querySelector<HTMLElement>(`:scope > [${PEEK_PAGE}]`);

/** A peek's edge, on its card. */
export const edgeOver = (face: HTMLElement) => face.querySelector<HTMLElement>(`:scope > .${PEEK_EDGE}`);

/** The colour under a peek's page, for a page that has drawn nothing. */
export function colourOf(slot: HTMLElement): string {
  const under = slot.querySelector(`.${PEEK_UNDER}`);
  return under ? getComputedStyle(under).backgroundColor : "white";
}

/** A tab's card with nothing in it, unseen, as large as what it is put in, that meets another at the edges `join` names. */
export function tabCard(join: string | undefined) {
  const card = document.createElement("div");
  card.className = CARD;
  card.dataset.page = "";
  if (join) card.dataset.join = join;
  Object.assign(card.style, { position: "absolute", visibility: "hidden" });
  return card;
}
