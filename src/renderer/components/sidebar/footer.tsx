// The sidebar footer's buttons (the Library, the spaces and New Space), and
// the Library's own footer in their place: each a little larger than a
// toolbar's button and as round as a list's row, so that side by side their
// fills nearly meet, and with a fainter fill (Button's quiet). space-fit.ts
// counts a space's button as this wide.

import { Plus } from "lucide-react";

export const FOOTER_BUTTON = "size-8 rounded-row";

/**
 * The plus of a footer's button that makes something: a little larger than
 * the icons beside it, as a plus has less in it.
 */
export function FooterPlus() {
  return <Plus size={18} strokeWidth={2} />;
}
