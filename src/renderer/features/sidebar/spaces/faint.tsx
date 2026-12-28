// What is drawn faint beside something that isn't, as the spaces a window
// doesn't show are beside the one it does, so that one stands alone. It
// comes back while its button is under the pointer (`group/button`,
// components/ui/button/button.tsx): a glyph part way, an emoji in its colours.
//
// A glyph only fades. An emoji has colours of its own, which fading alone
// leaves standing out of the row, so a faint one is drawn in the ink too
// (`--faint-emoji`, index.css): grey in a dark space, and through
// FaintEmojiFilter in a light one. A filter drawn through an SVG can't be
// tweened, so the emoji crossfades from a faint copy into itself instead,
// and changes as slowly as a glyph does.

import type { ReactNode } from "react";
import { cn } from "@/utils/cn";

const FADE = "transition-opacity duration-fade motion-reduce:transition-none";

/** `children`, faint while `faint` is; `emoji` for an emoji, which is crossfaded. */
export function Faint({ faint, emoji = false, children }: { faint: boolean; emoji?: boolean; children: ReactNode }) {
  if (!emoji) {
    return (
      <span
        className={cn("grid place-items-center", FADE, faint && "opacity-35 group-hover/button:opacity-(--glyph-2)")}
      >
        {children}
      </span>
    );
  }
  return (
    <span className="grid place-items-center *:col-start-1 *:row-start-1">
      <span
        aria-hidden
        className={cn(
          "grid place-items-center filter-(--faint-emoji)",
          FADE,
          faint ? "opacity-(--faint-emoji-opacity) group-hover/button:opacity-0" : "opacity-0"
        )}
      >
        {children}
      </span>
      <span className={cn("grid place-items-center", FADE, faint && "opacity-0 group-hover/button:opacity-100")}>
        {children}
      </span>
    </span>
  );
}

// The filter a faint emoji is drawn through in a light space: the emoji in
// the space's ink, as the faint glyphs beside it are, its light parts
// fainter and its dark parts stronger, so its shading still shows. Grey, it
// reads as a neutral sticker on the tinted window.

/** The filter's id, which index.css names. */
const ID = "faint-emoji";

/** How much an emoji's light parts fade against its dark ones. */
const SHADE = 0.6;

// Rec. 709's weights of red, green and blue in a colour's lightness.
const [R, G, B] = [0.2126, 0.7152, 0.0722];

/** The filter, which draws nothing itself; drawn once by a page that shows a faint emoji. */
export function FaintEmojiFilter() {
  return (
    <svg aria-hidden width="0" height="0" className="absolute">
      <filter id={ID} colorInterpolationFilters="sRGB">
        {/* Its opacity, less where it is light; its colour, none. */}
        <feColorMatrix
          type="matrix"
          values={`0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  ${-SHADE * R} ${-SHADE * G} ${-SHADE * B} 1 0`}
          result="shade"
        />
        {/* The ink, where it is, as opaque as that. */}
        <feFlood style={{ floodColor: "var(--fg)" }} />
        <feComposite in2="shade" operator="in" />
      </filter>
    </svg>
  );
}
