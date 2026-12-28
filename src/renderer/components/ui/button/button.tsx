// A button, as the window's controls are: borderless in a toolbar, filled
// in a grid, raised on a popover, or glass over a page. It scales down on
// press, unless a glass group scales the whole row or it is glass, which
// scales by its own rules (button-glass.css). It stays pressed while its
// menu or popover is open and dims while disabled.

import { type HTMLMotionProps, motion } from "motion/react";
import {
  isValidElement,
  type ReactElement,
  type ReactNode,
  type Ref,
  useContext,
  useImperativeHandle,
  useLayoutEffect,
  useRef
} from "react";
import { InGlassGroup } from "./button-group";
import { press } from "@/utils/press";
import { restingBox } from "./resting-box";
import { Tooltip, type TooltipSide } from "@/components/ui/tooltip/tooltip";
import { cn } from "@/utils/cn";
import { drawsGlass } from "@/utils/glass";
import { glyphStroke, type Icon } from "@/components/ui/glyph";

/** A Lucide icon, or one drawn the same way (in currentColor, sized by `size`). */

/**
 * How it stands on what is around it: `plain`, a fill only under the
 * pointer (a toolbar's); `quiet`, as plain with a fainter fill, for a row of
 * large buttons side by side, such as the sidebar footer's, where plain's
 * would stand out as a block; `filled`, a fill of its own (the favourites);
 * `raised`, a bezel standing on a popover; `prominent`, the space's colour,
 * for the default button of a dialog; `bright`, white, for what a card on
 * the window asks to be done; `solid`, near black (near white in dark), for
 * the one thing a page in a tab asks, where colour is the page's own;
 * `overlay`, for a control over a darkened page, which grows under the
 * pointer: Liquid Glass, tinted under it (button-glass.css), or, where Wren
 * Runtime draws none (`drawsGlass`), a peek's colour under its page, white in
 * light and a dark grey in dark with the system; `bare`, no fill at all, its
 * text dim and brightening under the pointer, for a small action set in a
 * line, such as the one on the list's separator.
 */
export type ButtonVariant =
  "plain" | "quiet" | "filled" | "raised" | "prominent" | "bright" | "solid" | "overlay" | "bare";

/**
 * Its size and corners: `square`, a toolbar's 28 points; `small`, 22 points,
 * for one on a row; `text`, as tall as `square`, as wide as its text;
 * `large`, a dialog's, 36 points tall and as round as a text field;
 * `inline`, its text alone, on a line of other text; `row`, across a list,
 * from its start, which sets its height; `tile`, the cell of a grid, which
 * sets its size; or `none`, laid out wholly by `className`.
 */
export type ButtonShape = "square" | "small" | "text" | "large" | "inline" | "row" | "tile" | "none";

type ButtonProps = Omit<HTMLMotionProps<"button">, "children"> & {
  variant?: ButtonVariant;
  /** `square` without text, `text` with it. */
  shape?: ButtonShape;
  /** An Icon, or an element that draws its own (one animating between two). */
  icon?: Icon | ReactElement;
  /** The size `icon` is drawn at, when it is an Icon. */
  iconSize?: number;
  /**
   * The icon's tone: the variant's (`plain` and `quiet` dim, as a toolbar's;
   * `bare` its text's, drawn solid and faded whole; `prominent`, `bright`,
   * `solid` and `overlay` their text's; the rest full), or the text's
   * colour, for a coloured button.
   */
  iconTone?: "dim" | "full" | "inherit";
  /** Its tooltip; and its name, unless its text names it. */
  label?: string;
  /** False keeps `label` as its name only, with no tooltip: for what shows its name beside it. */
  tooltip?: boolean;
  /** The side its tooltip shows on: below it, or to its right, for one in a column. */
  tooltipSide?: TooltipSide;
  /**
   * What it opens is open, or it is on. A Radix trigger (a menu's, a
   * popover's) shows as pressed while open by itself.
   */
  pressed?: boolean;
  /** How far it scales while pressed; the shape's by default. A glass one's is its own. */
  scale?: number;
  children?: ReactNode;
};

