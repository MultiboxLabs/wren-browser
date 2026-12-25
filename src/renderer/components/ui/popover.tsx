// A popover, as macOS draws one: a frosted blurred card merged with its arrow
// into one continuous silhouette, with a beveled specular inner rim and
// downward depth shadow. Light or dark as the system is, not the space. Closes
// on Escape or a click elsewhere.

import { AnimatePresence, motion, useIsPresent, useReducedMotion } from "motion/react";
import { Popover as Radix } from "radix-ui";
import { type ReactNode, useId, useLayoutEffect, useRef, useState } from "react";
import { cn } from "@/utils/cn";
import { EASE_LEAVE, EASE_OUT, scaleTo } from "@/utils/motion";
import { useHoldWhile } from "./hold";
import { ARROW, type PopoverArrow, popoverPaths, type PopoverSide, SHAPE_PAD } from "./popover-shape";

type Shape = { w: number; h: number; outline: string; cap: string | null };

// Critically damped spring for interruptible, origin-anchored entry; fast
// ease-out exit back into the trigger.
export const POPOVER_IN = {
  scale: { type: "spring", duration: 0.22, bounce: 0 },
  opacity: { duration: 0.12, ease: EASE_OUT }
} as const;
export const POPOVER_OUT = {
  scale: { duration: 0.12, ease: EASE_OUT },
  opacity: { duration: 0.1, ease: EASE_LEAVE }
} as const;

export function Popover({
  open,
  onOpenChange,
  trigger,
  label,
  side = "bottom",
  arrow = true,
  anchored = false,
  stayOnOutsidePress = false,
  onEscape,
  children
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Opens and closes it; it must take a ref (a DOM element). */
  trigger: ReactNode;
  /** `trigger` only marks what it hangs off, and a press on it does not open or close it: `open` alone does. */
  anchored?: boolean;
  /**
   * A press or the keyboard's focus outside it leaves it open: for what
   * waits for an answer, which a stray click must not throw away. Escape
   * and a press on `trigger` still close it.
   */
  stayOnOutsidePress?: boolean;
  /** Escape is pressed in it, before it closes (`onOpenChange`). */
  onEscape?: () => void;
  /** What it is, for assistive technology. */
  label: string;
  /** Which side of the trigger it opens on, if there is room; below by default. */
  side?: PopoverSide;
  /** Draws the arrow pointing to the trigger; false for full-bleed cards such as the theme picker. */
  arrow?: boolean;
  children: ReactNode;
}) {
  useHoldWhile(open);
  return (
    <Radix.Root open={open} onOpenChange={onOpenChange}>
      {anchored ? <Radix.Anchor asChild>{trigger}</Radix.Anchor> : <Radix.Trigger asChild>{trigger}</Radix.Trigger>}
      <AnimatePresence>
        {open && (
          <PopoverPanel
            key="popover"
            label={label}
            side={side}
            arrow={arrow}
            stayOnOutsidePress={stayOnOutsidePress}
            onEscape={onEscape}
          >
            {children}
          </PopoverPanel>
        )}
      </AnimatePresence>
    </Radix.Root>
  );
}

function PopoverPanel({
  label,
  side,
  arrow,
  stayOnOutsidePress,
  onEscape,
  children
}: {
  label: string;
  side: PopoverSide;
  arrow: boolean;
  stayOnOutsidePress: boolean;
  onEscape?: () => void;
  children: ReactNode;
}) {
  const still = useReducedMotion();
  const present = useIsPresent();
  return (
    <Radix.Portal forceMount>
      <Radix.Content
        asChild
        forceMount
        aria-label={label}
        side={side}
        sideOffset={arrow ? 3 : 5}
        // The least room it keeps from the window's sides.
        collisionPadding={8}
        // Opened by a click, it takes no focus ring to its first control.
        onOpenAutoFocus={(event) => event.preventDefault()}
        onEscapeKeyDown={onEscape}
        onInteractOutside={(event) => {
          if (stayOnOutsidePress) event.preventDefault();
        }}
      >
        <motion.div
          data-scheme="system"
          inert={!present}
          initial={{ opacity: 0, ...scaleTo(still, 0.94) }}
          animate={{ opacity: 1, ...scaleTo(still, 1), transition: POPOVER_IN }}
          exit={{ opacity: 0, ...scaleTo(still, 0.95), transition: POPOVER_OUT }}
          // Over the window's title bar too: a press in it is the popover's, not a
          // drag of the window.
          className={cn(
            "no-drag relative z-50 outline-none",
            !present && "pointer-events-none",
            "popover surface surface-large",
            arrow && "popover-shell"
          )}
        >
          {arrow ? <ArrowedPopover>{children}</ArrowedPopover> : children}
        </motion.div>
      </Radix.Content>
    </Radix.Portal>
  );
}

