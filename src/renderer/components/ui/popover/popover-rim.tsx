// The lines along an arrowed popover's outline: a dark one round it and a
// light rim inside. popover.mac.css has their colours and widths.
//
// They are drawn on a canvas, not as an SVG: Chromium smooths an SVG path's
// edge in a few coarse steps, which beads a line this thin round a corner. A
// canvas can be drawn larger than it shows, whatever size the popover grows
// from, so that each pixel is the average of several.

import { useLayoutEffect, useRef } from "react";
import { popoverLight, type PopoverShape } from "./popover-shape";

// The light on the rim, in lines one over another along the outline: how far
// in each reaches, in points, and how much of the light it has. Together they
// are brightest at the edge and fade inwards.
const LIGHT_LINES = [
  { reach: 5, share: 0.03 },
  { reach: 3.5, share: 0.04 },
  { reach: 2.5, share: 0.06 },
  { reach: 1.5, share: 0.12 },
  { reach: 1, share: 0.33 },
  { reach: 0.5, share: 0.44 }
] as const;

// How many times its size on the screen the canvas is drawn at. No more than
// twice: scaling it down, the compositor averages only the nearest four pixels.
const OVERSAMPLE = 2;
// The room the canvas has round the popover for the dark line, in points.
const PAD = 4;

/**
 * Draws the dark line strictly outside the silhouette and the light rim
 * strictly inside it, so neither softens the other. The rim is even all round,
 * and lit where the outline faces up or down, as the system's is.
 */
export function PopoverRim({ shape }: { shape: PopoverShape }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    return drawAndFollow(() => drawLines(canvas, shape));
  }, [shape]);
  return (
    <canvas
      ref={canvasRef}
      aria-hidden
      className="pointer-events-none absolute"
      style={{ left: -PAD, top: -PAD, width: shape.w + PAD * 2, height: shape.h + PAD * 2 }}
    />
  );
}

// Calls `draw` now, and again whenever what it reads changes, as a canvas does
// not follow its styles: the system's appearance and accessibility settings,
// which the colours go by, and the display's scale. Answers what ends it. The
// page's scheme is up to date by then, as boot.tsx listened for it first.
function drawAndFollow(draw: () => void): () => void {
  let listening = new AbortController();
  const follow = () => {
    draw();
    // Afresh each time, as the scale is listened for by its value.
    listening.abort();
    listening = new AbortController();
    for (const query of [
      "(prefers-color-scheme: dark)",
      "(prefers-contrast: more)",
      "(prefers-reduced-transparency: reduce)",
      `(resolution: ${devicePixelRatio}dppx)`
    ]) {
      matchMedia(query).addEventListener("change", follow, { signal: listening.signal });
    }
  };
  follow();
  return () => listening.abort();
}

function drawLines(canvas: HTMLCanvasElement, shape: PopoverShape) {
  const { w: width, h: height, outline } = shape;
  const context = canvas.getContext("2d")!;
  const scale = devicePixelRatio * OVERSAMPLE;
  // Setting its size clears it too.
  canvas.width = Math.round((width + PAD * 2) * scale);
  canvas.height = Math.round((height + PAD * 2) * scale);
  context.scale(scale, scale);
  context.translate(PAD, PAD);

  const style = getComputedStyle(canvas);
  const token = (name: string) => style.getPropertyValue(name).trim();
  const path = new Path2D(outline);

  // The dark line, less its half inside the outline.
  context.strokeStyle = token("--surface-edge");
  context.lineWidth = parseFloat(token("--popover-edge-width"));
  context.stroke(path);
  context.globalCompositeOperation = "destination-out";
  context.fill(path);

  // The rim, whose lines lose their half outside it.
  context.globalCompositeOperation = "source-over";
  context.clip(path);
  context.strokeStyle = token("--popover-rim");
  context.lineWidth = parseFloat(token("--popover-rim-width"));
  context.stroke(path);
  const lit = context.createLinearGradient(0, 0, 0, height);
  for (const { y, light } of popoverLight(shape)) {
    lit.addColorStop(y / height, `color-mix(in srgb, ${token("--popover-rim-lit")} ${light * 100}%, transparent)`);
  }
  context.strokeStyle = lit;
  for (const { reach, share } of LIGHT_LINES) {
    context.globalAlpha = share;
    context.lineWidth = reach * 2;
    context.stroke(path);
  }
}
