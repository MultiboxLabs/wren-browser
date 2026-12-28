// Text and icons that read on any colour, such as a page's own, where the
// palettes in index.css are made for the window's.

import { channelsOf, schemeFor } from "@/utils/theme/color";

// How clearly each tone of text and icons reads (`--fg-2` to `--fg-4`), in
// `legibility`: the first two as the light palette's do on white (index.css),
// and what is disabled a little fainter, to stay apart from the rest on dark.
const TONES = { second: 87, third: 76, fourth: 35 };

// How much lighter than a grey a blue, a purple, a pink or a red may be and
// still have white on it, as a site's own header mostly has: black reads a
// little better there and looks muddy.
const MOST_LEEWAY = 0.06;

/**
 * The ink that reads on a colour, given as "#rrggbb": its scheme, and how
 * opaque each tone of its black or white is. A tone is only as opaque as it
 * needs to be as clear as it is on white, so it grows stronger on a middling
 * colour, and solid where even that falls short. It depends on the colour
 * alone, so a page looks the same whichever came before it.
 */
export function inkOn(color: string) {
  const under = channelsOf(color);
  // How far its green falls short of its red or its blue, from 0 to 1: little
  // in a gold and none in a green, on which white looks washed out.
  const [red, green, blue] = under;
  const lack = Math.max(red, green, blue) - green;
  const scheme = schemeFor(color, Math.min(lack / 6, MOST_LEEWAY));
  const glyph = scheme === "light" ? 0 : 1;
  const opacityFor = (target: number) => {
    for (let percent = 0; percent < 100; percent++) {
      const drawn = under.map((value) => value + ((glyph - value) * percent) / 100);
      if (legibility(drawn, under) >= target) return percent / 100;
    }
    return 1;
  };
  return {
    scheme,
    second: opacityFor(TONES.second),
    third: opacityFor(TONES.third),
    fourth: opacityFor(TONES.fourth)
  };
}

/**
 * How clearly text of one colour reads on another, both as channels from 0 to
 * 1: APCA's lightness contrast (Lc), from 0 to about 108. WCAG's ratio takes
 * grey on near black to be far clearer than it looks. This tells light text on
 * dark from dark on light, so the same number looks as clear on either.
 */
export function legibility(text: number[], under: number[]) {
  const [ink, base] = [screenLuminance(text), screenLuminance(under)];
  const contrast = base > ink ? base ** 0.56 - ink ** 0.57 : ink ** 0.62 - base ** 0.65;
  const scaled = contrast * 1.14;
  return scaled < 0.1 ? 0 : (scaled - 0.027) * 100;
}

// Luminance as APCA has it: a screen's, with near blacks lifted, as they look
// alike.
function screenLuminance(channels: number[]) {
  const [r, g, b] = channels.map((value) => value ** 2.4);
  const luminance = 0.2126729 * r + 0.7151522 * g + 0.072175 * b;
  return luminance < 0.022 ? luminance + (0.022 - luminance) ** 1.414 : luminance;
}
