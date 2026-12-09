// Hover labels, as a native tooltip: they appear after a pause, in the
// system's neutral colours, light or dark as the system is (not the space),
// below what they label, or beside it. One grows out of the point of its edge
// nearest what it labels, a corner when it is pushed in from the window's
// side, and fades away.

const TOOLTIPS_ENABLED = true;

import { AnimatePresence, type HTMLMotionProps, motion, useIsPresent, useReducedMotion } from "motion/react";
import { Tooltip as Radix, Slot } from "radix-ui";
import { type ReactNode, type RefObject, useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { cn } from "@/utils/cn";
import { EASE_LEAVE, EASE_OUT, scaleTo } from "@/utils/motion";

/** Where a tooltip shows: below what it labels, or to its right. */
export type TooltipSide = "bottom" | "right";

// A quick spring out of its origin, with no overshoot, and a fade away
// slower than the entry, as a native one leaves.
const TOOLTIP_IN = {
  scale: { type: "spring", duration: 0.2, bounce: 0 },
  opacity: { duration: 0.08, ease: EASE_OUT }
} as const;
const TOOLTIP_OUT = { opacity: { duration: 0.16, ease: EASE_LEAVE } } as const;

/**
 * Once around the page: tooltips after the first appear without the pause.
 * A tooltip goes as the pointer leaves what it labels, as a native one does.
 * Radix otherwise keeps it for the pointer to cross to it, and closes it on a
 * move of the page's own, which the page never hears over the tab's page.
 */
export function TooltipProvider({ children }: { children: ReactNode }) {
  return (
    <Radix.Provider delayDuration={900} skipDelayDuration={300} disableHoverableContent>
      {children}
    </Radix.Provider>
  );
}

/**
 * Labels `children`, which must take a ref (a DOM element). No label, no
 * tooltip.
 *
 * `lazy` leaves the tooltip out until the pointer first enters `children`,
 * for a long list of rows, each of which would otherwise mount one. It is
 * then kept. As it comes, React makes `children` anew, which drops its
 * focus, so it is only for what can't take focus, such as a row's title.
 * Radix counts the pointer in from a move over `children`, and the move
 * that brought it there came before Radix did, so one is sent for it: else
 * a pointer that stops there would have no tooltip until it moved again.
 */
export function Tooltip({
  label,
  lazy = false,
  side = "bottom",
  children
}: {
  label?: string;
  lazy?: boolean;
  side?: TooltipSide;
  children: ReactNode;
}) {
  if (!TOOLTIPS_ENABLED) return children;
  const [entered, setEntered] = useState(false);
  const [open, setOpen] = useState(false);
  // Rendered at once: Radix reads `open` from the last render, and as one
  // tooltip opens it closes the others. One that closed in the same pointer
  // move, not yet rendered closed, would close again, and Radix would start
  // its pause anew while the new one showed, for the next one to wait.
  const changeOpen = (next: boolean) => flushSync(() => setOpen(next));
  const trigger = useRef<HTMLButtonElement>(null);
  useLayoutEffect(() => {
    if (entered)
      trigger.current?.dispatchEvent(new PointerEvent("pointermove", { bubbles: true, pointerType: "mouse" }));
  }, [entered]);
  if (!label) return children;
  if (lazy && !entered) return <Slot.Root onPointerEnter={() => setEntered(true)}>{children}</Slot.Root>;
  return (
    <Radix.Root open={open} onOpenChange={changeOpen}>
      <Radix.Trigger ref={trigger} asChild>
        {children}
      </Radix.Trigger>
      <AnimatePresence>
        {open && (
          <TooltipLabel key="tooltip" side={side}>
            {label}
          </TooltipLabel>
        )}
      </AnimatePresence>
    </Radix.Root>
  );
}

/**
 * Keeps a leaving tooltip where it was as it fades. Radix places it for as
 * long as it is drawn, and what it labels can change size as the pointer
 * leaves, as a tab's title widens when its close button hides, so it would
 * slide as it went. Each time Radix moves it, `label` is moved back by as
 * much.
 */
function useStillWhileLeaving(label: RefObject<HTMLElement | null>, present: boolean) {
  useLayoutEffect(() => {
    const placed = label.current?.parentElement;
    if (present || !label.current || !placed) return;
    const leaving = label.current;
    const from = placed.getBoundingClientRect();
    const observer = new MutationObserver(() => {
      const to = placed.getBoundingClientRect();
      leaving.style.translate = `${from.left - to.left}px ${from.top - to.top}px`;
    });
    observer.observe(placed, { attributes: true, attributeFilter: ["style"] });
    return () => observer.disconnect();
  }, [label, present]);
}

function TooltipLabel({ side, children }: { side: TooltipSide; children: ReactNode }) {
  const present = useIsPresent();
  const label = useRef<HTMLDivElement>(null);
  useStillWhileLeaving(label, present);
  return (
    <Radix.Portal forceMount>
      <Radix.Content asChild forceMount side={side} sideOffset={6} collisionPadding={6}>
        <TooltipSurface ref={label} present={present}>
          {children}
          {/* Unseen: with an arrow, Radix sets the origin at the point
              nearest the trigger, not the middle of the edge. */}
          <Radix.Arrow width={0} height={0} />
        </TooltipSurface>
      </Radix.Content>
    </Radix.Portal>
  );
}

/**
 * The tooltip, with the props Radix.Content gives it. Radix says by
 * `data-state` whether it opened after the pause or at once, as the pointer
 * moved on from another tooltip. Only one after the pause grows in: one
 * that comes at once takes the last one's place, as a native one does.
 */
function TooltipSurface({
  present,
  "data-state": state,
  ...props
}: HTMLMotionProps<"div"> & { present: boolean; "data-state"?: string }) {
  const still = useReducedMotion();
  return (
    <motion.div
      {...props}
      data-state={state}
      data-scheme="system"
      initial={state === "instant-open" ? false : { opacity: 0, ...scaleTo(still, 0.82) }}
      animate={{ opacity: 1, ...scaleTo(still, 1), transition: TOOLTIP_IN }}
      exit={{ opacity: 0, transition: TOOLTIP_OUT }}
      className={cn(
        "surface surface-tooltip z-50 origin-(--radix-tooltip-content-transform-origin) rounded-tooltip px-2 py-1.25 text-tooltip",
        !present && "pointer-events-none"
      )}
    />
  );
}
