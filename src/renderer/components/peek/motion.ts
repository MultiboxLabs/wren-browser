// How a peek comes and goes (peek.tsx).
//
// Its card grows out of where the pointer was as the peek came, most often
// the link it was opened from, as a genie does, and goes back into it as it
// closes, its sides bending in toward the link on the way (bend.ts). Its
// corners shrink toward the link's and stay round, and it fades only over
// the last of its way back. The buttons pop in beside the card once it
// has landed. Expanding, the page takes the whole box's size at once, and
// the card's frame grows round it to fill the box, taking on a tab's look.
// With Reduced Motion, everything fades only. The tabs behind darken and
// brighten by themselves as the peek comes and goes (peek.css).
//
// The card bends on its way, which the page in it can't, so it is drawn in a
// canvas meanwhile (genie.ts), and its page is hidden until it has landed:
// by its colour as it comes, as its page has drawn nothing yet, and by the
// picture of its last frame as it goes, once its tab has closed. A card
// going back stops once a tab behind it has gone, as it has nowhere to go
// into. The card is the peek's slot in tab-view.tsx, which this page doesn't
// render, so it is hidden and moved by hand, as are the buttons, so they
// keep time with it.

import { Genie, type Place, type Shadow } from "./genie";
import { type Bend, bendOf, type Rect } from "./bend";
import { cssEase, EASE_DRAWER, prefersReducedMotion } from "@/utils/motion";
import { clamp, mix, remaining, sample, settling, smoothstep } from "@/utils/spring";

/**
 * A peek's parts that move: its card (the slot), the canvas it is drawn in on
 * its way, which shares its box, the buttons, whether they are glass
 * (button-glass.css), and the tabs behind it, whose darkening lifts as it
 * expands.
 */
export type PeekParts = {
  card: HTMLElement;
  canvas: HTMLCanvasElement;
  buttons: HTMLElement[];
  glass: boolean;
  behind: HTMLElement[];
};

/**
 * The pictures of its page a peek is drawn from, as it expands and as it
 * goes back: as large as the page, and taken where policy forbids pictures
 * of pages too, as they stay in Wren's own UI.
 */
export const PICTURE: WrenViewCaptureOptions = { ignorePolicy: true };

// What the card grows out of: a link's size round the pointer, and how
// round its corners are there.
const LINK = { width: 80, height: 20, corner: 4 };
// The longest a frame of the card's way may take, in seconds, before the way
// waits for it.
const LONGEST_FRAME = 1 / 30;
// Closing, the card fades out over the last of its way back, once it is
// nearly in the link, so it is seen going all the way into it.
const FADE_AT = 0.25;
// Opening, how long the card's colour takes to give way to its page once
// it has landed.
const REVEAL = 0.1;
// Expanding: quick, most of the way made in its first few frames, so it
// reads as fast, but less of it in the very first than a strong ease-out
// makes, which reads as a jump. Its inner edge stays until the frame has
// made `edgeFadesAt` of its way, and fades over the rest: on a dark page
// over a dark tab, the edge alone shows the frame growing.
const EXPAND = { duration: 0.17, ease: cssEase(EASE_DRAWER), edgeFadesAt: 0.85 };
// The buttons: a pop from small with a little overshoot, one after another,
// fading in. Glass drops under a transform or an opacity, so glass buttons
// pop by --glass-scale and fade only their glyphs, by --glass-opacity
// (button-glass.css).
const BUTTON = { from: 0.4, response: 0.32, damping: 0.7, stagger: 0.05, fade: 0.14 };
// Reduced Motion's fades.
const FADE = 0.15;

// Each canvas's genie, made the first time it is asked for.
const genies = new WeakMap<HTMLCanvasElement, Genie | null>();
// What stops the card each canvas is drawing on its way, and whether it is
// going, which goes on after its peek has closed.
const drawing = new WeakMap<HTMLCanvasElement, { stop: () => void; closing: boolean }>();
// What puts each expanding card and the tabs behind it back as they were.
const restoring = new WeakMap<HTMLElement, () => void>();

/**
 * Brings the peek in, out of `from` in the page (`Peek.from`), or out of
 * the card's middle without it, and answers once its card has landed and
 * its page shows.
 */
