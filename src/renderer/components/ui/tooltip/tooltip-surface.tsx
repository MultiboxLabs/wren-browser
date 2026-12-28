// A page's one tooltip, drawn for whatever the store (tooltip-store.ts) says
// it labels. Shown after the pause, it grows out of the point of its edge
// nearest what it labels, a corner when it is pushed in from the window's
// side. As the pointer moves on to something else, it slides there and takes
// the new label's size, as the labels swap. It fades away where it is.

import { autoUpdate, flip, type Middleware, offset, shift, useFloating } from "@floating-ui/react-dom";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useSyncExternalStore } from "react";
import { createPortal } from "react-dom";
import { EASE_LEAVE, EASE_OUT, scaleTo } from "@/utils/motion";
import type { TooltipStore } from "./tooltip-store";

// Its label's type and the room round it, in the tooltip and in its measure.
const LABEL = "text-tooltip whitespace-nowrap";
const PADDING = "px-2 py-1.25";

// A snap out of its origin, with no overshoot; a fade away slower than the
// entry, as a native one leaves; a slide to the next thing it labels, long
// and gentle to settle, and a spring, so that a slide begun before the last
// one settled carries on from its speed; and the labels' swap within it,
// the old one gone before the new one shows, so that the two never overlap.
const GROW = {
  scale: { type: "spring", duration: 0.1, bounce: 0 },
  opacity: { duration: 0.04, ease: EASE_OUT }
} as const;
const FADE_OUT = { opacity: { duration: 0.16, ease: EASE_LEAVE } } as const;
const SLIDE = { type: "spring", duration: 0.34, bounce: 0 } as const;
const LABEL_OUT = { duration: 0.08, ease: EASE_LEAVE } as const;
const LABEL_IN = { duration: 0.18, delay: 0.05, ease: EASE_OUT } as const;

/** Where it is placed and how large it is, and the point it grows from, inside it. */
type Box = { width: number; height: number; originX: number; originY: number };

// Last of its middleware, once it is placed: its size, and the point of its
// edge nearest the middle of what it labels.
const box: Middleware = {
  name: "box",
  fn({ x, y, placement, rects: { reference, floating } }) {
    const side = placement.split("-")[0];
    const along = (from: number, size: number) => Math.min(Math.max(from, 0), size);
    const middleX = along(reference.x + reference.width / 2 - x, floating.width);
    const middleY = along(reference.y + reference.height / 2 - y, floating.height);
    const data: Box = {
      width: floating.width,
      height: floating.height,
      originX: side === "right" ? 0 : side === "left" ? floating.width : middleX,
      originY: side === "bottom" ? 0 : side === "top" ? floating.height : middleY
    };
    return { data };
  }
};

// The room it keeps from what it labels and from the window's sides. It
// turns to the other side when there is no room on its own.
const MIDDLEWARE = [offset(6), flip({ padding: 6 }), shift({ padding: 6 }), box];

/** The tooltip, for `store`; `id` names it, for what it labels to point to. */
export function TooltipSurface({ store, id }: { store: TooltipStore; id: string }) {
  const { target, open, leaving, instant } = useSyncExternalStore(store.subscribe, store.getState);
  const still = useReducedMotion();
  // Placed by an unseen copy of its label, so that its own size can move
  // between labels without moving where it is placed. Once the pointer has
  // left, it follows nothing, so that it stays still as what it labelled
  // changes, as a tab's title widens when its close button hides.
  const { refs, x, y, middlewareData, isPositioned } = useFloating({
    open: target !== null,
    strategy: "fixed",
    placement: target?.side ?? "bottom",
    middleware: MIDDLEWARE,
    elements: { reference: open && !leaving ? (target?.element ?? null) : null },
    whileElementsMounted: autoUpdate
  });
  if (!target) return null;
  const placed = middlewareData.box as Box | undefined;
  const at = placed && { x, y, width: placed.width, height: placed.height };

  return createPortal(
    <>
      <div ref={refs.setFloating} aria-hidden className={`invisible fixed top-0 left-0 ${PADDING} ${LABEL}`}>
        {target.label}
      </div>
      {isPositioned && at && (
        <motion.div
          id={id}
          role="tooltip"
          data-scheme="system"
          initial={instant ? false : { ...at, opacity: 0, ...scaleTo(still, 0.82) }}
          animate={{
            ...at,
            opacity: open ? 1 : 0,
            ...scaleTo(still, 1),
            transition: open ? { ...GROW, default: still ? { duration: 0 } : SLIDE } : FADE_OUT
          }}
          onAnimationComplete={store.gone}
          style={{ transformOrigin: `${placed.originX}px ${placed.originY}px` }}
          className={`surface surface-tooltip pointer-events-none fixed top-0 left-0 z-50 grid place-items-center overflow-hidden rounded-tooltip ${LABEL}`}
        >
          <span className="sr-only">{target.label}</span>
          <AnimatePresence initial={false}>
            <motion.span
              key={target.label}
              aria-hidden
              initial={{ opacity: 0 }}
              animate={{ opacity: 1, transition: LABEL_IN }}
              exit={{ opacity: 0, transition: LABEL_OUT }}
              className="col-start-1 row-start-1"
            >
              {target.label}
            </motion.span>
          </AnimatePresence>
        </motion.div>
      )}
    </>,
    document.body
  );
}
