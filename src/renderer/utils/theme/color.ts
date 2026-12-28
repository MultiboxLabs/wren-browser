// Colours given as "#rrggbb".

/** A "#rrggbb" colour's channels, from 0 to 1. */
export const channelsOf = (color: string) =>
  [1, 3, 5].map((offset) => parseInt(color.slice(offset, offset + 2), 16) / 255);

/** A colour for CSS, in Display P3. */
export function cssColor(color: string) {
  const [r, g, b] = channelsOf(color).map((value) => value.toFixed(4));
  return `color(display-p3 ${r} ${g} ${b})`;
}

/** The relative luminance of a colour's channels, as WCAG has it. */
function luminanceOf(channels: number[]) {
  const [r, g, b] = channels.map((value) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/**
 * Light or dark, so text and icons read on the colour. `leeway`: how much
 * lighter than usual, in luminance, it may be and still be dark.
 */
export function schemeFor(color: string, leeway = 0): "light" | "dark" {
  // Higher than the midpoint of WCAG's contrast, which would put white text on
  // saturated colours that only just pass for light. Black and white read as
  // well as each other here, as `legibility` (features/address/ink.ts) has it.
  return luminanceOf(channelsOf(color)) > 0.36 + leeway ? "light" : "dark";
}
