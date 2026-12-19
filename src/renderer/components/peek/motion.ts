// Peek owns the buttons, but tab-view.tsx owns the live card and the
// shared canvas. Hide the live page while the canvas bends towards or
// away from the link. On entry the canvas shows the card's colour until
// it lands. On close it keeps drawing the last capture after unmount.
// During expansion a stationary capture covers the page as it resizes.

import { Genie, type Shadow } from "./genie";
import { type Card, FADE_DURATION, flatFrame, linkAt, type Travel, travelOf } from "./bend";
import { cssEase, EASE_DRAWER, prefersReducedMotion } from "@/utils/motion";
import { clamp, mix, remaining, sample, settling } from "@/utils/spring";

/** The live slot, its shared canvas, the controls and the tabs behind it. */
export type PeekParts = {
  card: HTMLElement;
  canvas: HTMLCanvasElement;
  buttons: HTMLElement[];
  glass: boolean;
  behind: HTMLElement[];
};

/** Full-size captures for closing and expanding stay inside Wren's UI, even on pages that forbid screenshots. */
export const PICTURE: WrenViewCaptureOptions = { ignorePolicy: true };

// Cap elapsed time per frame so a busy page can't skip most of the bend.
const LONGEST_FRAME = 1 / 30;
// Seconds to reveal the live page once the card lands.
const REVEAL = 0.1;
// Keep the inner edge until the end of expansion. It can be the only
// visible sign of the frame growing over a similarly dark page.
const EXPAND = { duration: 0.17, ease: cssEase(EASE_DRAWER), edgeFadesAt: 0.85 };
// A transform or opacity on a glass button drops its glass. Scale it
// with --glass-scale and fade only its glyph (button-glass.css).
const BUTTON = { from: 0.4, response: 0.32, damping: 0.7, stagger: 0.05, fade: 0.14 };

// The renderer lives as long as the canvas's WebGL context.
const genies = new WeakMap<HTMLCanvasElement, Genie | null>();
// A dismissal can interrupt an entrance at the last frame drawn. The
// canvas outlives both cards when one Peek replaces another.
type Drawing = {
  parts: PeekParts;
  phase: "enter" | "reveal" | "close";
  open: number;
  stop: () => void;
};
const drawing = new WeakMap<HTMLCanvasElement, Drawing>();
// What puts each expanding card and the tabs behind it back as they were.
const restoring = new WeakMap<HTMLElement, () => void>();

/** Open from the pointer or the card's centre, then reveal the live page. */
export async function enterPeek(parts: PeekParts, from: [number, number] | null) {
  stop(parts);
  const genie = prefersReducedMotion() ? null : genieOf(parts.canvas);
  if (!genie) {
    fade(parts.card, 0, 1);
    for (const button of parts.buttons) {
      if (parts.glass) fadeGlyph(button);
      else fade(button, 0, 1);
    }
    return;
  }
  for (const button of parts.buttons) button.style.opacity = "0";
  genie.show(null, colourOf(parts.card));
  if (!(await travel(parts, genie, from, "enter"))) return;

  const pop = parts.glass ? popInGlass : popIn;
  parts.buttons.forEach((button, index) => pop(button, index * BUTTON.stagger));
  const { canvas } = parts;
  const reveal = canvas.animate([{ opacity: 1 }, { opacity: 0 }], {
    duration: REVEAL * 1000,
    easing: "ease-out",
    fill: "forwards"
  });
  // Clear the solid card before releasing the animation's final opacity.
  const clear = () => {
    drawing.delete(canvas);
    genie.clear();
    reveal.cancel();
  };
  const current: Drawing = { parts, phase: "reveal", open: 1, stop: clear };
  drawing.set(canvas, current);
  await finished(reveal);
  if (drawing.get(canvas) === current) clear();
}

