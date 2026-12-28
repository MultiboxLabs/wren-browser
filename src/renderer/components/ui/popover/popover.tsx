// A popover, as macOS draws one: a frosted blurred card merged with its arrow
// into one continuous silhouette, with a beveled specular inner rim and
// downward depth shadow; on Windows, a flyout, with no arrow, which slides
// where macOS' grows (popover.windows.css). Light or dark as the system is,
// not the space. Closes on Escape or a click elsewhere.
//
// `PopoverPanel` is what every popover is made of: this one, a menu that
// looks as one (components/ui/popover-menu/popover-menu.tsx) and a card shown
// on hover (components/ui/hover-card.tsx).

import { AnimatePresence, motion, useIsPresent, useReducedMotion } from "motion/react";
import { Popover as Radix } from "radix-ui";
import {
  type ComponentProps,
  type ComponentType,
  type ReactNode,
  useCallback,
  useId,
  useLayoutEffect,
  useRef,
  useState
} from "react";
import { flushSync } from "react-dom";
import { cn } from "@/utils/cn";
import { EASE_LEAVE, EASE_OUT, scaleTo } from "@/utils/motion";
import { isMac } from "@/utils/platform";
import { useHoldWhile } from "@/hooks/hold";
import { clearsSearch } from "@/components/ui/search-field";
import { ARROW, popoverOutline, type PopoverSide } from "./popover-shape";

/** An arrowed popover's box, its arrow in it, and its outline there. */
type Shape = { w: number; h: number; outline: string };

/** A Radix primitive's `Arrow`, as each kind of content has its own. */
type RadixArrow = ComponentType<{ asChild?: boolean; width?: number; height?: number; children?: ReactNode }>;

/** The parts of a Radix primitive that a panel is made of. `Props` are its `Content`'s own. */
type RadixParts<Props> = {
  Portal: ComponentType<{ forceMount?: true; children?: ReactNode }>;
  Content: ComponentType<Props>;
  Arrow: RadixArrow;
};

// Critically damped spring for interruptible, origin-anchored entry; fast
// ease-out exit back into the trigger.
const POPOVER_IN = {
  scale: { type: "spring", duration: 0.22, bounce: 0 },
  opacity: { duration: 0.12, ease: EASE_OUT }
} as const;
const POPOVER_OUT = {
  scale: { duration: 0.12, ease: EASE_OUT },
  opacity: { duration: 0.1, ease: EASE_LEAVE }
} as const;

/** Whether a popover keeps its size as it comes and goes: with Reduced Motion, and on Windows, where it slides (popover.windows.css). */
function useKeepsSize(): boolean {
  const reduced = useReducedMotion();
  return reduced === true || !isMac();
}

export function Popover({
  open,
  onOpenChange,
  trigger,
  anchor,
  label,
  side = "bottom",
  arrow,
  stayOnOutsidePress = false,
  onEscape,
  children
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Opens and closes it; it must take a ref (a DOM element). Without one, `open` alone does. */
  trigger?: ReactNode;
  /** What it is placed by, in place of `trigger`, where a press does nothing. It must take a ref too. */
  anchor?: ReactNode;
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
  /** As `PopoverPanel` has it. False for full-bleed cards such as the theme picker. */
  arrow?: boolean;
  children: ReactNode;
}) {
  return (
    <Radix.Root open={open} onOpenChange={onOpenChange}>
      {anchor && <Radix.Anchor asChild>{anchor}</Radix.Anchor>}
      {trigger && <Radix.Trigger asChild>{trigger}</Radix.Trigger>}
      <PopoverPanel
        parts={Radix}
        open={open}
        label={label}
        arrow={arrow}
        className="surface-large"
        side={side}
        // Opened by a click, it takes no focus ring to its first control.
        onOpenAutoFocus={(event) => event.preventDefault()}
        onEscapeKeyDown={onEscape}
        onInteractOutside={(event) => {
          if (stayOnOutsidePress) event.preventDefault();
        }}
      >
        {children}
      </PopoverPanel>
    </Radix.Root>
  );
}

/**
 * What a popover opens, in the `Root` of the Radix primitive that makes it
 * one: where it goes, its box and arrow, its motion in and out, and its hold
 * on what it is opened from (hooks/hold.ts). What is left goes to the primitive's
 * `Content`: which side it opens on, and what it does with a key or a press.
 */
export function PopoverPanel<Props extends object>({
  parts: { Portal, Content, Arrow },
  open,
  label,
  arrow = isMac(),
  className,
  children,
  onEscapeKeyDown,
  ...content
}: Omit<Props, "asChild" | "forceMount" | "aria-label" | "className" | "style" | "children" | "onEscapeKeyDown"> & {
  /** Escape is pressed, but for one that clears a search in it (search-field.tsx). */
  onEscapeKeyDown?: (event: KeyboardEvent) => void;
  /** The primitive, as `radix-ui` exports it. */
  parts: RadixParts<Props>;
  open: boolean;
  /** What it is, for assistive technology. */
  label: string;
  /**
   * Draws an arrow pointing to the trigger. Leave it out for the platform's
   * own look, an arrow on macOS and none on Windows; false is for one that
   * has none anywhere.
   */
  arrow?: boolean;
  /** Its own classes: say, its size and fill (components/ui/surface.css). */
  className?: string;
  children: ReactNode;
}) {
  useHoldWhile(open);
  return (
    <AnimatePresence>
      {open && (
        <Portal key="popover" forceMount>
          <Content
            // From the tip of its arrow, or its box.
            sideOffset={arrow ? 3 : 5}
            // The least room it keeps from the window's sides.
            collisionPadding={8}
            {...(content as unknown as Props)}
            asChild
            forceMount
            aria-label={label}
            onEscapeKeyDown={(event: KeyboardEvent) => {
              if (clearsSearch(event)) event.preventDefault();
              else onEscapeKeyDown?.(event);
            }}
          >
            <PopoverBox arrow={arrow ? Arrow : undefined} className={className}>
              {children}
            </PopoverBox>
          </Content>
        </Portal>
      )}
    </AnimatePresence>
  );
}