export async function enterPeek(parts: PeekParts, from: [number, number] | null) {
  stop(parts);
  const genie = genieOf(parts.canvas);
  if (prefersReducedMotion() || !genie) {
    void fade(parts.card, 0, 1, FADE, false);
    for (const button of parts.buttons) {
      if (parts.glass) fadeGlyph(button);
      else void fade(button, 0, 1, FADE, false);
    }
    return;
  }
  for (const button of parts.buttons) button.style.opacity = "0";
  genie.show(null, colourOf(parts.card));
  if (!(await travel(parts, genie, from, true))) return;
  // Its page shows once it has landed, fading in through the card as it was
  // drawn rather than taking its place at once, and the buttons then come.
  const pop = parts.glass ? popInGlass : popIn;
  parts.buttons.forEach((button, index) => pop(button, index * BUTTON.stagger));
  const reveal = parts.canvas.animate([{ opacity: 1 }, { opacity: 0 }], {
    duration: REVEAL * 1000,
    easing: "ease-out",
    fill: "forwards"
  });
  // Held faded until the canvas is clear, so it never shows the card again.
  // Stopped, `stop` clears it.
  const revealed = await reveal.finished.then(
    () => true,
    () => false
  );
  if (revealed) {
    genie.clear();
    reveal.cancel();
  }
}

/**
 * Takes the closed peek back into `from` (as `enterPeek`), drawn by
 * `picture` of its last frame, or its colour without one, and answers once
 * it has gone. Its page and buttons are hidden at once, and the canvas draws
 * the card: the canvas isn't the peek's (tab-view.tsx), and goes on drawing
 * once the peek has left the page. It takes `picture`, and closes it
 * however it goes, as the genie copies it.
 */
export async function closePeek(parts: PeekParts, from: [number, number] | null, picture: ImageBitmap | null) {
  let genie: Genie | null;
  try {
    stop(parts);
    for (const button of parts.buttons) button.style.opacity = "0";
    genie = genieOf(parts.canvas);
    genie?.show(picture, colourOf(parts.card));
  } finally {
    picture?.close();
  }
  if (!genie) {
    await fade(parts.card, 1, 0, FADE);
    return;
  }
  await travel(parts, genie, from, false, prefersReducedMotion());
}

/**
 * Grows the card's frame to fill the box as the tabs behind brighten, and
 * answers once it has. `join` names the box's edges that meet another card
 * (tab-view.tsx), whose corners on the tab it becomes are square.
 *
 * Its page takes the size it has in the whole box at once, so it lays itself
 * out once only, and the frame, clipping it, reveals more of it as it
 * grows. Across, the page takes its place in the box at once and stays
 * there, so a page laid out from its middle doesn't move. Down, it keeps to
 * the frame's top and rises with it, as nearly every page is laid out from
 * its top, which would step up at once otherwise. As a page takes a new
 * size, Chromium draws it at its old one until it has drawn again, from the
 * element's top left, showing the page's old drawing moved. So a picture
 * of the page as it was covers the card meanwhile, and the frame grows once
 * the page has drawn at its new size (`whenDrawn`), however long that
 * takes. The page is held at its place until `stop`, once it is a tab of
 * the list's, which fills the box anyway.
 */