// Each variant's fills: at rest, with its hover and press, and while open
// (a Radix trigger's data-state); and while pressed. The hover and press
// are not taken while open, so the open fill stays under the pointer.
const variants: Record<ButtonVariant, { off: string; on: string }> = {
  plain: {
    off: "enabled:not-data-[state=open]:hover:bg-hover enabled:not-data-[state=open]:active:bg-pressed data-[state=open]:bg-pressed",
    on: "bg-pressed"
  },
  quiet: {
    off: "enabled:not-data-[state=open]:hover:bg-fill enabled:not-data-[state=open]:active:bg-hover data-[state=open]:bg-hover",
    on: "bg-hover"
  },
  // Its fill is --button-fill, for what in it draws the fill in its place:
  // a split favourite's halves, a gap between them. It reads --fill and not
  // --color-fill, which has the window's light or dark: a favourite of the
  // space beside the window's has its own (space-colours.tsx).
  // Open, it takes the press's fill, as a plain button does: the selected
  // fill is white in a light space, and glares beside the menu it opened.
  filled: {
    off: "bg-(--button-fill) [--button-fill:var(--fill)] enabled:not-data-[state=open]:hover:[--button-fill:var(--hover)] enabled:not-data-[state=open]:active:[--button-fill:var(--pressed)] data-[state=open]:[--button-fill:var(--pressed)]",
    on: "bg-(--button-fill) [--button-fill:var(--selected)]"
  },
  raised: {
    off: "bg-raised shadow-raised enabled:not-data-[state=open]:hover:bg-raised-hover enabled:not-data-[state=open]:active:bg-raised-pressed data-[state=open]:bg-raised-pressed",
    on: "bg-raised-pressed shadow-raised"
  },
  // Pressed, it darkens, as a native default button does. Disabled, it
  // fades but keeps its colour: grey, it would pass for the Cancel beside it.
  prominent: {
    off: "bg-prominent text-white shadow-raised enabled:active:brightness-90 disabled:text-white disabled:opacity-45",
    on: "bg-prominent text-white shadow-raised brightness-90"
  },
  // White, in light and dark, with its text in the space's colour: on a card
  // drawn on the window, a fill of the space's colour would sit too close to
  // the window's.
  bright: {
    off: "bg-white text-bright-fg shadow-[0_1px_2px_rgb(0_0_0/0.15),0_0_0_0.5px_rgb(0_0_0/0.06)] enabled:active:brightness-95 disabled:text-bright-fg disabled:opacity-45",
    on: "bg-white text-bright-fg shadow-[0_1px_2px_rgb(0_0_0/0.15),0_0_0_0.5px_rgb(0_0_0/0.06)] brightness-95"
  },
  // Flat, with a hairline of light along its top and no glow: a page's
  // colour is its own, and the button stays out of it.
  solid: {
    off: "bg-solid text-solid-fg shadow-[inset_0_1px_0_rgb(255_255_255/0.12)] enabled:active:brightness-90 disabled:text-solid-fg disabled:opacity-45",
    on: "bg-solid text-solid-fg shadow-[inset_0_1px_0_rgb(255_255_255/0.12)] brightness-90"
  },
  // Its glyph is light or dark with the system.
  overlay: drawsGlass
    ? // Its fill is its own element (`button-glass-fill`), which grows in
      // place of the button, as glass drops under a scale.
      {
        off: "button-glass relative isolate text-overlay-fg disabled:text-overlay-fg/40",
        on: "button-glass button-glass-pressed relative isolate text-overlay-fg"
      }
    : // A peek's colour under its page (`--overlay*` in index.css), and edges
      // that match a peek's card so it stands out of the darkened page behind
      // it.
      {
        off: "bg-overlay text-overlay-fg shadow-overlay transition-[scale] duration-quick ease-out enabled:active:bg-overlay-pressed motion-safe:enabled:hover:scale-110 disabled:text-overlay-fg/40",
        on: "bg-overlay-pressed text-overlay-fg shadow-overlay"
      },
  // Brightening to the glyphs' colour, solid: white (black in light).
  bare: {
    off: "text-fg-3 enabled:hover:text-(--glyph) data-[state=open]:text-(--glyph)",
    on: "text-(--glyph)"
  }
};

