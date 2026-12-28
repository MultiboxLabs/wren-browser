// A page held by the grip on its bar and dragged along its row. It follows the
// pointer itself, and the others make way as it passes them (moving.ts), so the row
// is seen as it will be; let go of, it goes to its place there, and the app is
// asked to keep it so. From the press until it is let go of, its card is a little
// smaller, which says that it is held (`PICKED_UP`, layout.ts). Taken to the strip
// (drop-zone.ts), its tab goes to any row.
//
// It is moved by its box's `left`, as every page here is, so it stays live. The
// platform's own drag would show a picture of it instead, and say nothing over a
// page.

import { animate, type MotionValue, motionValue } from "motion/react";
import {
  type Dispatch,
  type SetStateAction,
  type PointerEvent as ReactPointerEvent,
  type RefObject,
  useLayoutEffect,
  useRef,
  useState
} from "react";
import { canvas, type TabSplit } from "@/ipc";
import { boxAround } from "@/features/tab-view/slot-dom";
import { useReadTabs, useTabShape } from "@/stores/browser";
import type { TabRow } from "@/stores/rows";
import { logFailure } from "@/utils/log";
import { prefersReducedMotion } from "@/utils/motion";
import { dropZone } from "./drop-zone";
import { GAP, layOut, restFor, withinEnds } from "./layout";
import { moveIn, orderAt, unitsOf } from "./places";
import { RESIZE } from "./resizing";

/** How far the pointer goes before the page follows it, in points, so that a press moves none. */
const SLACK = 4;

/** How near a side the row scrolls, in points, and how fast at the side, as a share of the canvas a frame. */
const ZONE = 56;
const SPEED = 0.014;

/** A page held: the order its row is shown in, where it is along that, as its columns are measured, and how far it is picked up, from 0 to 1. */
export type Lift = {
  tab: number;
  order: readonly number[];
  left: MotionValue<number>;
  pickedUp: MotionValue<number>;
};

/** `row` with its tabs in `order`, that of the page held (`Lift.order`), if it has those tabs and no others. */
export function liftedRow(row: TabRow, order: readonly number[] | undefined): TabRow {
  if (!order || order.length !== row.tabs.length || row.tabs.some((tab) => !order.includes(tab))) return row;
  if (String(order) === String(row.tabs)) return row;
  return { ...row, tabs: [...order], widths: order.map((tab) => row.widths[row.tabs.indexOf(tab)]) };
}

type Held = {
  rows: readonly TabRow[];
  splits: readonly TabSplit[];
  isPinned: (tab: number) => boolean;
  scrollOf: (row: string) => MotionValue<number>;
};

/** The page held, if one is, and what goes on the grip of each. `rows` are the app's, and `scrollOf` how far each is scrolled. */
export function useLift(rows: readonly TabRow[], scrollOf: Held["scrollOf"]) {
  const { splits } = useTabShape();
  const readTabs = useReadTabs();
  const [lift, setLift] = useState<Lift | null>(null);
  const isPinned = (tab: number) => readTabs().tabs.find(({ id }) => id === tab)?.role === "pin";
  const latest = useRef<Held>({ rows, splits, isPinned, scrollOf });
  useLayoutEffect(() => {
    latest.current = { rows, splits, isPinned, scrollOf };
  });
  // The same all along, so that no page's slot is drawn again for it.
  const [gripOf] = useState(() => (tab: number) => ({
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => pickUp(event, tab, latest, setLift)
  }));
  return { lift, gripOf };
}

function pickUp(
  event: ReactPointerEvent<HTMLElement>,
  tab: number,
  latest: RefObject<Held>,
  show: Dispatch<SetStateAction<Lift | null>>
) {
  const grip = event.currentTarget;
  const box = boxAround(grip);
  if (event.button !== 0 || !box) return;
  grip.setPointerCapture(event.pointerId);
  const over = new AbortController();
  const drag = begin(tab, box, event.clientX, latest, show, () => grip.isConnected || end(false));
  const end = (kept: boolean) => {
    over.abort();
    drag?.end(kept);
  };

  const listen = <K extends "pointermove" | "pointerup" | "pointercancel" | "lostpointercapture">(
    type: K,
    hear: (event: PointerEvent) => void
  ) => grip.addEventListener(type, hear, { signal: over.signal });
  // It is picked up as it is pressed, and follows once the pointer means to go.
  const { clientX: fromX, clientY: fromY } = event;
  let follows = false;
  listen("pointermove", ({ clientX: x, clientY: y }) => {
    follows ||= Math.hypot(x - fromX, y - fromY) > SLACK;
    if (follows) drag?.follow(x, y);
  });
  listen("pointerup", () => end(true));
  listen("pointercancel", () => end(false));
  listen("lostpointercapture", () => end(false));
}