export async function expandPeek(parts: PeekParts, join: string | undefined) {
  stop(parts);
  for (const button of parts.buttons) button.style.opacity = "0";
  const { card, behind } = parts;
  const box = card.offsetParent as HTMLElement;
  // The tabs behind brighten as it grows: the darkening is theirs (peek.css).
  const brighten = (duration: number, easing: string) =>
    behind.map((tab) =>
      tab.animate([{ filter: getComputedStyle(tab).filter }, { filter: "brightness(1)" }], {
        duration: duration * 1000,
        easing,
        fill: "forwards"
      })
    );
  const face = faceOf(card);
  const page = face?.querySelector<HTMLElement>(":scope > [data-peek-page]");
  if (prefersReducedMotion() || !face || !page) {
    const brightening = brighten(FADE, "ease-out");
    restoring.set(card, () => {
      for (const animation of brightening) animation.cancel();
    });
    await Promise.all(brightening.map((animation) => animation.finished));
    return;
  }

  const width = box.clientWidth;
  const height = box.clientHeight;
  const inset = {
    top: card.offsetTop,
    right: width - card.offsetLeft - card.offsetWidth,
    bottom: height - card.offsetTop - card.offsetHeight,
    left: card.offsetLeft
  };
  // Below the address bar atop it, if it has one.
  const bar = page.offsetTop;
  const brightening = brighten(EXPAND.duration, EXPAND.ease);
  const px = (value: number) => `${value}px`;
  const laidOut = {
    position: "absolute",
    left: px(-inset.left),
    top: px(bar),
    width: px(width),
    height: px(height - bar)
  };
  let stopped = false;
  const growing: Animation[] = [];
  restoring.set(card, () => {
    stopped = true;
    for (const animation of [...growing, ...brightening]) animation.cancel();
    for (const property of Object.keys(laidOut)) page.style.removeProperty(property);
  });

  // The page as it is, over the card, as it takes its new size and place
  // under it. Without a picture, its old drawing shows moved meanwhile.
  const view = page.querySelector("wren-view");
  const picture = (await view?.capture(PICTURE).catch(() => null)) ?? null;
  if (stopped) {
    picture?.close();
    return;
  }
  const cover = coverPage(parts, face, page, picture);
  Object.assign(page.style, laidOut);
  if (view) {
    // Laid out now, so the size `whenDrawn` waits for is the new one. False
    // for a page that didn't draw within a second, which grows all the same.
    view.getBoundingClientRect();
    await view.whenDrawn();
  }
  if (stopped) return;
  cover?.clear();

  // The frame from the card's insets to none, with the page moved against
  // it across, so it stays where it is across the box; and the frame's look
  // from the peek's to a tab's, as its inner edge fades, so it ends as the
  // tab it becomes. All on the same curve, so they keep time exactly.
  const timing: KeyframeAnimationOptions = {
    duration: EXPAND.duration * 1000,
    easing: EXPAND.ease,
    fill: "forwards"
  };
  growing.push(
    card.animate(
      [
        { top: px(inset.top), right: px(inset.right), bottom: px(inset.bottom), left: px(inset.left) },
        { top: "0px", right: "0px", bottom: "0px", left: "0px" }
      ],
      timing
    ),
    page.animate([{ left: px(-inset.left) }, { left: "0px" }], timing),
    face.animate([lookOf(face), tabLook(box, join)], timing)
  );
  const edge = face.querySelector<HTMLElement>(":scope > .peek-edge");
  if (edge)
    growing.push(edge.animate([{ opacity: 1 }, { opacity: 1, offset: EXPAND.edgeFadesAt }, { opacity: 0 }], timing));
  await Promise.all([...growing, ...brightening].map((animation) => animation.finished));
}

/**
 * Stops whatever of the peek is moving, leaving each part as it rests; but
 * with `keepClosing`, not a card on its way back, which goes on once its
 * peek has closed.
 */
export function stop(parts: PeekParts, { keepClosing = false } = {}) {
  const drawn = drawing.get(parts.canvas);
  const goingOn = drawn?.closing && keepClosing;
  if (drawn && !goingOn) drawn.stop();
  restoring.get(parts.card)?.();
  restoring.delete(parts.card);
  for (const animation of parts.canvas.getAnimations()) animation.cancel();
  // Not while a card goes on back, as clearing lets go of its picture, and
  // it would be drawn black from there on.
  if (!goingOn) genies.get(parts.canvas)?.clear();
  for (const part of [parts.card, ...parts.buttons]) {
    for (const animation of part.getAnimations()) animation.cancel();
    part.style.opacity = "";
  }
}

