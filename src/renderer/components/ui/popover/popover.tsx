// A popover, as macOS draws one: a frosted blurred card merged with its arrow
// into one continuous silhouette, with a light rim inside, lit from above
// and below, and downward depth shadow (popover.mac.css); on Windows, a
// flyout, with no arrow, which slides where macOS' grows
// (popover.windows.css). Light or dark as the system is, not the space.
// Closes on Escape, a click elsewhere, or as its window goes out of use.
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
  useEffect,
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState
} from "react";
import { flushSync } from "react-dom";
import { cn } from "@/utils/cn";
import { EASE_LEAVE, EASE_OUT, scaleTo } from "@/utils/motion";
import { isMac } from "@/utils/platform";
import { useHoldWhile } from "@/hooks/hold";
import { useWindowActive } from "@/stores/window";
import { clearsSearch } from "@/components/ui/search-field";
import { PopoverRim } from "./popover-rim";
import { ARROW, popoverShape, type PopoverShape, type PopoverSide } from "./popover-shape";

/** A Radix primitive's `Arrow`, as each kind of content has its own. */
type RadixArrow = ComponentType<{ asChild?: boolean; width?: number; height?: number; children?: ReactNode }>;

/** The parts of a Radix primitive that a panel is made of. `Props` are its `Content`'s own. */
type RadixParts<Props> = {
  Portal: ComponentType<{ forceMount?: true; children?: ReactNode }>;
  Content: ComponentType<Props>;
  Arrow: RadixArrow;
};

// How a popover comes and goes: the size it grows from and the one it shrinks
// to, and the motion of each. One without an arrow grows a little, on a
// critically damped spring that can be interrupted, and fades out fast.
const GROW = {
  from: 0.94,
  to: 0.95,
  enter: {
    scale: { type: "spring", duration: 0.22, bounce: 0 },
    opacity: { duration: 0.12, ease: EASE_OUT }
  },
  leave: {
    scale: { duration: 0.12, ease: EASE_OUT },
    opacity: { duration: 0.1, ease: EASE_LEAVE }
  }
} as const;
// One with an arrow does as measured from an NSPopover: it grows out of the
// arrow's tip from next to nothing, a little past its size, and shrinks back
// into it, as opaque at each moment as it is large. Not from 0, at which its
// arrow's place can't be measured (ArrowedPopover).
const ZOOM = {
  from: 0.05,
  to: 0.05,
  enter: { type: "spring", stiffness: 400, damping: 32, mass: 1 },
  leave: { duration: 0.27, ease: [0.25, 0.1, 0.25, 1] }
} as const;

// Motion's props for a popover's box. It only fades with Reduced Motion, and
// on Windows, where it slides (popover.windows.css).
function usePopoverMotion(arrowed: boolean) {
  const still = useReducedMotion() === true || !isMac();
  const { from, to, enter, leave } = arrowed && !still ? ZOOM : GROW;
  return {
    initial: { opacity: 0, ...scaleTo(still, from) },
    animate: { opacity: 1, ...scaleTo(still, 1), transition: enter },
    exit: { opacity: 0, ...scaleTo(still, to), transition: leave }
  };
}

