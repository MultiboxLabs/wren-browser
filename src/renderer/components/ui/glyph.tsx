// Icons drawn in lines, Lucide's and Wren's own (components/icons/icons.tsx),
// at the weight the system draws its symbols: one weight for every icon of a
// size, so that icons side by side never differ in weight by accident. Draw
// a Lucide icon with Glyph, or with glyphStroke where something else draws
// it, as Button does.

import type { ComponentType, SVGProps } from "react";

type SvgProps = Omit<SVGProps<SVGSVGElement>, "strokeWidth" | "ref">;

/** An icon drawn in the text colour: a Lucide icon, or one of Wren's own, which keep their own weight. */
export type Icon = ComponentType<{ size?: number; strokeWidth?: number } & SvgProps>;

/**
 * How heavy an icon is beside the rest, as the system weights its symbols:
 * regular for almost every one; medium for one that must read at a glance
 * or over colour, as the omnibox's search does; bold for a mark inside a
 * small control, as a checkbox's check; light for a large one that stands
 * alone, as an empty list's.
 */
export type GlyphWeight = "light" | "regular" | "medium" | "bold";

const WEIGHTS: Record<GlyphWeight, number> = { light: 0.8, regular: 1, medium: 1.2, bold: 1.4 };

/**
 * The `strokeWidth` a Lucide icon `size` points wide takes, in its 24-unit
 * box, for `weight`. At regular, its lines are 1.5pt at 17pt, as Wren's own
 * toolbar icons are, and a little heavier for their size as the icon gets
 * smaller, as the system draws its symbols, so that a small one never thins
 * away.
 */
export function glyphStroke(size: number, weight: GlyphWeight = "regular") {
  const thickness = 1.5 * (size / 17) ** 0.75 * WEIGHTS[weight];
  return (thickness * 24) / size;
}

/** `icon`, `size` points wide, at `weight`. Its other props are its <svg>'s. */
export function Glyph({
  icon: Drawn,
  size,
  weight,
  ...props
}: { icon: Icon; size: number; weight?: GlyphWeight } & SvgProps) {
  return <Drawn size={size} strokeWidth={glyphStroke(size, weight)} {...props} />;
}