// Draws the card's way out of the link and in, or back, in the canvas, its
// page hidden meanwhile, and answers whether it got there. As it comes, its
// page shows once it has landed; as it goes, it stays hidden, and it stops
// once a tab behind it has left the page, closed with it. A card that is
// `still`, as Reduced Motion has it, stays where it rests and fades.
function travel(
  parts: PeekParts,
  genie: Genie,
  from: [number, number] | null,
  opening: boolean,
  still = false
): Promise<boolean> {
  const { card, canvas, behind } = parts;
  // The canvas shares the card's box, so the card's place in it is its own.
  const box = canvas.getBoundingClientRect();
  const rest: Rect = { left: card.offsetLeft, top: card.offsetTop, width: card.offsetWidth, height: card.offsetHeight };
  // The link round the pointer; round the card's middle without one.
  const x = from ? from[0] - box.left : rest.left + rest.width / 2;
  const y = from ? from[1] - box.top : rest.top + rest.height / 2;
  const link: Rect = { left: x - LINK.width / 2, top: y - LINK.height / 2, width: LINK.width, height: LINK.height };

  const bend = still ? standing(rest) : bendOf(rest, link, box.height, opening);
  const { duration } = bend;
  const fadeAt = still ? 1 : FADE_AT;
  const face = faceOf(card) ?? card;
  const corner = cornerOf(face);
  const edge = edgeOf();
  const shadow = shadowOf(face);

  // A frame, its shadow drawn with it unless `shadowed` is false.
  const frame = (t: number, shadowed = true) => {
    const { place, scale, away, left } = bend.at(t);
    // Each edge's corners turn into the link's as that edge nears it, and
    // are drawn larger in the card as it is drawn smaller, so they look the
    // same size on the way.
    const cornerAt = (amount: number, small: number) => mix(corner, LINK.corner, amount) / small;
    const opacity = opening ? 1 : smoothstep(clamp(left / fadeAt, 0, 1));
    genie.draw(box, rest, place, {
      corner: { top: cornerAt(away.top, scale.top), bottom: cornerAt(away.bottom, scale.bottom) },
      opacity,
      edge,
      shadow: shadowed ? shadow : undefined
    });
  };

  card.style.opacity = "0";
  frame(0);
  return new Promise((resolve) => {
    let last: number | null = null;
    let elapsed = 0;
    let request = 0;
    const end = (landed: boolean) => {
      cancelAnimationFrame(request);
      drawing.delete(canvas);
      // Landed, its page shows under the card as it rests, which then
      // gives way to it (`enterPeek`); and its shadow, which the card's own
      // then draws.
      if (opening && landed) frame(duration, false);
      else genie.clear();
      if (opening || !landed) card.style.opacity = "";
      resolve(landed);
    };
    drawing.set(canvas, { stop: () => end(false), closing: !opening });
    // Timed from the first frame drawn, so none of the way is lost while the
    // page is busy bringing the peek in; and a frame late, as Chromium makes
    // the peek's page, moves it on by `LONGEST_FRAME` at most, so the card
    // slows rather than jumps.
    const step = (now: number) => {
      if (!opening && behind.some((tab) => !tab.isConnected)) return end(false);
      elapsed += Math.min(now - (last ?? now), LONGEST_FRAME * 1000);
      last = now;
      const t = elapsed / 1000;
      if (t >= duration) return end(true);
      frame(t);
      request = requestAnimationFrame(step);
    };
    request = requestAnimationFrame(step);
  });
}

// Reduced Motion's way back: the card stays where it rests, all of it
// leaving over `FADE`.
function standing(rest: Rect): Bend {
  const place = placeOf(rest);
  return {
    duration: FADE,
    at: (t) => ({ place, scale: { top: 1, bottom: 1 }, away: { top: 0, bottom: 0 }, left: 1 - t / FADE })
  };
}

// Draws `picture` of the peek's page over its page, still, in the canvas,
// and answers the genie that draws it, to clear it; null without a picture
// or a genie. It takes `picture`, and closes it however it goes, as the
// genie copies it.
function coverPage(parts: PeekParts, face: HTMLElement, page: HTMLElement, picture: ImageBitmap | null) {
  try {
    const genie = picture ? genieOf(parts.canvas) : null;
    if (!genie) return null;
    const { card, canvas } = parts;
    const shown: Rect = {
      left: card.offsetLeft,
      top: card.offsetTop + page.offsetTop,
      width: page.offsetWidth,
      height: page.offsetHeight
    };
    const corner = cornerOf(face);
    genie.show(picture, colourOf(card));
    genie.draw(canvas.getBoundingClientRect(), shown, placeOf(shown), {
      corner: { top: corner, bottom: corner },
      opacity: 1,
      edge: edgeOf()
    });
    return genie;
  } finally {
    picture?.close();
  }
}

// Each point of a card drawn still at `rect`.
function placeOf(rect: Rect): Place {
  return (u, v) => [rect.left + u * rect.width, rect.top + v * rect.height];
}

// The card's frame in its slot (tab-view.tsx), which draws its corners.
function faceOf(card: HTMLElement): HTMLElement | null {
  return card.querySelector<HTMLElement>(":scope > .card");
}

// How round `face`'s corners are, in points.
function cornerOf(face: HTMLElement): number {
  return parseFloat(getComputedStyle(face).borderTopLeftRadius) || 0;
}

// The widest of `face`'s shadows (`--card-lift` in peek.css), to draw under
// the card on its way, or none.
function shadowOf(face: HTMLElement): Shadow | undefined {
  let widest: Shadow | undefined;
  // As Chromium gives a shadow: its colour first, then its offsets and blur.
  for (const [, colour, drop, blur] of getComputedStyle(face).boxShadow.matchAll(
    /rgba?\(([^)]*)\)\s+-?[\d.]+px\s+(-?[\d.]+)px\s+([\d.]+)px/g
  )) {
    const alpha = Number(colour.split(/[\s,/]+/)[3] ?? 1);
    if (!widest || Number(blur) > widest.blur) widest = { drop: Number(drop), blur: Number(blur), alpha };
  }
  return widest && widest.blur > 0 ? widest : undefined;
}

