// The silhouette of a popover and its arrow, one clockwise path in the box's
// own coordinates. It is the box's `border-shape`, which its fill, blur and
// shadow follow, and what its rims are drawn along (popover.tsx).

export type PopoverSide = "top" | "right" | "bottom" | "left";

/** The arrow's base width and height, in points. The box is this much taller, or wider, to hold it. */
export const ARROW = { width: 30, height: 10 } as const;

const n = (value: number) => Number(value.toFixed(2));

// One arrow along an edge starting at `(ox, oy)` (the arrow's midpoint on the
// edge), with unit edge tangent `(tx, ty)` in clockwise order and unit outward
// normal `(nx, ny)`: generous concave base fillets, short 45-degree flanks,
// and a soft 4pt-radius apex reaching 10pt.
function beak(ox: number, oy: number, tx: number, ty: number, nx: number, ny: number): string[] {
  const pt = (along: number, out: number) => `${n(ox + tx * along + nx * out)} ${n(oy + ty * along + ny * out)}`;
  return [
    `L${pt(-14.6, 0)}`,
    `Q${pt(-12, 0)} ${pt(-9, 3)}`,
    `L${pt(-4, 8)}`,
    `Q${pt(0, 12)} ${pt(4, 8)}`,
    `L${pt(9, 3)}`,
    `Q${pt(12, 0)} ${pt(14.6, 0)}`
  ];
}

/**
 * The outline of a popover whose box, the arrow in it, is `w` by `h`, with
 * corners of `radius`. It opens on `side` of its trigger, so its arrow is on
 * the opposite edge, its middle at `center` along it, from the box's top or
 * left. No arrow is drawn for a `center` of null, or on an edge too short for
 * it, and its room is left empty.
 */
export function popoverOutline(w: number, h: number, radius: number, side: PopoverSide, center: number | null): string {
  // The body, which is the box less the arrow's room.
  const x0 = side === "right" ? ARROW.height : 0;
  const y0 = side === "bottom" ? ARROW.height : 0;
  const x1 = side === "left" ? w - ARROW.height : w;
  const y1 = side === "top" ? h - ARROW.height : h;
  const r = Math.min(radius, (x1 - x0) / 2, (y1 - y0) / 2);

  // Off the corners, where it would hang off the curve.
  const least = r + ARROW.width / 2;
  const edge = side === "left" || side === "right" ? h : w;
  const at = center === null || edge < 2 * least ? null : Math.min(edge - least, Math.max(least, center));
  const arrow = (on: PopoverSide, draw: (at: number) => string[]) => (at !== null && side === on ? draw(at) : []);

  return [
    `M${n(x0 + r)} ${n(y0)}`,
    // The top edge, left to right.
    ...arrow("bottom", (at) => beak(at, y0, 1, 0, 0, -1)),
    `L${n(x1 - r)} ${n(y0)}`,
    `A${n(r)} ${n(r)} 0 0 1 ${n(x1)} ${n(y0 + r)}`,
    // The right edge, top to bottom.
    ...arrow("left", (at) => beak(x1, at, 0, 1, 1, 0)),
    `L${n(x1)} ${n(y1 - r)}`,
    `A${n(r)} ${n(r)} 0 0 1 ${n(x1 - r)} ${n(y1)}`,
    // The bottom edge, right to left.
    ...arrow("top", (at) => beak(at, y1, -1, 0, 0, 1)),
    `L${n(x0 + r)} ${n(y1)}`,
    `A${n(r)} ${n(r)} 0 0 1 ${n(x0)} ${n(y1 - r)}`,
    // The left edge, bottom to top.
    ...arrow("right", (at) => beak(x0, at, 0, -1, -1, 0)),
    `L${n(x0)} ${n(y0 + r)}`,
    `A${n(r)} ${n(r)} 0 0 1 ${n(x0 + r)} ${n(y0)}`,
    "Z"
  ].join(" ");
}