// Picks the page of `tab` up, held at `from` across the window. Null if the tab has
// gone meanwhile.
function begin(
  tab: number,
  box: Element,
  from: number,
  latest: RefObject<Held>,
  show: Dispatch<SetStateAction<Lift | null>>,
  // Once a frame: its tab may close while it is held, which ends the drag.
  check: () => void
) {
  const { rows, splits, isPinned, scrollOf } = latest.current;
  const row = rows.find(({ tabs }) => tabs.includes(tab));
  if (!row) return null;
  const { left: edge, right, width } = box.getBoundingClientRect();
  const room = width + GAP;
  const scroll = scrollOf(row.id);
  const laid = layOut(row, 0);
  const units = unitsOf(
    row.tabs.map((tab, at) => ({ tab, start: laid.starts[at], end: laid.starts[at] + laid.widths[at] })),
    splits,
    isPinned
  );
  const left = motionValue(laid.starts[row.tabs.indexOf(tab)]);
  // How far into the page it is held.
  const into = (from - edge) / room + scroll.get() - left.get();
  const pickedUp = motionValue(0);
  let lift: Lift = { tab, order: row.tabs, left, pickedUp };
  let [x, y, frame, inZone] = [from, 0, 0, false];
  show(lift);
  // With Reduced Motion too, as it says what is held, but at once.
  const motion = prefersReducedMotion() ? { duration: 0 } : RESIZE;
  void animate(pickedUp, 1, motion);
  document.documentElement.style.cursor = "grabbing";

  // Under the pointer, as either that or the row moves.
  const place = () => {
    left.set((x - edge) / room + scroll.get() - into);
    const order = orderAt(units, tab, left.get());
    if (String(order) !== String(lift.order)) show((lift = { ...lift, order }));
  };
  const stopFollowing = scroll.on("change", place);
  const push = () => {
    const near = (distance: number) => Math.min(1, Math.max(0, 1 - distance / ZONE));
    // Only toward the side it is taken to: a page at the left has its grip there.
    const toward = x > from ? near(right - x) : -near(x - edge);
    const by = inZone || x === from ? 0 : toward * SPEED;
    if (by !== 0) scroll.jump(withinEnds(laid, scroll.get() + by));
    frame = requestAnimationFrame(push);
    check();
  };
  frame = requestAnimationFrame(push);

  return {
    follow: (toX: number, toY: number) => {
      [x, y] = [toX, toY];
      inZone = dropZone()?.follow(tab, x, y) ?? false;
      place();
    },
    end: (kept: boolean) => {
      cancelAnimationFrame(frame);
      stopFollowing();
      document.documentElement.style.cursor = "";
      const dropped = kept && inZone ? dropZone()?.drop(tab, y) : null;
      dropZone()?.leave();
      const done = () => show((now) => (now?.left === left ? null : now));
      // In the strip its tab goes where that says, and it stays until it has.
      const putDown = animate(pickedUp, 0, motion);
      if (dropped) return void Promise.all([putDown, dropped.catch(logFailure)]).then(done);
      if (!kept || inZone) show((lift = { ...lift, order: row.tabs }));
      const to = moveIn(units, lift.order, tab);
      const asked = to && canvas.move(tab, to).catch(logFailure);
      const now = layOut(liftedRow(row, lift.order), 0);
      const at = now.tabs.indexOf(tab);
      const rest = restFor(now, at, scroll.get());
      // The app tells of the new order before it answers.
      const settled = [putDown, animate(scroll, rest, motion), animate(left, now.starts[at], motion), asked];
      void Promise.all(settled).then(done);
    }
  };
}