// How opaque the peek's inner edge is (`--peek-edge` in peek.css), or not
// at all without it.
function edgeOf(): number {
  return parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--peek-edge")) || 0;
}

// The colour of the card under its page (`.peek-under`), for a page that has
// drawn nothing.
function colourOf(card: HTMLElement): string {
  const under = card.querySelector(".peek-under");
  return under ? getComputedStyle(under).backgroundColor : "white";
}

// What of a card's look changes from a peek's to a tab's: its corners, its
// edge and shadow, and the clip that cuts the shadow where it meets another
// card (card.css).
function lookOf(card: HTMLElement): Keyframe {
  const style = getComputedStyle(card);
  return {
    borderTopLeftRadius: style.borderTopLeftRadius,
    borderTopRightRadius: style.borderTopRightRadius,
    borderBottomRightRadius: style.borderBottomRightRadius,
    borderBottomLeftRadius: style.borderBottomLeftRadius,
    boxShadow: style.boxShadow,
    clipPath: style.clipPath
  };
}

// The look of a tab's card in `box`, meeting another card at the edges
// `join` names, read off one made there for the moment.
function tabLook(box: HTMLElement, join: string | undefined): Keyframe {
  const probe = document.createElement("div");
  probe.className = "card";
  probe.dataset.page = "";
  if (join) probe.dataset.join = join;
  Object.assign(probe.style, { position: "absolute", visibility: "hidden" });
  box.append(probe);
  const look = lookOf(probe);
  probe.remove();
  return look;
}

// The canvas's genie, made the first time it is asked for; null where it
// can't draw one.
function genieOf(canvas: HTMLCanvasElement): Genie | null {
  if (!genies.has(canvas)) genies.set(canvas, Genie.of(canvas));
  return genies.get(canvas) ?? null;
}

// Pops `button` in after `delay` seconds, shown at its start until then.
function popIn(button: HTMLElement, delay: number) {
  const { from, response, damping, fade: fading } = BUTTON;
  button.style.opacity = "";
  const duration = settling(response, undefined, damping);
  const frames = sample(duration, (t) => ({ transform: `scale(${mix(1, from, remaining(t, response, damping))})` }));
  button.animate(frames, { duration: duration * 1000, delay: delay * 1000, easing: "linear", fill: "backwards" });
  button.animate([{ opacity: 0 }, { opacity: 1 }], {
    duration: fading * 1000,
    delay: delay * 1000,
    easing: "linear",
    fill: "backwards"
  });
}

// Pops a glass `button` in after `delay` seconds, hidden until then. The
// wait is in its frames, which hide it by its visibility from the start:
// glass drops under an opacity, and one that starts with no size may never
// draw.
function popInGlass(button: HTMLElement, delay: number) {
  const { from, response, damping, fade: fading } = BUTTON;
  button.style.opacity = "";
  const duration = settling(response, undefined, damping);
  const frames = sample(delay + duration, (t) =>
    t < delay
      ? { visibility: "hidden", "--glass-scale": from, "--glass-opacity": 0 }
      : {
          visibility: "visible",
          "--glass-scale": mix(1, from, remaining(t - delay, response, damping)),
          "--glass-opacity": clamp((t - delay) / fading, 0, 1)
        }
  );
  button.animate(frames, { duration: (delay + duration) * 1000, easing: "linear" });
}

// Fades `button`'s glyph in, its glass there at once, as Reduced Motion has
// it: glass can't fade.
function fadeGlyph(button: HTMLElement) {
  button.style.opacity = "";
  button.animate([{ "--glass-opacity": 0 }, { "--glass-opacity": 1 }], {
    duration: FADE * 1000,
    easing: "ease-out"
  });
}

// Fades `part` from `from` to `to` over `duration` seconds, and holds it
// there, unless `hold` is false.
function fade(part: HTMLElement, from: number, to: number, duration: number, hold = true) {
  return part.animate([{ opacity: from }, { opacity: to }], {
    duration: duration * 1000,
    easing: "ease-out",
    fill: hold ? "forwards" : "none"
  }).finished;
}
