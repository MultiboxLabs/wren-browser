// Dragging a space along the space switcher to another place. The space
// follows the pointer within the row, resists softly past either end, and the
// others make way as it passes them. Only the spaces the row draws take part
// (space-fit.ts): the ones left out of it stay where they are. Let go, it
// settles into its place on a critically damped spring that inherits the
// pointer's velocity, and can be caught again mid-flight. Once settled, the
// row is drawn in its new order and the app is asked to move it there.
//
// Unlike a tab's (sidebar/drag/item-drag.ts), it is not the platform's drag: a
// space only moves along its row. Each space is moved by a transform of its
// own, which the row's layout never sees, and the order is changed only once
// all are still in their new places, so nothing jumps as it is.

import {
  animate,
  type AnimationPlaybackControls,
  type MotionStyle,
  useMotionValue,
  useReducedMotion
} from "motion/react";
import { type MouseEvent, type PointerEvent, type RefObject, useEffect, useRef, useState } from "react";
import { holdDragRegions } from "@/utils/drag-regions";
import { logFailureThen } from "@/utils/log";
import { cssEase, EASE_SLIDE } from "@/utils/motion";

/** How far the pointer goes before a press is a drag. */
const THRESHOLD = 4;
const SLIDE_MS = 180;
const SLIDE = `transform ${SLIDE_MS}ms ${cssEase(EASE_SLIDE)}`;
const SETTLE = { type: "spring", duration: 0.28, bounce: 0 } as const;
const RECENT = 80;
const RUBBER_CONSTANT = 0.55;

/** A space's place along the row. */
type Slot = { left: number; right: number };

/** A space carried along the row. */
type Drag = {
  id: number;
  /** The spaces drawn, in order, and their places, as the drag started. */
  order: number[];
  slots: Slot[];
  /** Its index as the drag started, and the one it would go to. */
  from: number;
  to: number;
  /** Let go: springing into its place. */
  dropped: boolean;
};

type Sample = { at: number; x: number };

function rubberband(overshoot: number, dimension: number) {
  return (overshoot * dimension * RUBBER_CONSTANT) / (dimension + RUBBER_CONSTANT * Math.abs(overshoot));
}

function unrubberband(shown: number, dimension: number) {
  const abs = Math.min(Math.abs(shown), dimension - 0.5);
  return Math.sign(shown) * ((dimension * abs) / (RUBBER_CONSTANT * (dimension - abs)));
}

function boundsOf(slots: Slot[], from: number) {
  const own = slots[from];
  return {
    min: slots[0].left - own.left,
    max: slots[slots.length - 1].right - own.right,
    dimension: Math.max(own.right - own.left, 28)
  };
}

function shownFor(slots: Slot[], from: number, by: number) {
  const { min, max, dimension } = boundsOf(slots, from);
  if (by < min) return min + rubberband(by - min, dimension);
  if (by > max) return max + rubberband(by - max, dimension);
  return by;
}

function rawFor(slots: Slot[], from: number, shown: number) {
  const { min, max, dimension } = boundsOf(slots, from);
  if (shown < min) return min + unrubberband(shown - min, dimension);
  if (shown > max) return max + unrubberband(shown - max, dimension);
  return shown;
}

/**
 * The target slot for a space carried to `shown`. It passes a space once its
 * leading edge is past that one's middle, so at an end it is past the last.
 */
function targetFor(slots: Slot[], from: number, shown: number) {
  const { min, max } = boundsOf(slots, from);
  const clamped = Math.min(Math.max(shown, min), max);
  const own = slots[from];
  const middle = (slot: Slot) => (slot.left + slot.right) / 2;
  const after = slots.filter((slot, index) => index > from && own.right + clamped > middle(slot)).length;
  const before = slots.filter((slot, index) => index < from && own.left + clamped < middle(slot)).length;
  return from + after - before;
}

function velocityOf(trail: Sample[], at: number) {
  const last = trail.at(-1);
  if (!last) return 0;
  const first = trail.find((point) => point.at >= at - RECENT);
  if (!first || first.at >= last.at) return 0;
  return ((last.x - first.x) * 1000) / (last.at - first.at);
}