// Measures Radix.Content and Radix.Arrow to render the arrow cap and
// continuous perimeter rim around the native blurred body.
//
// TODO(Wren Runtime): blur the arrow with the body, once Wren Runtime's
// backdrop-filter follows `border-shape` (0.9.0). Until then only a rounded
// rect blurs beside Liquid Glass, so the arrow is a cap with the fill alone.
// - Set the whole outline (`popoverPaths`) as the popover's `border-shape`, a
//   `path()` in its own box's coordinates, and drop the cap. The background,
//   blur and shadow then follow it.
// - Make the box hold the arrow: pad it by ARROW.height on the arrow's side,
//   and take that off `sideOffset`. A background paints only within its box,
//   so an arrow outside it would blur with no fill and look like a second blur.
//   The size measured below then includes the arrow, so take it off for the
//   body's outline, which the rim draws too.
// - Don't use `clip-path` or `mask`: either turns off glass in the window.
function ArrowedPopover({ children }: { children: ReactNode }) {
  const arrowRef = useRef<SVGSVGElement | null>(null);
  const [shape, setShape] = useState<Shape | null>(null);

  useLayoutEffect(() => {
    const tipNode = arrowRef.current?.parentElement;
    const content = tipNode?.parentElement;
    if (!tipNode || !content) return;
    const measure = () => {
      if (content.dataset.state === "closed") return;
      const w = content.offsetWidth;
      const h = content.offsetHeight;
      if (!w || !h) return;
      const radius = parseFloat(getComputedStyle(content).getPropertyValue("--surface-radius")) || 20;
      let placed: PopoverArrow | null = null;
      const shownSide = content.dataset.side as PopoverSide | undefined;
      if (shownSide && tipNode.style.visibility !== "hidden") {
        const box = content.getBoundingClientRect();
        const tip = tipNode.getBoundingClientRect();
        const across = shownSide === "left" || shownSide === "right";
        const scale = (across ? box.height / h : box.width / w) || 1;
        const center = across
          ? (tip.top + tip.height / 2 - box.top) / scale
          : (tip.left + tip.width / 2 - box.left) / scale;
        placed = { side: shownSide, center };
      }
      const { outline, cap } = popoverPaths(w, h, radius, placed);
      setShape((prev) =>
        prev && prev.w === w && prev.h === h && prev.outline === outline && prev.cap === cap
          ? prev
          : { w, h, outline, cap }
      );
    };
    measure();
    const moves = new MutationObserver(measure);
    moves.observe(content, { attributes: true, attributeFilter: ["data-side"] });
    moves.observe(tipNode, { attributes: true, attributeFilter: ["style"] });
    const resizes = new ResizeObserver(measure);
    resizes.observe(content);
    return () => {
      moves.disconnect();
      resizes.disconnect();
    };
  }, []);

  const svgWidth = shape ? shape.w + SHAPE_PAD * 2 : 0;
  const svgHeight = shape ? shape.h + SHAPE_PAD * 2 : 0;

  return (
    <>
      {shape?.cap && (
        <svg
          aria-hidden
          width={svgWidth}
          height={svgHeight}
          style={{ inset: -SHAPE_PAD }}
          className="pointer-events-none absolute overflow-visible"
        >
          <path d={shape.cap} fill="var(--surface-fill)" />
        </svg>
      )}
      <div className="relative">{children}</div>
      {shape && <PopoverRim width={svgWidth} height={svgHeight} outline={shape.outline} />}
      {/* Invisible anchor so Radix Popper computes the arrow's exact place and
          sets `--radix-popover-content-transform-origin` before first paint. */}
      <Radix.Arrow asChild width={ARROW.width} height={ARROW.height}>
        <svg
          ref={arrowRef}
          viewBox={`0 0 ${ARROW.width} ${ARROW.height}`}
          aria-hidden
          className="pointer-events-none invisible"
        />
      </Radix.Arrow>
    </>
  );
}

// Draws the outer dark hairline strictly outside the silhouette and the
// beveled specular rim strictly inside it so neither softens the other.
function PopoverRim({ width, height, outline }: { width: number; height: number; outline: string }) {
  const id = useId().replace(/[^\w-]/g, "");
  const clipId = `popover-clip-${id}`;
  const outerMaskId = `popover-outer-${id}`;
  const rimId = `popover-rim-${id}`;
  const maskPad = 4;
  return (
    <svg
      aria-hidden
      width={width}
      height={height}
      style={{ inset: -SHAPE_PAD }}
      className="pointer-events-none absolute overflow-visible"
    >
      <defs>
        <clipPath id={clipId}>
          <path d={outline} />
        </clipPath>
        <mask
          id={outerMaskId}
          maskUnits="userSpaceOnUse"
          x={-maskPad}
          y={-maskPad}
          width={width + maskPad * 2}
          height={height + maskPad * 2}
        >
          <rect x={-maskPad} y={-maskPad} width={width + maskPad * 2} height={height + maskPad * 2} fill="white" />
          <path d={outline} fill="black" />
        </mask>
        <linearGradient id={rimId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="var(--surface-rim-top)" />
          <stop offset="45%" stopColor="var(--surface-rim-mid)" />
          <stop offset="100%" stopColor="var(--surface-rim-bottom)" />
        </linearGradient>
      </defs>
      <path d={outline} fill="none" stroke="var(--surface-edge)" strokeWidth="1.5" mask={`url(#${outerMaskId})`} />
      <path d={outline} fill="none" stroke={`url(#${rimId})`} strokeWidth="2" clipPath={`url(#${clipId})`} />
    </svg>
  );
}
