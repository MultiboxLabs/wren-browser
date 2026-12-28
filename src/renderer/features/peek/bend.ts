// One spring carries the page between the link and the resting card.
// Each horizontal row spans the full width of the captured page, even
// at the narrow end of the curve.

import { clamp } from "@/utils/clamp";
import { criticalSpring, mix, settling, smoothstep } from "@/utils/spring";

export type Size = { width: number; height: number };
export type Card = Size & { left: number; top: number; corner: number };
export type Travel = "enter" | { closeFrom: number } | "fade";

/** One frame in box coordinates. `open` runs from 0 at the link to 1 at rest. */
export type Frame = {
  open: number;
  /** The page at fraction `v` from the top, from 0 to 1. */
  row: (v: number) => { left: number; width: number; y: number };
  corner: { top: number; bottom: number };
  opacity: number;
};

// Use the first 99.5% of the spring for the full trip
// so the live page can take over without waiting for the tail.
const RESPONSE = { enter: 0.34, close: 0.32 }; // Seconds.
const REST = 0.005;
const LINK = { width: 80, height: 20, corner: 4 };
// The centre can travel up to 2% ahead of the change in size. Even
// when the link and the card share an edge, that edge gets to move.
const CENTRE_LEAD = 0.02;
const BEND = 0.8;
const SIDE_BEND = 0.4;
// Keep the capture visible until it has almost shrunk back into the link.
const FADE_DISTANCE = { enter: 0.25, close: 0.1 };
/** Duration in seconds for Reduced Motion and the fallback without WebGL. */
export const FADE_DURATION = 0.15;

/** Keep the whole link under the pointer and inside the canvas, even at a corner. */
export function linkAt(box: Size, x: number, y: number): Card {
  const width = Math.min(LINK.width, box.width);
  const height = Math.min(LINK.height, box.height);
  return {
    left: clamp(x - width / 2, 0, box.width - width),
    top: clamp(y - height / 2, 0, box.height - height),
    width,
    height,
    corner: LINK.corner
  };
}

/** A stationary page during expansion or a Reduced Motion fade. */
export function flatFrame(card: Card): Frame {
  return {
    open: 1,
    row: (v) => ({ left: card.left, width: card.width, y: card.top + v * card.height }),
    corner: { top: card.corner, bottom: card.corner },
    opacity: 1
  };
}

/** Sample the card at `t` seconds from the start of this motion. */
export function travelOf(card: Card, link: Card, travel: Travel) {
  if (travel === "fade") {
    const frame = flatFrame(card);
    const at = (t: number) => ({ ...frame, opacity: smoothstep(1 - clamp(t / FADE_DURATION, 0, 1)) });
    return { duration: FADE_DURATION, at };
  }

  const entering = travel === "enter";
  const closeFrom = entering ? undefined : travel.closeFrom;
  const start = closeFrom ?? 0;
  const end = entering ? 1 : 0;
  const bend = funnel(card, link, closeFrom);
  // A shorter reversal takes less time. Dismissal before the first frame
  // has no distance to travel and needs no spring.
  if (start === end) return { duration: 0, at: () => bend(end) };
  const response = entering ? RESPONSE.enter : RESPONSE.close * Math.sqrt(start);
  const spring = criticalSpring(response, 1, 0);
  const duration = settling(response, REST);
  const at = (t: number) => {
    if (t >= duration) return bend(end);
    const progress = (1 - spring.offsetAt(t)) / (1 - REST);
    return bend(mix(start, end, progress));
  };
  return { duration, at };
}

// The funnel depends on the link and the card. Only the open fraction
// changes while drawing, including when an opening reverses.
function funnel(card: Card, link: Card, closeFrom?: number) {
  const offsetX = link.left + link.width / 2 - (card.left + card.width / 2);
  const offsetY = link.top + link.height / 2 - (card.top + card.height / 2);
  const above = offsetY < 0;
  const rangeX = Math.max(1, card.width - link.width);
  const rangeY = Math.max(1, card.height - link.height);
  // A link halfway down the card gives a straight zoom.
  const bendFactor = Math.sin(clamp(Math.abs(offsetY) / rangeY, 0, 0.5) * Math.PI);
  const profile = (distance: number) => smoothstep(clamp((distance - link.height) / rangeY, 0, 1));
  const linkScale = link.width / Math.max(1, card.width);

  // Near a side, the opposite edge does almost all the horizontal travel.
  // Ease off that extra reach outside the middle half of the card.
  const side = clamp((4 * Math.abs(offsetX)) / rangeX - 1, 0, 1);
  const spreadScale = mix(1, SIDE_BEND, smoothstep(side));

  // A reversal during the opening fade must start at the visible opacity.
  // Once opaque, gradually shorten the fade for longer trips back.
  const { enter, close } = FADE_DISTANCE;
  const fadeDistance = mix(enter, close, Math.max(0, (closeFrom ?? 0) - enter) / (1 - enter));

  return (open: number): Frame => {
    const remaining = 1 - open;
    const advance = 4 * CENTRE_LEAD * open * remaining;
    const dx = offsetX * advance;
    const dy = offsetY * advance;

    // The bend dies away faster than the distance left, so both ends
    // settle together. On dismissal keep only the existing vertical lead.
    const reach = bendFactor * open;
    const verticalRemaining = 1 - (closeFrom ?? open);
    const lead = BEND * reach * smoothstep(remaining);
    const vertical = BEND * reach * smoothstep(verticalRemaining);
    const top = mix(link.top, card.top, above ? open - vertical : open + vertical);
    const bottom = mix(link.top + link.height, card.top + card.height, above ? open + vertical : open - vertical);
    const height = bottom - top;

    // Start closing with a gentler sideways pull. Let the full curve
    // develop as the card approaches the link.
    const spread = mix(lead, vertical, open / 2) * spreadScale;
    // Opacity follows the travel before the bend is eased or softened.
    const sweep = mix(reach * remaining, reach * verticalRemaining, open / 2);
    const far = open + spread;
    const near = open - spread;
    const span = profile(height);
    const row = (v: number) => {
      // Fit the visible stretch of the curve between the two moving edges.
      const distance = height * (above ? v : 1 - v);
      const across = span > 0 ? mix(near, far, profile(distance) / span) : near;
      return {
        left: mix(link.left, card.left, across) - dx,
        width: mix(link.width, card.width, across),
        y: top + v * height - dy
      };
    };

    // Compensate for the wider axis at each edge in the shader's units.
    const scaleY = height / Math.max(1, card.height);
    const radius = (amount: number) => {
      const scaleX = mix(linkScale, 1, amount);
      return mix(link.corner, card.corner, amount) / Math.max(0.01, scaleX, scaleY);
    };
    return {
      open,
      row,
      corner: { top: radius(above ? near : far), bottom: radius(above ? far : near) },
      opacity: smoothstep(Math.min(1, (open + sweep) / fadeDistance))
    };
  };
}