/** Close from the last visible frame. Release the capture as soon as WebGL has copied it. */
export async function closePeek(parts: PeekParts, from: [number, number] | null, picture: ImageBitmap | null) {
  const current = drawing.get(parts.canvas);
  const entering = current?.parts.card === parts.card ? current : undefined;
  const start = entering?.phase === "enter" ? entering.open : 1;
  let genie: Genie | null;
  try {
    // Freeze the visible mix before cancelling the reveal. Otherwise the
    // whole captured page flashes into view on the first closing frame.
    const cover = entering?.phase === "reveal" ? Number(getComputedStyle(parts.canvas).opacity) : 0;
    stop(parts);
    for (const button of parts.buttons) button.style.opacity = "0";
    genie = genieOf(parts.canvas);
    genie?.show(start < 1 ? null : picture, colourOf(parts.card), cover);
  } finally {
    picture?.close();
  }
  if (!genie) {
    await finished(fade(parts.card, 1, 0));
    return;
  }
  await travel(parts, genie, from, prefersReducedMotion() ? "fade" : { closeFrom: start });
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
    const brightening = brighten(FADE_DURATION, "ease-out");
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

/** On unmount, let a closing card or a new Peek keep using the shared canvas. */
export function stop(parts: PeekParts, { keepClosing = false } = {}) {
  const { canvas, card, buttons } = parts;
  const current = drawing.get(canvas);
  const keepDrawing = keepClosing && current && (current.phase === "close" || current.parts.card !== card);
  if (!keepDrawing) {
    if (current) current.stop();
    else genies.get(canvas)?.clear();
  }
  restoring.get(card)?.();
  restoring.delete(card);
  for (const part of [card, ...buttons]) {
    for (const animation of part.getAnimations()) animation.cancel();
    part.style.opacity = "";
  }
}

// The canvas shares the card's box. A Peek opened without a pointer
// starts at the card's centre.
function travel(parts: PeekParts, genie: Genie, from: [number, number] | null, motion: Travel): Promise<boolean> {
  const { card, canvas, behind } = parts;
  const box = canvas.getBoundingClientRect();
  const face = faceOf(card) ?? card;
  const rest: Card = {
    left: card.offsetLeft,
    top: card.offsetTop,
    width: card.offsetWidth,
    height: card.offsetHeight,
    corner: cornerOf(face)
  };
  const x = from ? from[0] - box.left : rest.left + rest.width / 2;
  const y = from ? from[1] - box.top : rest.top + rest.height / 2;
  const { duration, at } = travelOf(rest, linkAt(box, x, y), motion);
  const closing = motion !== "enter";
  const edge = edgeOf();
  const shadow = shadowOf(face);

  card.style.opacity = "0";
  if (duration === 0) {
    genie.clear();
    return Promise.resolve(true);
  }

  const first = at(0);
  genie.draw(box, rest, first, edge, shadow);
  return new Promise((resolve) => {
    let last: number | null = null;
    let elapsed = 0;
    let request = 0;
    const end = (completed: boolean) => {
      cancelAnimationFrame(request);
      drawing.delete(canvas);
      // On landing the live card takes over the shadow immediately.
      // The canvas stays above it until enterPeek fades it away.
      if (completed && !closing) genie.draw(box, rest, at(duration), edge);
      else genie.clear();
      if (!completed || !closing) card.style.opacity = "";
      resolve(completed);
    };
    const current: Drawing = { parts, stop: () => end(false), phase: closing ? "close" : "enter", open: first.open };
    drawing.set(canvas, current);

    // Start the clock on the first animation frame. The initial position
    // is already drawn, even if opening the page kept the renderer busy.
    const step = (now: number) => {
      if (closing && behind.some((tab) => !tab.isConnected)) return end(false);
      if (last !== null) {
        elapsed += Math.min((now - last) / 1000, LONGEST_FRAME);
        if (elapsed >= duration) return end(true);
        const frame = at(elapsed);
        current.open = frame.open;
        genie.draw(box, rest, frame, edge, shadow);
      }
      last = now;
      request = requestAnimationFrame(step);
    };
    request = requestAnimationFrame(step);
  });
}

// Hold the old page in place until the expanded one has drawn at its new size.
function coverPage(parts: PeekParts, face: HTMLElement, page: HTMLElement, picture: ImageBitmap | null) {
  try {
    const genie = picture ? genieOf(parts.canvas) : null;
    if (!genie) return null;
    const { card, canvas } = parts;
    const shown: Card = {
      left: card.offsetLeft,
      top: card.offsetTop + page.offsetTop,
      width: page.offsetWidth,
      height: page.offsetHeight,
      corner: cornerOf(face)
    };
    genie.show(picture, colourOf(card));
    genie.draw(canvas.getBoundingClientRect(), shown, flatFrame(shown), edgeOf());
    return genie;
  } finally {
    picture?.close();
  }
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

// A lost context invalidates the mesh and programs. Restore the live UI
// straight away and use the fade until the canvas can draw again.
function genieOf(canvas: HTMLCanvasElement): Genie | null {
  const cached = genies.get(canvas);
  if (cached !== undefined) return cached;
  const genie = Genie.of(canvas);
  genies.set(canvas, genie);
  if (!genie) return null;

  canvas.addEventListener(
    "webglcontextlost",
    (event) => {
      event.preventDefault();
      genies.set(canvas, null);
      const current = drawing.get(canvas);
      if (current) stop(current.parts);
      canvas.addEventListener("webglcontextrestored", () => genies.delete(canvas), { once: true });
    },
    { once: true }
  );
  return genie;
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
    duration: FADE_DURATION * 1000,
    easing: "ease-out"
  });
}

// Leave the card hidden after a fallback exit until its slot is removed.
function fade(part: HTMLElement, from: number, to: number) {
  return part.animate([{ opacity: from }, { opacity: to }], {
    duration: FADE_DURATION * 1000,
    easing: "ease-out",
    fill: to === 0 ? "forwards" : "none"
  });
}

// Stopping a Peek cancels its animations and rejects their finished promises.
function finished(animation: Animation) {
  return animation.finished.catch(() => {});
}