// Closes a popover as its window goes out of use, which Radix does for a menu
// alone. One that opens in a window already out of use stays.
function useCloseOnWindowBlur(open: boolean, close: () => void) {
  const active = useWindowActive();
  const closeIfOpen = useEffectEvent(() => {
    if (open) close();
  });
  const wasActive = useRef(active);
  useEffect(() => {
    if (wasActive.current && !active) closeIfOpen();
    wasActive.current = active;
  }, [active]);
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
  stayOnWindowBlur = false,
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
  /**
   * The window going out of use, as another app comes to the front, leaves it
   * open: for what waits for an answer too.
   */
  stayOnWindowBlur?: boolean;
  /** Escape is pressed in it, before it closes (`onOpenChange`). */
  onEscape?: () => void;
  /** What it is, for assistive technology. */
  label: string;
  /** Which side of the trigger it opens on, if there is room; below by default. */
  side?: PopoverSide;
  /** False for a full-bleed card, such as the theme picker (`PopoverPanel`). */
  arrow?: false;
  children: ReactNode;
}) {
  useCloseOnWindowBlur(open && !stayOnWindowBlur, () => onOpenChange(false));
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
  arrow,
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
   * False for one that never has an arrow to its trigger. Left out, it has the
   * platform's own look: an arrow on macOS, and none on Windows.
   */
  arrow?: false;
  /** Its own classes: say, its size and fill (components/ui/surface.css). */
  className?: string;
  children: ReactNode;
}) {
  const arrowed = arrow ?? isMac();
  // Once measured, it may turn out to have no room for its arrow.
  const [shape, setShape] = useState<PopoverShape | null>(null);
  const showShape = useCallback(
    (next: PopoverShape) =>
      setShape((prev) =>
        prev && prev.w === next.w && prev.h === next.h && prev.outline === next.outline ? prev : next
      ),
    []
  );
  const pointed = arrowed && shape?.arrow !== null;
  useHoldWhile(open);
  return (
    <AnimatePresence>
      {open && (
        <Portal key="popover" forceMount>
          <Content
            // From its box, which holds the arrow's room (popover-shape.ts).
            sideOffset={pointed ? 2 : 5}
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
            <PopoverBox arrow={arrowed ? Arrow : undefined} shape={shape} onShape={showShape} className={className}>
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
  shape,
  onShape,
  className,
  style,
  children,
  ...props
}: Omit<ComponentProps<typeof motion.div>, "children"> & {
  /** The primitive's own arrow, which it places; none draws no arrow. */
  arrow?: RadixArrow;
  /** The shape of one with an arrow, once `onShape` has said it. */
  shape: PopoverShape | null;
  onShape: (shape: PopoverShape) => void;
  children: ReactNode;
}) {
  const comesAndGoes = usePopoverMotion(arrow !== undefined);
  const present = useIsPresent();
  return (
    <motion.div
      {...props}
      {...comesAndGoes}
      data-scheme="system"
      style={
        {
          ...style,
          "--popover-arrow": `${arrow && shape?.arrow !== null ? ARROW.height : 0}px`,
          "--popover-outline": shape ? `path("${shape.outline}")` : "none"
        } as ComponentProps<typeof motion.div>["style"]
      }
      inert={!present}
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
        <ArrowedPopover arrow={arrow} shape={shape} onShape={onShape}>
          {children}
        </ArrowedPopover>
      ) : (
        children
      )}
    </motion.div>
  );
}

// Measures the popover's body and where its arrow goes for its outline
// (popover.css), and draws the lines along it (popover-rim.tsx). The box
// holds the arrow, as a background paints only within its box. Never cut it
// with `clip-path` or `mask`: either turns off glass in the window.
function ArrowedPopover({
  arrow: Arrow,
  shape,
  onShape,
  children
}: {
  arrow: RadixArrow;
  shape: PopoverShape | null;
  onShape: (shape: PopoverShape) => void;
  children: ReactNode;
}) {
  const arrowRef = useRef<SVGSVGElement | null>(null);
  const bodyRef = useRef<HTMLDivElement | null>(null);

  useLayoutEffect(() => {
    const tipNode = arrowRef.current?.parentElement;
    const content = tipNode?.parentElement;
    const body = bodyRef.current;
    if (!tipNode || !content || !body) return;
    const measure = () => {
      if (content.dataset.state === "closed") return;
      const width = body.offsetWidth;
      const height = body.offsetHeight;
      const side = content.dataset.side as PopoverSide | undefined;
      if (!width || !height || !side) return;
      const radius = parseFloat(getComputedStyle(content).getPropertyValue("--surface-radius")) || 20;
      let center: number | null = null;
      if (tipNode.style.visibility !== "hidden") {
        const box = body.getBoundingClientRect();
        const tip = tipNode.getBoundingClientRect();
        const across = side === "left" || side === "right";
        const scale = (across ? box.height / height : box.width / width) || 1;
        center = across ? (tip.top + tip.height / 2 - box.top) / scale : (tip.left + tip.width / 2 - box.left) / scale;
      }
      onShape(popoverShape(width, height, radius, side, center));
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
      <div ref={bodyRef} className="relative">
        {children}
      </div>
      {shape && <PopoverRim shape={shape} />}
      {/* Where the arrow goes along the box's edge, which Radix works out. It has
          no height, as the box holds the arrow, so the popover is placed by its
          tip and grows from there. It has no width either: by a corner, Radix
          would find no room for it, and grow the popover from its own middle. */}
      <Arrow asChild width={0} height={0}>
        <svg ref={arrowRef} aria-hidden className="pointer-events-none invisible" />
      </Arrow>
    </>
  );
}