const shapes: Record<ButtonShape, { className: string; scale: number }> = {
  square: { className: "inline-grid size-7 place-items-center rounded-control", scale: 0.94 },
  small: { className: "inline-grid size-5.5 place-items-center rounded-control", scale: 0.9 },
  text: { className: "inline-flex h-7 items-center justify-center gap-1.5 rounded-control px-2.5", scale: 0.97 },
  large: { className: "inline-flex h-9 min-w-22 items-center justify-center gap-1.5 rounded-field px-4", scale: 0.97 },
  inline: { className: "inline-flex items-center gap-1", scale: 0.97 },
  row: { className: "flex w-full items-center gap-2.5 rounded-row px-1.5 text-left", scale: 0.985 },
  tile: { className: "grid place-items-center rounded-tile", scale: 0.95 },
  none: { className: "", scale: 0.97 }
};

const tones = {
  dim: "glyph-2",
  full: "glyph-1",
  inherit: "",
  // Bare's text tone, fg-3 brightening to solid, but drawn solid and faded
  // whole, so a glyph's crossing strokes don't show brighter (index.css).
  faded:
    "glyph-3 group-enabled/button:group-hover/button:opacity-100 group-data-[state=open]/button:opacity-100 transition-opacity duration-quick"
};

// The icon's tone, by the variant's: dim in a toolbar's, the text's where
// the variant colours it, and full for the rest. Bare's text is translucent
// except while pressed, so its icon is faded whole until then.
function variantTone(variant: ButtonVariant, pressed: boolean): keyof typeof tones {
  switch (variant) {
    case "plain":
    case "quiet":
      return "dim";
    case "bare":
      return pressed ? "inherit" : "faded";
    case "prominent":
    case "bright":
    case "solid":
    case "overlay":
      return "inherit";
    default:
      return "full";
  }
}

export function Button({
  variant = "plain",
  shape,
  icon: Icon,
  iconSize = 16,
  iconTone,
  label,
  tooltip = true,
  tooltipSide,
  pressed = false,
  scale,
  className,
  children,
  ...props
}: ButtonProps) {
  const { ref: forwarded, ...rest } = props as { ref?: Ref<HTMLButtonElement> } & typeof props;
  const form = shape ?? (children === undefined ? "square" : "text");
  const inGlassGroup = useContext(InGlassGroup);
  const glass = variant === "overlay" && drawsGlass;
  const fill = inGlassGroup && variant === "plain" ? "button-group-plain relative isolate" : variants[variant].off;
  // One that opens a popover or a menu (Radix marks its trigger so) still
  // scales, but reports the box it rests in: what hangs off it must not move
  // as it scales.
  const opens = rest["aria-haspopup"] !== undefined;
  // One in the text's colour is as faint as the text is while disabled.
  const tone = tones[iconTone ?? variantTone(variant, pressed)];
  // The element is the forwarded ref's too. Neither is written as the button
  // draws, so React Compiler compiles it, and a button is drawn again only
  // as its props change.
  const ref = useRef<HTMLButtonElement>(null);
  useImperativeHandle(forwarded, () => ref.current!, []);
  useLayoutEffect(() => (opens && ref.current ? restingBox(ref.current) : undefined), [opens]);
  return (
    <Tooltip label={tooltip ? label : undefined} side={tooltipSide}>
      <motion.button
        {...(!inGlassGroup && !glass && press(scale ?? shapes[form].scale))}
        ref={ref}
        type="button"
        aria-label={form === "text" ? undefined : label}
        className={cn(
          "group/button no-drag shrink-0 disabled:text-fg-4",
          shapes[form].className,
          pressed ? variants[variant].on : fill,
          className
        )}
        {...rest}
      >
        {glass && <span aria-hidden className="button-glass-fill glass" />}
        {Icon && (
          <span className={cn("grid", tone, tone && "group-disabled/button:glyph-4")}>
            {isValidElement(Icon) ? Icon : <Icon size={iconSize} strokeWidth={glyphStroke(iconSize)} />}
          </span>
        )}
        {children}
      </motion.button>
    </Tooltip>
  );
}