/** The spaces of `order` that `row` draws, and their places, from their slots (`data-space-slot`). */
function measure(row: HTMLElement, order: number[]): { order: number[]; slots: Slot[] } {
  const found = new Map(
    [...row.querySelectorAll<HTMLElement>("[data-space-slot]")].map((el) => [el.dataset.spaceSlot, el])
  );
  const drawn = order.filter((id) => found.has(String(id)));
  const slots = drawn.map((id) => {
    const { left, right } = found.get(String(id))!.getBoundingClientRect();
    return { left, right };
  });
  return { order: drawn, slots };
}

/** Where the dragged space lands at `to`, relative to `from`. */
function destinationOf({ slots, from, to }: Drag) {
  return to > from ? slots[to].right - slots[from].right : slots[to].left - slots[from].left;
}

/** How far a sibling space at `index` of the drag's order moves to make way. */
function siblingOffset({ slots, from, to }: Drag, index: number): number {
  if (from < index && index <= to) return -(slots[from + 1].left - slots[from].left);
  if (to <= index && index < from) return slots[from].right - slots[from - 1].right;
  return 0;
}

/**
 * `listed`: the spaces' IDs in the app's order. `drawn`: those the row draws
 * now, for a drag to end when they change. `move` asks the app to
 * put one at an index among all of them, and rejects if it can't.
 *
 * Returns the order to draw; for each space, its slot's style and pointer
 * handler (the slot, marked `data-space-slot`, holds its button in `row`);
 * and a click handler for the row, which swallows the click ending a drag.
 */
