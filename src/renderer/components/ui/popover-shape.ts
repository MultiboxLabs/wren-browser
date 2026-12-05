// The unified silhouette of a popover and its arrow: one clockwise SVG path
// for the continuous inner and outer rims, plus the non-overlapping arrow cap
// outside the rounded body so the body stays a plain uniformly-rounded
// rectangle eligible for Wren Runtime's native Core Animation backdrop blur.

export type PopoverSide = "top" | "right" | "bottom" | "left";

/** The arrow's base width and height, in points. */
export const ARROW = { width: 30, height: 10 } as const;

/** Margin around the popover's box inside the shape layer so the arrow and outer stroke stay at positive coordinates. */
export const SHAPE_PAD = 12;

const n = (value: number) => Number(value.toFixed(2));

export type PopoverArrow = {
  /** Which side of the trigger the popover opens on (the arrow sits on the opposite edge). */
  side: PopoverSide;
  /** Center of the arrow along that edge, in points from the box's top or left. */
  center: number;
};

export type PopoverPaths = {
  /** Full clockwise silhouette of body and arrow for the continuous rim. */
  outline: string;
  /** Just the arrow protruding outside the body edge, with zero overlap over the body. */
  cap: string | null;
};

// One arrow along an edge starting at `(ox, oy)` (the arrow's midpoint on the
// edge), with unit edge tangent `(tx, ty)` in clockwise order and unit outward
// normal `(nx, ny)`: generous concave base fillets, short 45-degree flanks,
// and a soft 4pt-radius apex reaching 10pt.
function beak(ox: number, oy: number, tx: number, ty: number, nx: number, ny: number) {
  const pt = (along: number, out: number) => `${n(ox + tx * along + nx * out)} ${n(oy + ty * along + ny * out)}`;
  const start = pt(-14.6, 0);
  const curve = [
    `Q${pt(-12, 0)} ${pt(-9, 3)}`,
    `L${pt(-4, 8)}`,
    `Q${pt(0, 12)} ${pt(4, 8)}`,
    `L${pt(9, 3)}`,
    `Q${pt(12, 0)} ${pt(14.6, 0)}`
  ];
  return {
    segment: [`L${start}`, ...curve],
    cap: `M${start} ${curve.join(" ")} Z`
  };
}

/**
 * Computes the continuous body+arrow outline and the non-overlapping arrow cap
 * for a popover of size `w` x `h` with uniform corner `radius`, offset by
 * `SHAPE_PAD` on both axes.
 */
export function popoverPaths(w: number, h: number, radius: number, arrow: PopoverArrow | null): PopoverPaths {
  const x0 = SHAPE_PAD;
  const y0 = SHAPE_PAD;
  const x1 = SHAPE_PAD + w;
  const y1 = SHAPE_PAD + h;
  // Corners stay uniform so the body's rounded rect matches the rim and keeps
  // native Core Animation backdrop blur active.
  const r = Math.min(radius, w / 2, h / 2);

  const half = ARROW.width / 2;
  let placed: PopoverArrow | null = null;
  if (arrow) {
    const edge = arrow.side === "left" || arrow.side === "right" ? h : w;
    if (edge >= 2 * (r + half)) {
      const center = Math.min(edge - r - half, Math.max(r + half, arrow.center));
      placed = { side: arrow.side, center };
    }
  }

  const parts: string[] = [`M${n(x0 + r)} ${n(y0)}`];
  let cap: string | null = null;
  const addBeak = (ox: number, oy: number, tx: number, ty: number, nx: number, ny: number) => {
    const built = beak(ox, oy, tx, ty, nx, ny);
    parts.push(...built.segment);
    cap = built.cap;
  };

  // Top edge (left to right). Arrow protrudes upward when popover is below trigger.
  if (placed?.side === "bottom") addBeak(x0 + placed.center, y0, 1, 0, 0, -1);
  parts.push(`L${n(x1 - r)} ${n(y0)}`, `A${n(r)} ${n(r)} 0 0 1 ${n(x1)} ${n(y0 + r)}`);

  // Right edge (top to bottom). Arrow protrudes right when popover is left of trigger.
  if (placed?.side === "left") addBeak(x1, y0 + placed.center, 0, 1, 1, 0);
  parts.push(`L${n(x1)} ${n(y1 - r)}`, `A${n(r)} ${n(r)} 0 0 1 ${n(x1 - r)} ${n(y1)}`);

  // Bottom edge (right to left). Arrow protrudes downward when popover is above trigger.
  if (placed?.side === "top") addBeak(x0 + placed.center, y1, -1, 0, 0, 1);
  parts.push(`L${n(x0 + r)} ${n(y1)}`, `A${n(r)} ${n(r)} 0 0 1 ${n(x0)} ${n(y1 - r)}`);

  // Left edge (bottom to top). Arrow protrudes left when popover is right of trigger.
  if (placed?.side === "right") addBeak(x0, y0 + placed.center, 0, -1, -1, 0);
  parts.push(`L${n(x0)} ${n(y0 + r)}`, `A${n(r)} ${n(r)} 0 0 1 ${n(x0 + r)} ${n(y0)}`, "Z");

  return { outline: parts.join(" "), cap };
}
