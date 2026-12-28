// The silhouette of a popover and its arrow, one clockwise path in the box's
// own coordinates. It is the box's `border-shape`, which its fill, blur and
// shadow follow, and what its lines are drawn along (popover-rim.tsx). The
// corners and the arrow are as measured from an NSPopover.

export type PopoverSide = "top" | "right" | "bottom" | "left";

/**
 * A popover's box, its arrow in it, its corners and its outline there. `arrow`
 * is the side of the trigger it opens on, whose opposite edge has the arrow, or
 * null with none.
 */
export type PopoverShape = { w: number; h: number; radius: number; arrow: PopoverSide | null; outline: string };

/** The arrow's base width and height, in points. The box is this much taller, or wider, to hold it. */
export const ARROW = { width: 32, height: 11 } as const;
// How far its tip reaches: a whole point of room keeps the body's edge on a
// pixel, on a display of any scale.
const TIP = 10.5;

const n = (value: number) => Number(value.toFixed(2));

/** A point, or a direction. */
type Vec = readonly [x: number, y: number];

// One arrow along an edge, whose middle is at `o` there, with the edge's unit
// tangent `t` in clockwise order and its unit outward normal `u`: wide
// fillets, flanks of about 45 degrees and a round tip.
function beak(o: Vec, t: Vec, u: Vec): string[] {
  const pt = (along: number, out: number) =>
    `${n(o[0] + t[0] * along + u[0] * out)} ${n(o[1] + t[1] * along + u[1] * out)}`;
  return [
    `L${pt(-15.8, 0)}`,
    `C${pt(-13.2, 0)} ${pt(-11.25, 1.35)} ${pt(-9.9, 2.7)}`,
    `L${pt(-3.8, 8.9)}`,
    `C${pt(-2.8, 9.9)} ${pt(-1.7, TIP)} ${pt(0, TIP)}`,
    `C${pt(1.7, TIP)} ${pt(2.8, 9.9)} ${pt(3.8, 8.9)}`,
    `L${pt(9.9, 2.7)}`,
    `C${pt(11.25, 1.35)} ${pt(13.2, 0)} ${pt(15.8, 0)}`
  ];
}

// How far from a corner its curve starts, in radii: it bends in by degrees, as
// the system's continuous corners do, where a circle's arc would start at
// once and show where. With less room it starts later, down to `least`.
const RUN = { full: 1.5287, least: 1.0885 } as const;

// The corner at `c`, of radius `r`, reached along `a` and left along `b`, each
// a unit direction away from it, its curve `before` and `after` long on them.
function corner(c: Vec, r: number, a: Vec, b: Vec, before: number, after: number): string[] {
  const pt = (u: number, v: number) => `${n(c[0] + a[0] * u + b[0] * v)} ${n(c[1] + a[1] * u + b[1] * v)}`;
  const at = (u: number, v: number) => pt(u * r, v * r);
  return [
    `L${pt(before, 0)}`,
    `C${at(RUN.least, 0)} ${at(0.8684, 0)} ${at(0.6315, 0.0749)}`,
    `C${at(0.3728, 0.1691)} ${at(0.1691, 0.3728)} ${at(0.0749, 0.6315)}`,
    `C${at(0, 0.8684)} ${at(0, RUN.least)} ${pt(0, after)}`
  ];
}

const RIGHT: Vec = [1, 0];
const DOWN: Vec = [0, 1];
const LEFT: Vec = [-1, 0];
const UP: Vec = [0, -1];

/**
 * The shape of a popover whose body, less its arrow, is `width` by `height`,
 * with corners of `radius`. It opens on `side` of its trigger, whose middle is
 * at `center` along the edge by it, from the body's top or left, or null out of
 * its reach. The arrow points there, or is left out, and takes no room, where
 * it would run into a corner.
 */
