// What a faint emoji (`faint-emoji` in index.css) is drawn through in a
// light space: the emoji in the space's ink, as the faint glyphs beside it
// are, its light parts fainter and its dark parts stronger, so its shading
// still shows. Grey, it reads as a neutral sticker on the tinted window.

/** The filter's id, which index.css names. */
const ID = "faint-emoji";

/** How much an emoji's light parts fade against its dark ones. */
const SHADE = 0.6;

// Rec. 709's weights of red, green and blue in a colour's lightness.
const [R, G, B] = [0.2126, 0.7152, 0.0722];

/** The filter, which draws nothing itself; drawn once by what shows a faint emoji. */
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
