// How the address bar atop a page, and what else is drawn on it (page-bar.tsx,
// window/page-controls.tsx), take its colour, for the `.page-bar` styles.

import type { CSSProperties } from "react";
import { inkOn } from "@/utils/theme/ink";

/** Props for a `.page-bar` of this colour, as "#rrggbb", with text and icons that read on it; none for null, the space's look. */
export function barInk(colour: string | null) {
  if (colour === null) return {};
  const ink = inkOn(colour);
  return {
    "data-content-scheme": ink.scheme,
    style: {
      "--page-bar": colour,
      "--glyph-2": ink.second,
      "--glyph-3": ink.third,
      "--glyph-4": ink.fourth
    } as CSSProperties
  };
}