// The panel's box, its arrow and its motion. It is the one child of the
// primitive's `Content` (`asChild`), whose props and ref it takes.
function PopoverBox({
  arrow,
  className,
  style,
  children,
  ...props
}: Omit<ComponentProps<typeof motion.div>, "children"> & {
  /** The primitive's own arrow, which it places; none draws no arrow. */
  arrow?: RadixArrow;
  children: ReactNode;
}) {
  const still = useKeepsSize();
  const present = useIsPresent();
  const [shape, setShape] = useState<Shape | null>(null);
  const showShape = useCallback(
    (next: Shape) =>
      setShape((prev) =>
        prev && prev.w === next.w && prev.h === next.h && prev.outline === next.outline ? prev : next
      ),
    []
  );
  return (
    <motion.div
      {...props}
      data-scheme="system"
      style={
        {
          ...style,
          "--popover-arrow": `${arrow ? ARROW.height : 0}px`,
          "--popover-outline": shape ? `path("${shape.outline}")` : "none"
        } as ComponentProps<typeof motion.div>["style"]
      }
      inert={!present}
      initial={{ opacity: 0, ...scaleTo(still, 0.94) }}
      animate={{ opacity: 1, ...scaleTo(still, 1), transition: POPOVER_IN }}
      exit={{ opacity: 0, ...scaleTo(still, 0.95), transition: POPOVER_OUT }}
      // Over the window's title bar too: a press in it is the popover's, not a
      // drag of the window.
      className={cn(
        "no-drag relative z-50 outline-none",
        !present && "pointer-events-none",
        "popover surface",
        arrow && "popover-shell",
        className
      )}
    >
      {arrow ? (
        <ArrowedPopover arrow={arrow} shape={shape} onShape={showShape}>
          {children}
        </ArrowedPopover>
      ) : (
        children
      )}
    </motion.div>
  );
}

// Measures the popover's box and where its arrow goes for its outline
// (popover.css), and draws the rims along it. The box holds the arrow, as a
// background paints only within its box. Never cut it with `clip-path` or
// `mask`: either turns off glass in the window.
function ArrowedPopover({
  arrow: Arrow,
  shape,
  onShape,
  children
}: {
  arrow: RadixArrow;
  shape: Shape | null;
  onShape: (shape: Shape) => void;
  children: ReactNode;
}) {
  const arrowRef = useRef<SVGSVGElement | null>(null);

  useLayoutEffect(() => {
    const tipNode = arrowRef.current?.parentElement;
    const content = tipNode?.parentElement;
    if (!tipNode || !content) return;
    const measure = () => {
      if (content.dataset.state === "closed") return;
      const w = content.offsetWidth;
      const h = content.offsetHeight;
      const side = content.dataset.side as PopoverSide | undefined;
      if (!w || !h || !side) return;
      const radius = parseFloat(getComputedStyle(content).getPropertyValue("--surface-radius")) || 20;
      let center: number | null = null;
      if (tipNode.style.visibility !== "hidden") {
        const box = content.getBoundingClientRect();
        const tip = tipNode.getBoundingClientRect();
        const across = side === "left" || side === "right";
        const scale = (across ? box.height / h : box.width / w) || 1;
        center = across ? (tip.top + tip.height / 2 - box.top) / scale : (tip.left + tip.width / 2 - box.left) / scale;
      }
      onShape({ w, h, outline: popoverOutline(w, h, radius, side, center) });
    };
    measure();
    // Drawn before the next frame, or a popover that changes sides shows for
    // one with its outline on the wrong side.
    const follow = () => flushSync(measure);
    const moves = new MutationObserver(follow);
    moves.observe(content, { attributes: true, attributeFilter: ["data-side"] });
    moves.observe(tipNode, { attributes: true, attributeFilter: ["style"] });
    const resizes = new ResizeObserver(follow);
    resizes.observe(content);
    return () => {
      moves.disconnect();
      resizes.disconnect();
    };
  }, [onShape]);

  return (
    <>
      <div className="relative">{children}</div>
      {shape && <PopoverRim {...shape} />}
      {/* Where the arrow goes along the box's edge, which Radix works out. It has
          no height, as the box holds the arrow, so the popover is placed by its
          tip and grows from there. */}
      <Arrow asChild width={ARROW.width} height={0}>
        <svg ref={arrowRef} aria-hidden className="pointer-events-none invisible" />
      </Arrow>
    </>
  );
}

// Draws the outer dark hairline strictly outside the silhouette and the
// beveled specular rim strictly inside it so neither softens the other.
function PopoverRim({ w: width, h: height, outline }: Shape) {
  const id = useId().replace(/[^\w-]/g, "");
  const clipId = `popover-clip-${id}`;
  const outerMaskId = `popover-outer-${id}`;
  const rimId = `popover-rim-${id}`;
  const maskPad = 4;
  return (
    <svg aria-hidden width={width} height={height} className="pointer-events-none absolute inset-0 overflow-visible">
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