export function popoverShape(
  width: number,
  height: number,
  radius: number,
  side: PopoverSide,
  center: number | null
): PopoverShape {
  const r = Math.min(radius, width / 2 / RUN.least, height / 2 / RUN.least);
  const across = side === "left" || side === "right";
  const least = r * RUN.least + ARROW.width / 2;
  const at = center !== null && center >= least && center <= (across ? height : width) - least ? center : null;
  const arrowed = at === null ? null : side;

  // The body, in the box.
  const x0 = arrowed === "right" ? ARROW.height : 0;
  const y0 = arrowed === "bottom" ? ARROW.height : 0;
  const x1 = x0 + width;
  const y1 = y0 + height;

  // How long the curves at an edge's two ends are, top or left first: up to
  // its middle, or to the arrow on it.
  const runs = (length: number, on: PopoverSide): [number, number] => {
    const run = (room: number) => Math.min(RUN.full * r, room);
    return at !== null && side === on
      ? [run(at - ARROW.width / 2), run(length - at - ARROW.width / 2)]
      : [run(length / 2), run(length / 2)];
  };
  const top = runs(x1 - x0, "bottom");
  const right = runs(y1 - y0, "left");
  const bottom = runs(x1 - x0, "top");
  const left = runs(y1 - y0, "right");
  const arrow = (on: PopoverSide, draw: (at: number) => string[]) => (at !== null && side === on ? draw(at) : []);

  const outline = [
    `M${n(x0 + top[0])} ${n(y0)}`,
    ...arrow("bottom", (at) => beak([at, y0], RIGHT, UP)),
    ...corner([x1, y0], r, LEFT, DOWN, top[1], right[0]),
    ...arrow("left", (at) => beak([x1, at], DOWN, RIGHT)),
    ...corner([x1, y1], r, UP, LEFT, right[1], bottom[1]),
    ...arrow("top", (at) => beak([at, y1], LEFT, DOWN)),
    ...corner([x0, y1], r, RIGHT, UP, bottom[0], left[1]),
    ...arrow("right", (at) => beak([x0, at], UP, LEFT)),
    ...corner([x0, y0], r, DOWN, RIGHT, left[0], top[0]),
    "Z"
  ].join(" ");
  const room = arrowed === null ? 0 : ARROW.height;
  return { w: across ? width + room : width, h: across ? height : height + room, radius, arrow: arrowed, outline };
}

/** How much of a light a rim has at `y` down the box, from 0 to 1. */
export type Light = { y: number; light: number };

// How the light on a rim fades as a corner turns from it, by how far down the
// corner that is, in radii: little is left halfway round.
const FADE = [
  [0, 1],
  [0.045, 0.8],
  [0.115, 0.5],
  [0.19, 0.35],
  [0.28, 0.24],
  [0.42, 0.1],
  [0.6, 0]
] as const;
// How much of it an arrow's flanks have, between its tip and its base.
const FLANK = 0.3;

/**
 * The light on the rim of a popover's outline, down its box: full where
 * the outline faces up or down, and gone where it faces sideways. All of a
 * height in the outline faces much the same way, so it goes by height alone.
 */
export function popoverLight({ h, radius, arrow }: Pick<PopoverShape, "h" | "radius" | "arrow">): Light[] {
  const y0 = arrow === "bottom" ? ARROW.height : 0;
  const y1 = arrow === "top" ? h - ARROW.height : h;
  const r = Math.min(radius, (y1 - y0) / 2 / RUN.least);
  // From the tip to the base of an arrow that points up; one that points down
  // mirrors it.
  const tip = [
    { y: ARROW.height - TIP, light: 1 },
    { y: ARROW.height - TIP + 1.6, light: FLANK },
    { y: ARROW.height - 2.7, light: FLANK }
  ];
  return [
    ...(arrow === "bottom" ? tip : []),
    ...FADE.map(([down, light]) => ({ y: y0 + down * r, light })),
    ...FADE.map(([up, light]) => ({ y: y1 - up * r, light })).reverse(),
    ...(arrow === "top" ? tip.map(({ y, light }) => ({ y: h - y, light })).reverse() : [])
  ];
}