export function useSpaceReorder(
  row: RefObject<HTMLElement | null>,
  listed: number[],
  drawn: number[],
  move: (id: number, index: number) => Promise<void>
) {
  const still = useReducedMotion();
  // The order drawn from a drop until the app's new order comes.
  const [moved, setMoved] = useState<number[] | null>(null);
  const order = moved ?? listed;

  // The drag drawn, and as last set, for the pointer's handlers between renders.
  const [drag, setDragState] = useState<Drag | null>(null);
  const latest = useRef<Drag | null>(null);
  const setDrag = (next: Drag | null) => {
    latest.current = next;
    setDragState(next);
  };
  // The dragged slot's live x offset, updated without re-rendering on every move.
  const carriedX = useMotionValue(0);
  // The space pressed, and where along the row, until it is let go.
  const press = useRef<{ id: number; start: number } | null>(null);
  // Ends the listening to the press, and the hold on the drag regions if it became a drag.
  const listening = useRef<AbortController | null>(null);
  const settleAnim = useRef<AnimationPlaybackControls | null>(null);
  const trail = useRef<Sample[]>([]);
  // A press that became a drag is no click.
  const dragged = useRef(false);

  const stopSettle = () => {
    const running = settleAnim.current;
    settleAnim.current = null;
    running?.stop();
  };

  const release = () => {
    listening.current?.abort();
    listening.current = null;
    press.current = null;
  };
  // Over a drag region, the window would take the pointer.
  const holdWindow = () => listening.current?.signal.addEventListener("abort", holdDragRegions(), { once: true });
  const cancel = () => {
    release();
    stopSettle();
    trail.current = [];
    carriedX.jump(0);
    setDrag(null);
  };

  // The app's order is drawn once it comes. A drag measured the old one, so
  // it ends: the space was moved, or the row is no longer the one measured.
  // The same goes for the spaces drawn changing under it.
  const key = `${listed.join()}/${drawn.join()}`;
  useEffect(() => {
    setMoved(null);
    cancel();
  }, [key]);
  useEffect(() => cancel, []);

  // How far the pointer at `clientX` has carried the pressed space.
  const carried = (clientX: number) => clientX - (press.current?.start ?? 0);

  const follow = (clientX: number, at: number) => {
    const current = latest.current;
    if (!current) return;
    const shown = shownFor(current.slots, current.from, carried(clientX));
    carriedX.set(shown);
    trail.current.push({ at, x: shown });
    while (trail.current.length > 1 && trail.current[0].at < at - RECENT) trail.current.shift();
    const to = targetFor(current.slots, current.from, shown);
    if (to !== current.to) setDrag({ ...current, to });
  };

  const start = (id: number, clientX: number, at: number) => {
    if (!row.current) return;
    const { order: shown, slots } = measure(row.current, order);
    const from = shown.indexOf(id);
    if (from < 0) return;
    const offset = shownFor(slots, from, carried(clientX));
    carriedX.jump(offset);
    trail.current = [{ at, x: offset }];
    setDrag({ id, order: shown, slots, from, to: targetFor(slots, from, offset), dropped: false });
    dragged.current = true;
    holdWindow();
  };

  // Let go, or given up (`back` to its own place): it springs there from its
  // current velocity, and then the row is drawn in its new order, each space
  // where it is drawn already.
  const drop = (back: boolean, at: number) => {
    release();
    const current = latest.current;
    if (!current) return;
    const settled: Drag = { ...current, to: back ? current.from : current.to, dropped: true };
    const destination = destinationOf(settled);
    const velocity = back ? 0 : velocityOf(trail.current, at);
    trail.current = [];
    setDrag(settled);
    if (still) {
      carriedX.jump(destination);
      settle(settled);
      return;
    }
    const controls = animate(carriedX, destination, { ...SETTLE, velocity });
    settleAnim.current = controls;
    void controls.then(() => {
      if (settleAnim.current !== controls) return;
      settleAnim.current = null;
      settle(settled);
    });
  };

  // It goes where the space it took the place of is among all of them.
  const settle = ({ id, order: shown, from, to }: Drag) => {
    carriedX.jump(0);
    setDrag(null);
    if (to === from) return;
    const index = order.indexOf(shown[to]);
    const next = order.filter((other) => other !== id);
    next.splice(index, 0, id);
    setMoved(next);
    move(id, index).catch(logFailureThen(() => setMoved(null)));
  };

  const onPointerDown = (id: number) => (event: PointerEvent<HTMLElement>) => {
    dragged.current = false;
    if (event.button !== 0 || press.current || !row.current) return;
    const slot = event.currentTarget;
    const pointer = event.pointerId;
    const catching = latest.current;
    if (catching) {
      // Catch the space mid-settle right where it shows.
      if (!catching.dropped || catching.id !== id) return;
      stopSettle();
      const live = carriedX.get();
      press.current = { id, start: event.clientX - rawFor(catching.slots, catching.from, live) };
      trail.current = [{ at: event.timeStamp, x: live }];
      setDrag({ ...catching, dropped: false });
      dragged.current = true;
      slot.setPointerCapture(pointer);
    } else {
      press.current = { id, start: event.clientX };
    }
    listening.current = new AbortController();
    const { signal } = listening.current;
    if (catching) holdWindow();

    window.addEventListener(
      "pointermove",
      (moving) => {
        if (moving.pointerId !== pointer || !row.current) return;
        if (latest.current) follow(moving.clientX, moving.timeStamp);
        else {
          if (Math.abs(carried(moving.clientX)) < THRESHOLD) return;
          // Followed outside the window too. Not from the press: the click
          // would go to the slot, rather than its button.
          slot.setPointerCapture(pointer);
          start(id, moving.clientX, moving.timeStamp);
        }
      },
      { signal }
    );
    const up = (end: globalThis.PointerEvent) => {
      if (end.pointerId !== pointer) return;
      if (latest.current) drop(end.type === "pointercancel", end.timeStamp);
      else release();
    };
    window.addEventListener("pointerup", up, { signal });
    window.addEventListener("pointercancel", up, { signal });
    window.addEventListener(
      "keydown",
      (key) => {
        if (key.key !== "Escape" || !latest.current) return;
        key.preventDefault();
        drop(true, key.timeStamp);
      },
      { signal, capture: true }
    );
  };

  /** Where a space is drawn while one is dragged: carried, or making way. */
  const styleOf = (id: number): MotionStyle | undefined => {
    if (!drag) return undefined;
    if (id === drag.id) return { x: carriedX, position: "relative", zIndex: 1 };
    const transform = `translateX(${siblingOffset(drag, drag.order.indexOf(id))}px)`;
    return { transform, transition: still ? "none" : SLIDE };
  };

  const onClickCapture = (event: MouseEvent<HTMLElement>) => {
    // A click with no press behind it (the keyboard's) is still one.
    if (!dragged.current || !event.detail) return;
    dragged.current = false;
    event.preventDefault();
    event.stopPropagation();
  };

  return { order, styleOf, onPointerDown, onClickCapture };
}
