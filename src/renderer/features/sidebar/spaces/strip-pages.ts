// Which spaces' content the sidebar draws, where, and in what order: the strip
// that slides as the window goes from one space to another
// (features/space/space-slide.ts).

import type { DrawnBeside } from "@/features/space/space-provider";
import { NEW_SPACE, type Space } from "@/stores/space-look";

/** Where a space's content is drawn: the window's (0), or a slot beside it, how many spaces over (negative before). */
export type Page = number;

/**
 * A page of the strip: a space's content at `page`, in front of the pages
 * of a lower `layer`, or the form for a new space in the window's (`space`
 * null); out of sight if drawn `ahead`.
 */
export type StripPage = { key: number | "new-space"; space: Space | null; page: Page; layer: number; ahead: boolean };

/**
 * The strip's pages: the window's, `window`, or the new space's form for
 * null, `beside` it as the strip draws them, each over the window's and the
 * last chosen on top, and those drawn `ahead` that are neither. In the
 * spaces' `order`, a new one last, as each stays where it is in the page as
 * the window switches between them: moved, it would be laid out anew, and
 * its list scrolled back to the top.
 */
export function stripPages(order: number[], window: Space | null, beside: DrawnBeside[], ahead: Space[]): StripPage[] {
  const placeOf = (id: number) => (id === NEW_SPACE ? order.length : order.indexOf(id));
  const windowPlace = placeOf(window?.id ?? NEW_SPACE);
  const pages = [
    { key: window?.id ?? ("new-space" as const), space: window, page: 0, layer: 0, ahead: false },
    ...beside.map(({ slot, space }, index) => ({ key: space.id, space, page: slot, layer: index + 1, ahead: false })),
    ...ahead
      .filter(({ id }) => id !== window?.id && !beside.some((each) => each.space.id === id))
      .map((space) => ({ key: space.id, space, page: placeOf(space.id) < windowPlace ? -1 : 1, layer: 0, ahead: true }))
  ];
  return pages.sort((a, b) => placeOf(a.space?.id ?? NEW_SPACE) - placeOf(b.space?.id ?? NEW_SPACE));
}
